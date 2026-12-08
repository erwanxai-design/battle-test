//! Journal append-only JSONL — la *source de vérité*.
//!
//! - **append-only** : on n'écrit jamais une ligne existante (invariant 1).
//! - **chaînage** : chaque nouvelle ligne porte le `prev_hash` de la ligne
//!   précédente → journal tamper-evident.
//! - **déduplication** : un `idempotencyKey` déjà présent n'est pas réécrit
//!   (retry = une seule ligne, invariant 3).
//! - **un seul writer** : le [`TraceJournal`] est le seul point d'écriture
//!   (invariant 2).
//!
//! Le journal est *exporté*, non committé en git (invariant 4).
//!
//! **Ancrage Merkle** : `tree_head()` / `extends()` prouvent qu'un journal
//! publié n'a pas été réécrit — voir `merkle.rs` et RFC 9162 §2.1.

use std::collections::HashSet;
use std::fs::{OpenOptions, read_to_string};
use std::io::Write;
use std::path::{Path, PathBuf};

use crate::envelope::{EventEnvelope, hash_of};

/// Journal append-only JSONL.
pub struct TraceJournal {
    path: PathBuf,
    /// Enveloppes déjà écrites (index en mémoire pour déduplication + lecture).
    written: Vec<EventEnvelope>,
    idempotency_keys: HashSet<String>,
    /// Hash de la dernière ligne écrite (chaîne).
    last_hash: String,
}

impl TraceJournal {
    /// Ouvre (ou crée) un journal à `path`. Charge les lignes existantes.
    pub fn open(path: impl Into<PathBuf>) -> std::io::Result<Self> {
        let path = path.into();
        let mut written = Vec::new();
        let mut idempotency_keys = HashSet::new();
        let mut last_hash = String::new();

        if path.exists() {
            let content = read_to_string(&path)?;
            for line in content.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                if let Ok(env) = serde_json::from_str::<EventEnvelope>(line) {
                    if idempotency_keys.insert(env.idempotency_key.clone()) {
                        last_hash = env.compute_hash();
                        written.push(env);
                    }
                }
                // ligne tronquée / corrompue → ignorée (détectée au rebuild).
            }
        }

        Ok(TraceJournal {
            path,
            written,
            idempotency_keys,
            last_hash,
        })
    }

    /// Recalcule le hash de la dernière ligne écrite (ou hash du vide).
    fn compute_last_hash(&self) -> String {
        if let Some(last) = self.written.last() {
            last.compute_hash()
        } else {
            hash_of("", "")
        }
    }

    /// Append une enveloppe au journal.
    ///
    /// Si l'`idempotencyKey` est déjà présent, l'événement est ignoré
    /// (retry = une seule ligne) et `None` est renvoyée.
    pub fn append(
        &mut self,
        mut env: EventEnvelope,
    ) -> std::io::Result<Option<&EventEnvelope>> {
        // Déduplication par idempotencyKey (invariant 3).
        if !self.idempotency_keys.insert(env.idempotency_key.clone()) {
            return Ok(None);
        }

        // Chaînage : prev_hash = hash de la dernière ligne.
        env.prev_hash = self.compute_last_hash();
        let hash = env.compute_hash();

        let line = env.to_line();
        {
            let mut file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
            writeln!(file, "{}", line)?;
        }

        self.written.push(env);
        // Met à jour last_hash via le hash calculé (cache cohérent avec la chaîne).
        self.last_hash = hash;

        Ok(self.written.last())
    }

    /// Append un événement complet (construit enveloppe + payload).
    pub fn record(
        &mut self,
        machine: &str,
        actor: &crate::envelope::Actor,
        event: &str,
        payload: serde_json::Value,
        idempotency_key: &str,
        budget: crate::envelope::BudgetSnapshot,
    ) -> std::io::Result<Option<&EventEnvelope>> {
        let env = EventEnvelope::new(
            machine,
            actor,
            event,
            payload,
            idempotency_key,
            budget,
        );
        self.append(env)
    }

    /// Toutes les enveloppes écrites (ordre d'écriture).
    pub fn entries(&self) -> &[EventEnvelope] {
        &self.written
    }

    /// Nombre d'événements.
    pub fn len(&self) -> usize {
        self.written.len()
    }

    pub fn is_empty(&self) -> bool {
        self.written.is_empty()
    }

    /// Vérifie la chaîne de hash (invariant : tamper-evident).
    ///
    /// Recalcule chaque `prev_hash` et chaque hash de ligne. Renvoie `true`
    /// si la chaîne est intacte, `false` si une ligne a été altérée/supprimée.
    pub fn verify_chain(&self) -> bool {
        let mut expected_prev = hash_of("", "");
        for env in &self.written {
            if env.prev_hash != expected_prev {
                return false;
            }
            expected_prev = env.compute_hash();
        }
        true
    }

    /// Chemin du journal.
    pub fn path(&self) -> &Path {
        &self.path
    }

    // -----------------------------------------------------------------
    // Ancrage Merkle (RFC 9162 §2.1)
    // -----------------------------------------------------------------

    /// Tête Merkle du journal **tel qu'il est** (taille + racine).
    ///
    /// Calculée sur les lignes sérialisées des enveloppes retenues. C'est la
    /// valeur à épingler/publier : la comparer plus tard prouve que le journal
    /// n'a pas été réécrit.
    pub fn tree_head(&self) -> crate::merkle::TreeHead {
        let leaves: Vec<String> = self
            .written
            .iter()
            .map(|e| crate::merkle::leaf_hash(e.to_line().as_bytes()))
            .collect();
        crate::merkle::TreeHead::from_leaves(&leaves)
    }

    /// Preuve d'inclusion de la ligne `index` dans le journal courant.
    ///
    /// `None` si l'index est hors bornes : on ne fabrique pas de preuve pour
    /// une ligne qui n'existe pas.
    pub fn inclusion_proof(
        &self,
        index: usize,
    ) -> Option<crate::merkle::InclusionProof> {
        let leaves: Vec<String> = self
            .written
            .iter()
            .map(|e| crate::merkle::leaf_hash(e.to_line().as_bytes()))
            .collect();
        crate::merkle::inclusion_proof(&leaves, index)
    }

    /// Le journal est-il une **extension** de la tête épinglée `ancienne` ?
    ///
    /// C'est la vérification qui manque à la chaîne `prev_hash` : un journal
    /// réécrit de zéro peut avoir une chaîne parfaitement valide **et une
    /// racine différente** ; cette méthode le détecte. Renvoie `false` si
    /// `ancienne.tree_size > len()` (des lignes ont disparu) ou si les
    /// preuves ne se raccordent pas.
    pub fn extends(&self, ancienne: &crate::merkle::TreeHead) -> bool {
        let courante = self.tree_head();
        if ancienne.tree_size == 0 {
            // Toute tête est une extension de l'arbre vide.
            return true;
        }
        if ancienne.tree_size > courante.tree_size {
            // Le journal a rétréci : impossibles sans réécriture.
            return false;
        }
        let leaves: Vec<String> = self
            .written
            .iter()
            .map(|e| crate::merkle::leaf_hash(e.to_line().as_bytes()))
            .collect();
        match crate::merkle::consistency_proof(&leaves, ancienne.tree_size) {
            Some(preuve) => crate::merkle::verify_consistency(
                &preuve,
                &ancienne.root_hash,
                &courante.root_hash,
            ),
            None => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::{Actor, BudgetSnapshot};

    fn actor() -> Actor {
        Actor {
            session: "s_1".into(),
            role: "worker".into(),
            level: "A2".into(),
        }
    }

    fn budget() -> BudgetSnapshot {
        BudgetSnapshot {
            task_spent_usd: 0.1,
            remaining_pct: 90,
        }
    }

    #[test]
    fn append_et_chaîne_intacte() {
        let dir = std::env::temp_dir().join("trace_journal_test_1");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");

        let mut j = TraceJournal::open(&path).unwrap();
        j.record("tour", &actor(), "sys.boot", serde_json::json!({}), "k1", budget())
            .unwrap();
        j.record("tour", &actor(), "task.created", serde_json::json!({"t":"t1"}), "k2", budget())
            .unwrap();

        assert_eq!(j.len(), 2);
        assert!(j.verify_chain());
        assert_eq!(j.entries()[0].prev_hash, hash_of("", ""));
        assert_eq!(j.entries()[1].prev_hash, j.entries()[0].compute_hash());
    }

    #[test]
    fn deduplication_idempotency() {
        let dir = std::env::temp_dir().join("trace_journal_test_2");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");

        let mut j = TraceJournal::open(&path).unwrap();
        let r1 = j
            .record("tour", &actor(), "task.done", serde_json::json!({}), "same", budget())
            .unwrap()
            .is_some();
        let r2 = j
            .record("tour", &actor(), "task.done", serde_json::json!({}), "same", budget())
            .unwrap()
            .is_some();

        assert!(r1);
        assert!(!r2); // déduplication
        assert_eq!(j.len(), 1);
    }

    #[test]
    fn reload_preserve_chaine() {
        let dir = std::env::temp_dir().join("trace_journal_test_3");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");

        let mut j = TraceJournal::open(&path).unwrap();
        j.record("tour", &actor(), "sys.boot", serde_json::json!({}), "k1", budget()).unwrap();
        j.record("tour", &actor(), "task.created", serde_json::json!({}), "k2", budget()).unwrap();
        drop(j);

        let j2 = TraceJournal::open(&path).unwrap();
        assert_eq!(j2.len(), 2);
        assert!(j2.verify_chain());
    }
}

impl TraceJournal {
    /// Construit un journal calé sur des enveloppes déjà chargées (rebuild D5).
    ///
    /// Les enveloppes sont prises telles quelles (la chaîne n'est **pas**
    /// recalculée) : c'est le rôle du lecteur tolérant de fournir une liste
    /// cohérente. Les nouveaux `append` continueront la chaîne à partir du
    /// dernier hash fourni.
    pub fn from_entries(
        path: impl Into<PathBuf>,
        entries: Vec<EventEnvelope>,
    ) -> std::io::Result<Self> {
        let path = path.into();
        let mut idempotency_keys = HashSet::new();
        for e in &entries {
            idempotency_keys.insert(e.idempotency_key.clone());
        }
        let last_hash = entries
            .last()
            .map(|e| e.compute_hash())
            .unwrap_or_else(|| hash_of("", ""));
        Ok(TraceJournal { path, written: entries, idempotency_keys, last_hash })
    }
}

// ---------------------------------------------------------------------------
// Intégration journal ↔ Merkle : ce que la chaîne seule ne prouve pas
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests_merkle {
    use super::*;
    use crate::envelope::{Actor, BudgetSnapshot};
    use crate::merkle::{leaf_hash, verify_inclusion};

    fn acteur() -> Actor {
        Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() }
    }

    fn budget() -> BudgetSnapshot {
        BudgetSnapshot { task_spent_usd: 0.01, remaining_pct: 99 }
    }

    /// Chemin unique : ces tests tournent en threads d'un même binaire, donc
    /// `process::id()` seul ne suffit pas (leçon apprise sur le crate `api`).
    fn chemin(nom: &str) -> PathBuf {
        // Compteur atomique : `process::id()` est identique pour tous les tests
        // d'un même binaire, et le nom du thread n'est pas garanti unique.
        use std::sync::atomic::{AtomicUsize, Ordering};
        static SEQ: AtomicUsize = AtomicUsize::new(0);
        let n = SEQ.fetch_add(1, Ordering::SeqCst);
        let p = std::env::temp_dir().join(format!(
            "trace-merkle-{}-{n}-{nom}.jsonl",
            std::process::id()
        ));
        let _ = std::fs::remove_file(&p);
        p
    }

    /// Recharge un journal depuis le disque (relecture tolérante).
    fn recharger(path: &Path) -> TraceJournal {
        let load = crate::replay::load_tolerant(path, true).expect("journal relisible");
        TraceJournal::from_entries(path.to_path_buf(), load.entries).expect("journal ouvrable")
    }

    fn journal_avec(n: usize, nom: &str) -> TraceJournal {
        let mut j = TraceJournal::open(chemin(nom)).unwrap();
        for i in 0..n {
            j.record(
                "tour",
                &acteur(),
                "task.created",
                serde_json::json!({ "task": format!("T{i}") }),
                &format!("k{i}"),
                budget(),
            )
            .unwrap();
        }
        j
    }

    #[test]
    fn la_tete_merkle_suit_les_ecritures() {
        let mut j = journal_avec(0, "tete");
        assert_eq!(j.tree_head().tree_size, 0);
        assert_eq!(j.tree_head().root_hash, crate::merkle::empty_root());

        j.record("tour", &acteur(), "sys.boot", serde_json::json!({}), "k0", budget())
            .unwrap();
        assert_eq!(j.tree_head().tree_size, 1);

        let avant = j.tree_head();
        j.record("tour", &acteur(), "sys.boot", serde_json::json!({}), "k1", budget())
            .unwrap();
        let apres = j.tree_head();
        assert_eq!(apres.tree_size, 2);
        assert_ne!(avant.root_hash, apres.root_hash);

        // Et l'ancienne tête est toujours une préfixe valide de la nouvelle.
        assert!(j.extends(&avant));
        let _ = std::fs::remove_file(j.path());
    }

    #[test]
    fn preuve_d_inclusion_sur_le_journal_reel() {
        let j = journal_avec(9, "inclusion");
        let tete = j.tree_head();

        for (index, env) in j.entries().iter().enumerate() {
            let preuve = j.inclusion_proof(index).expect("ligne existante");
            let feuille = leaf_hash(env.to_line().as_bytes());
            assert!(
                verify_inclusion(&preuve, &feuille, &tete.root_hash),
                "preuve invalide pour la ligne {index}"
            );
            // La preuve identifie bien CETTE ligne.
            assert_eq!(preuve.leaf_index, index);
            assert_eq!(preuve.tree_size, 9);
        }
        assert!(j.inclusion_proof(9).is_none());
        assert!(j.inclusion_proof(999).is_none());
        let _ = std::fs::remove_file(j.path());
    }

    #[test]
    fn extends_detecte_un_journal_reecrit_de_longueur_egale() {
        // LE cas que `verify_chain()` ne peut pas voir : on réécrit toutes les
        // lignes avec des `idempotencyKey` neuves. La chaîne `prev_hash` est
        // alors parfaitement valide… mais ce n'est plus le même journal.
        let original = journal_avec(4, "reecrit-a");
        let tete = original.tree_head();
        assert!(original.verify_chain(), "la chaîne doit être valide par construction");

        // Journal réécrit : mêmes tailles, contenu différent, chaîne valide.
        let reecrit = journal_avec(4, "reecrit-b");
        assert!(reecrit.verify_chain(), "la chaîne est valide aussi…");
        assert_eq!(reecrit.len(), original.len(), "même longueur…");

        // …mais ce n'est pas une extension de l'ancienne tête.
        assert!(
            !reecrit.extends(&tete),
            "extends() doit refuser un journal réécrit (c'est tout son intérêt)"
        );

        // Et le journal légitime, lui, est bien accepté.
        assert!(original.extends(&tete));

        let _ = std::fs::remove_file(original.path());
        let _ = std::fs::remove_file(reecrit.path());
    }

    #[test]
    fn extends_refuse_un_journal_qui_a_retreci() {
        let grand = journal_avec(6, "grand");
        let tete = grand.tree_head();

        let petit = journal_avec(3, "petit");
        assert!(
            !petit.extends(&tete),
            "un journal plus court ne peut pas être une extension"
        );
        let _ = std::fs::remove_file(grand.path());
        let _ = std::fs::remove_file(petit.path());
    }

    #[test]
    fn extends_accepte_l_arbre_vide_comme_point_de_depart() {
        let j = journal_avec(3, "depart");
        let vide = crate::merkle::TreeHead { tree_size: 0, root_hash: crate::merkle::empty_root() };
        assert!(j.extends(&vide));
        let _ = std::fs::remove_file(j.path());
    }

    #[test]
    fn une_ligne_alteree_dans_le_fichier_casse_la_preuve() {
        // On écrit un vrai journal, puis on altère un octet de la 3e ligne sur
        // disque (tampering). La relecture donne des enveloppes différentes,
        // donc un hachage de feuille différent : la preuve d'inclusion de
        // l'ancienne tête ne se vérifie plus.
        let path = chemin("altere");
        {
            let mut j = TraceJournal::open(&path).unwrap();
            for i in 0..5 {
                j.record(
                    "tour",
                    &acteur(),
                    "task.created",
                    serde_json::json!({ "task": format!("T{i}") }),
                    &format!("k{i}"),
                    budget(),
                )
                .unwrap();
            }
        }
        let avant = recharger(&path);
        let tete_avant = avant.tree_head();
        let feuille_3 = leaf_hash(avant.entries()[2].to_line().as_bytes());
        let preuve = avant.inclusion_proof(2).unwrap();

        // Tampering : on remplace la valeur exacte de la 3e ligne. On cible la
        // ligne complète pour ne pas toucher un `T2` qui apparaîtrait ailleurs.
        let contenu = std::fs::read_to_string(&path).unwrap();
        let lignes: Vec<&str> = contenu.lines().collect();
        assert_eq!(lignes.len(), 5);
        let ligne_3_alteree = lignes[2].replacen("\"T2\"", "\"T9\"", 1);
        assert_ne!(lignes[2], ligne_3_alteree, "le tampering doit porter");
        std::fs::write(&path, format!("{ligne_3_alteree}\n")).unwrap();
        // `Write` est déjà importé au niveau du module et `use super::*` le
        // ramène ici.
        let mut f = std::fs::OpenOptions::new().append(true).open(&path).unwrap();
        for l in &lignes[3..] {
            writeln!(f, "{l}").unwrap();
        }

        // Deux issues acceptables selon que la ligne reste parsable ou non :
        //  - elle est écartée par la relecture tolérante → journal plus court ;
        //  - elle est retenue mais son contenu a changé → racine différente.
        // Dans les deux cas, l'ancienne tête ne doit plus être défendable.
        let apres = recharger(&path);
        let tete_apres = apres.tree_head();
        assert!(
            apres.len() < 5 || tete_avant.root_hash != tete_apres.root_hash,
            "une ligne altérée doit changer la taille OU la racine"
        );
        assert!(!apres.extends(&tete_avant), "le journal altéré n'étend pas l'ancien");

        // Et si la ligne est retenue, la preuve d'inclusion de l'ancien monde ne
        // vaut plus rien dans le nouveau.
        if apres.len() == 5 {
            assert!(!verify_inclusion(&preuve, &feuille_3, &tete_apres.root_hash));
        }

        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn la_tete_survit_a_un_rechargement_du_journal() {
        // Une tête épinglée avant redémarrage doit rester valide après : c'est
        // la propriété qui rend l'ancrage utile (un opérateur redémarre, le
        // journal est relu depuis le disque).
        let path = chemin("survit");
        let mut j = TraceJournal::open(&path).expect("ouverture");
        for i in 0..5 {
            j.record(
                "tour",
                &acteur(),
                "task.created",
                serde_json::json!({ "task": format!("T{i}") }),
                &format!("k{i}"),
                budget(),
            )
            .unwrap();
        }
        let tete = j.tree_head();
        drop(j);

        let relu = recharger(&path);
        assert_eq!(relu.len(), 5);
        assert_eq!(relu.tree_head(), tete, "même contenu ⇒ même racine");
        assert!(relu.extends(&tete));

        // Et on peut continuer à écrire après relecture : la nouvelle tête est
        // une extension de l'ancienne.
        let mut relu = relu;
        relu.record("tour", &acteur(), "task.done", serde_json::json!({}), "k5", budget())
            .unwrap();
        assert!(relu.extends(&tete));
        assert_eq!(relu.tree_head().tree_size, 6);

        let _ = std::fs::remove_file(&path);
    }
}

//! **D5 — récupération** : lecture tolérante du journal et rapport de chaîne.
//!
//! Le design `design_trace.md` §6 impose trois comportements qu'un simple
//! `TraceJournal::open` ne couvre pas encore :
//!
//! | Cas | Comportement attendu |
//! |---|---|
//! | ligne tronquée / JSON invalide | **détectée au rebuild** → ignorée + warning |
//! | démarrage | `sys.boot` + reconstruction des vues |
//! | multi-machines | segments concaténés + dédup `idempotencyKey` |
//!
//! Ce module fournit le parseur tolérant ([`load_tolerant`]), la description
//! des anomalies ([`LoadReport`]) et un rapport de chaîne enrichi
//! ([`verify_chain_report`]) qui nomme la **première** ligne cassée au lieu
//! d'un booléen nu. Tout est pur : aucune écriture, aucune dépendance nouvelle.

use std::collections::HashSet;
use std::path::Path;

use crate::envelope::{hash_of, EventEnvelope};
use crate::journal::TraceJournal;

/// Anomalie rencontrée à la lecture d'un journal.
#[derive(Debug, Clone)]
pub enum LoadIssue {
    /// La ligne n'a pas pu être désérialisée (tronquée, JSON invalide…).
    MalformedLine { line_no: usize, bytes: usize },
    /// Ligne désérialisable mais refusée par la validation d'enveloppe.
    InvalidEnvelope { line_no: usize, reason: String },
    /// `idempotencyKey` déjà vue : la ligne est ignorée (retry = une ligne).
    DuplicateIdempotencyKey { line_no: usize, key: String },
    /// Le `prev_hash` ne correspond pas au hash de la ligne précédente.
    ChainBreak { line_no: usize, expected: String, found: String },
}

/// Rapport d'ouverture tolérante d'un journal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LoadReport {
    /// Nombre de lignes non vides rencontrées.
    pub lines_seen: usize,
    /// Nombre d'enveloppes retenues (après déduplication).
    pub accepted: usize,
    /// Nombre de lignes écartées (toutes causes).
    pub skipped: usize,
}

impl LoadReport {
    /// Toutes les anomalies sont-elles récupérables (aucune chaîne cassée) ?
    ///
    /// Un `ChainBreak` n'est pas récupérable : il dénote une altération ou une
    /// suppression de ligne (invariant tamper-evident), on ne l'ignore pas.
    pub fn recoverable(&self, issues: &[LoadIssue]) -> bool {
        !issues.iter().any(|i| matches!(i, LoadIssue::ChainBreak { .. }))
    }

    /// Une anomalie de type `MalformedLine` est-elle la seule en cause ?
    ///
    /// Quand une ligne tronquée est ignorée, la ligne suivante paraît cassée
    /// (`prev_hash` pointe vers la ligne perdue) : ce n'est **pas** une
    /// altération, c'est la conséquence récupérable du crash. On le déclare
    /// explicitement pour que l'appelant ne traite pas un rebuild légitime
    /// comme un incident de sécurité.
    pub fn chain_breaks_only_cascade(&self, issues: &[LoadIssue]) -> bool {
        let breaks = issues.iter().filter(|i| matches!(i, LoadIssue::ChainBreak { .. })).count();
        let malformed = issues.iter().filter(|i| matches!(i, LoadIssue::MalformedLine { .. })).count();
        breaks > 0 && malformed > 0 && breaks <= malformed
    }
}

impl PartialEq for LoadIssue {
    fn eq(&self, other: &Self) -> bool {
        // `InvalidEnvelope` porte un `reason` libre : on compare les variantes
        // et le numéro de ligne (les raisons ne sont pas stables par design).
        use LoadIssue::*;
        match (self, other) {
            (MalformedLine { line_no: a, .. }, MalformedLine { line_no: b, .. }) => a == b,
            (InvalidEnvelope { line_no: a, .. }, InvalidEnvelope { line_no: b, .. }) => a == b,
            (DuplicateIdempotencyKey { line_no: a, .. }, DuplicateIdempotencyKey { line_no: b, .. }) => a == b,
            (ChainBreak { line_no: a, .. }, ChainBreak { line_no: b, .. }) => a == b,
            _ => false,
        }
    }
}

/// Phases de la validation d'enveloppe (schéma §3 du design).
fn validate_envelope(env: &EventEnvelope) -> Result<(), String> {
    if env.id.is_empty() {
        return Err("id vide".into());
    }
    if env.ts.len() != 20 || !env.ts.ends_with('Z') {
        return Err(format!("ts non ISO-8601 UTC : {:?}", env.ts));
    }
    if env.machine.is_empty() {
        return Err("machine vide".into());
    }
    if env.idempotency_key.is_empty() {
        return Err("idempotencyKey vide (invariant 3)".into());
    }
    // Le préfixe se lit via la taxonomie, pas via `split('.')` : `radar.swept`
    // et `ticket.filed` appartiennent au préfixe **sys** alors que leur nom
    // commence par "radar"/"ticket". Un split naïf les rejetait, la ligne était
    // écartée à la relecture et la chaîne paraissait rompue.
    if !crate::events::is_known_event_name(&env.event) {
        return Err(format!(
            "préfixe d'événement inconnu : {:?} (préfixe résolu : {:?})",
            env.event,
            crate::events::prefix_of(&env.event).as_str()
        ));
    }
    if env.budget.remaining_pct > 100 {
        return Err("remaining_pct > 100".into());
    }
    Ok(())
}

/// Résultat d'une lecture tolérante.
#[derive(Debug, Clone, Default)]
pub struct TolerantLoad {
    /// Enveloppes retenues, dans l'ordre du fichier.
    pub entries: Vec<EventEnvelope>,
    /// Anomalies rencontrées, dans l'ordre du fichier.
    pub issues: Vec<LoadIssue>,
    /// Compteurs.
    pub report: LoadReport,
}

impl TolerantLoad {
    /// Vrai si aucune anomalie n'a été rencontrée.
    pub fn clean(&self) -> bool {
        self.issues.is_empty()
    }

    /// Vrai si la chaîne de hash est intacte après déduplication.
    pub fn chain_intact(&self) -> bool {
        verify_chain_report(&self.entries).intact
    }

    /// Reconstitue un [`TraceJournal`] calé sur les mêmes fichiers.
    ///
    /// L'index dérivé (`TraceIndex`) se construit ensuite depuis `entries`.
    pub fn into_journal(self, path: impl Into<std::path::PathBuf>) -> std::io::Result<TraceJournal> {
        TraceJournal::from_entries(path, self.entries)
    }
}

/// Lit un fichier JSONL **sans échouer** sur les lignes invalides.
///
/// Chaque ligne non vide est tentée ; les échecs deviennent des
/// [`LoadIssue`] et la lecture continue (design_trace §6 : « ligne tronquée =
/// détectée au rebuild (JSON invalide) → ignorée + warning »).
///
/// Si `check_chain` est vrai, les `prev_hash` sont vérifiés contre la chaîne
/// courante ; une rupture n'interrompt pas la lecture mais est consignée.
pub fn load_tolerant(path: impl AsRef<Path>, check_chain: bool) -> std::io::Result<TolerantLoad> {
    let content = std::fs::read_to_string(path.as_ref())?;
    Ok(load_str(&content, check_chain))
}

/// Variante pure (testable) de [`load_tolerant`] sur un contenu déjà lu.
pub fn load_str(content: &str, check_chain: bool) -> TolerantLoad {
    let mut out = TolerantLoad {
        entries: Vec::new(),
        issues: Vec::new(),
        report: LoadReport::default(),
    };
    let mut seen: HashSet<String> = HashSet::new();
    let mut expected_prev = hash_of("", "");

    for (idx, raw) in content.lines().enumerate() {
        let line_no = idx + 1;
        let line = raw.trim();
        if line.is_empty() {
            continue;
        }
        out.report.lines_seen += 1;

        let env = match serde_json::from_str::<EventEnvelope>(line) {
            Ok(env) => env,
            Err(_) => {
                out.report.skipped += 1;
                out.issues.push(LoadIssue::MalformedLine { line_no, bytes: line.len() });
                continue;
            }
        };
        if let Err(reason) = validate_envelope(&env) {
            out.report.skipped += 1;
            out.issues.push(LoadIssue::InvalidEnvelope { line_no, reason });
            continue;
        }
        if !seen.insert(env.idempotency_key.clone()) {
            out.report.skipped += 1;
            out.issues.push(LoadIssue::DuplicateIdempotencyKey { line_no, key: env.idempotency_key });
            continue;
        }
        if check_chain && env.prev_hash != expected_prev {
            // La rupture est consignée mais la ligne est conservée : le rapport
            // de chaîne isolé (verify_chain_report) dira où exactement.
            out.issues.push(LoadIssue::ChainBreak {
                line_no,
                expected: expected_prev.clone(),
                found: env.prev_hash.clone(),
            });
        }
        expected_prev = env.compute_hash();
        out.entries.push(env);
    }

    out.report.accepted = out.entries.len();
    out
}

/// Rapport détaillé de la chaîne de hash.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChainReport {
    /// La chaîne est-elle intacte de bout en bout ?
    pub intact: bool,
    /// Index (0-based) de la première enveloppe en défaut, si rupture.
    pub first_break: Option<usize>,
    /// `prev_hash` attendu à cet index (hash du vide pour la première ligne).
    pub expected: Option<String>,
    /// `prev_hash` trouvé.
    pub found: Option<String>,
    /// Nombre d'enveloppes parcourues.
    pub checked: usize,
}

/// Vérifie la chaîne comme `verify_chain`, mais **nomme** la rupture.
pub fn verify_chain_report(entries: &[EventEnvelope]) -> ChainReport {
    let mut expected_prev = hash_of("", "");
    for (i, env) in entries.iter().enumerate() {
        if env.prev_hash != expected_prev {
            return ChainReport {
                intact: false,
                first_break: Some(i),
                expected: Some(expected_prev),
                found: Some(env.prev_hash.clone()),
                checked: i,
            };
        }
        expected_prev = env.compute_hash();
    }
    ChainReport {
        intact: true,
        first_break: None,
        expected: None,
        found: None,
        checked: entries.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn actor() -> Actor {
        Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() }
    }

    fn budget() -> BudgetSnapshot {
        BudgetSnapshot { task_spent_usd: 0.1, remaining_pct: 90 }
    }

    fn env(key: &str) -> EventEnvelope {
        EventEnvelope::new("tour", &actor(), "sys.boot", serde_json::json!({}), key, budget())
    }

    /// Chaîne correcte : chaque `prev_hash` = hash de la ligne précédente.
    fn chain(n: usize) -> Vec<EventEnvelope> {
        let mut out: Vec<EventEnvelope> = Vec::new();
        let mut prev = hash_of("", "");
        for i in 0..n {
            let mut e = env(&format!("k{i}"));
            e.prev_hash = prev.clone();
            prev = e.compute_hash();
            out.push(e);
        }
        out
    }

    fn to_lines(entries: &[EventEnvelope]) -> String {
        entries.iter().map(|e| e.to_line()).collect::<Vec<_>>().join("\n")
    }

    #[test]
    fn lecture_saine_accepte_tout() {
        let entries = chain(3);
        let load = load_str(&to_lines(&entries), true);
        assert!(load.clean());
        assert_eq!(load.report.accepted, 3);
        assert_eq!(load.report.skipped, 0);
        assert!(load.chain_intact());
    }

    #[test]
    fn ligne_tronquee_ignoree_avec_warning() {
        let entries = chain(3);
        let mut lines: Vec<String> = to_lines(&entries).lines().map(String::from).collect();
        // Tronque la 2ᵉ ligne au milieu (simule un crash en cours d'écriture).
        let cut = lines[1].len() / 2;
        lines[1].truncate(cut);
        let load = load_str(&lines.join("\n"), true);
        assert_eq!(load.report.lines_seen, 3);
        assert_eq!(load.report.accepted, 2);
        assert_eq!(load.report.skipped, 1);
        assert!(matches!(load.issues[0], LoadIssue::MalformedLine { line_no: 2, bytes: _ }));
        // La chaîne saute la ligne perdue : rupture attendue et signalée,
        // mais c'est une **cascade** récupérable (rebuild → chaîne ré-écrite).
        assert!(!load.chain_intact());
        assert!(load.report.chain_breaks_only_cascade(&load.issues));
    }

    #[test]
    fn doublon_idempotency_ignore() {
        let mut entries = chain(2);
        let mut dup = entries[1].clone();
        dup.id = "evt_autre".into();
        dup.prev_hash = entries[1].compute_hash();
        entries.push(dup);
        let load = load_str(&to_lines(&entries), false);
        assert_eq!(load.report.accepted, 2);
        assert!(matches!(load.issues[0], LoadIssue::DuplicateIdempotencyKey { line_no: 3, .. }));
    }

    #[test]
    fn enveloppe_invalide_rejetee() {
        let mut e = env("k1");
        e.event = "inconnu.événement".into();
        let load = load_str(&e.to_line(), false);
        assert_eq!(load.report.accepted, 0);
        assert!(matches!(load.issues[0], LoadIssue::InvalidEnvelope { .. }));
    }

    #[test]
    fn rapport_de_chaine_nomme_la_coupure() {
        let mut entries = chain(4);
        assert!(verify_chain_report(&entries).intact);
        // Suppression de la 2ᵉ ligne → rupture à l'index 1.
        entries.remove(1);
        let report = verify_chain_report(&entries);
        assert!(!report.intact);
        assert_eq!(report.first_break, Some(1));
        assert_eq!(report.found.as_deref(), Some(entries[1].prev_hash.as_str()));
    }

    #[test]
    fn rebuild_identique_depuis_les_memes_octets() {
        // DoD D5 : drop + rebuild = mêmes réponses.
        let entries = chain(5);
        let text = to_lines(&entries);
        let a = load_str(&text, true);
        let b = load_str(&text, true);
        let ia = crate::index::TraceIndex::from_envelopes(&a.entries);
        let ib = crate::index::TraceIndex::from_envelopes(&b.entries);
        assert_eq!(ia, ib);
        assert_eq!(a.entries.len(), 5);
    }

    #[test]
    fn rebuild_apres_cascade_produit_une_chaine_valide() {
        let entries = chain(3);
        let mut lines: Vec<String> = to_lines(&entries).lines().map(String::from).collect();
        let cut = lines[1].len() / 2;
        lines[1].truncate(cut);
        let load = load_str(&lines.join("\n"), true);
        assert_eq!(load.entries.len(), 2);
        // Le rebuild réécrit les `prev_hash` de proche en proche.
        let mut rebuilt: Vec<EventEnvelope> = Vec::new();
        let mut prev = hash_of("", "");
        for mut e in load.entries {
            e.prev_hash = prev.clone();
            prev = e.compute_hash();
            rebuilt.push(e);
        }
        assert!(verify_chain_report(&rebuilt).intact);
    }

    #[test]
    fn load_fichier_temp() {
        let dir = std::env::temp_dir().join("trace_replay_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");
        std::fs::write(&path, to_lines(&chain(2))).unwrap();
        let load = load_tolerant(&path, true).unwrap();
        assert_eq!(load.report.accepted, 2);
        assert!(load.clean());
    }
    #[test]
    fn un_journal_avec_radar_swept_reste_intact_a_la_relecture() {
        // Régression de bout en bout : `radar.swept` et `ticket.filed` sont des
        // événements `sys`. La relecture les validait par le premier segment du
        // nom ("radar"/"ticket" != préfixe connu) → lignes écartées, `issues`
        // non vide, `first_break` non nul. Ici on écrit un vrai journal avec
        // l'émetteur radar et on vérifie tout : 3 lignes, chaîne intacte.
        let path = std::env::temp_dir().join(format!(
            "trace-replay-radar-{}-{:?}.jsonl",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_file(&path);
        {
            let mut journal = crate::TraceJournal::open(&path).unwrap();
            let a = actor();
            let b = budget();
            journal.record("m", &a, "sys.boot", serde_json::json!({}), "k0", b.clone()).unwrap();
            journal.record("m", &a, "radar.swept", serde_json::json!({"sweep": 1}), "k1", b.clone()).unwrap();
            journal.record(
                "m",
                &a,
                "ticket.filed",
                serde_json::json!({"ticket_id": "T-1", "kind": "bug"}),
                "k2",
                b,
            )
            .unwrap();
        }
        let load = load_tolerant(&path, true).unwrap();
        let _ = std::fs::remove_file(&path);

        assert_eq!(load.entries.len(), 3, "issues: {:?}", load.issues);
        assert!(load.issues.is_empty(), "aucune anomalie attendue : {:?}", load.issues);
        let report = verify_chain_report(&load.entries);
        assert!(report.intact, "chaîne rompue à l'index {:?}", report.first_break);
        assert_eq!(report.checked, 3);
    }
}

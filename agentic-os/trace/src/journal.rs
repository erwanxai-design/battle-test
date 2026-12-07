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

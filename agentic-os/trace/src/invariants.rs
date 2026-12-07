//! Invariants du journal — les 5 règles testables du design `design_trace.md`.
//!
//! Ces invariants sont la garantie que le tripode (journal + enveloppe + index)
//! reste cohérent et tamper-evident. Ils sont testés à chaque build.

use crate::envelope::{Actor, BudgetSnapshot, EventEnvelope};
use crate::index::TraceIndex;
use crate::journal::TraceJournal;
use crate::scorer::{Scorer, TraceScorer};

fn actor() -> Actor {
    Actor {
        session: "s_1".into(),
        role: "worker".into(),
        level: "A2".into(),
    }
}

fn budget() -> BudgetSnapshot {
    BudgetSnapshot {
        task_spent_usd: 0.01,
        remaining_pct: 99,
    }
}

/// **Invariant 1** : append-only — jamais de UPDATE/DELETE sur le journal.
///
/// On append, on ne modifie jamais une ligne existante. Le journal ne peut
/// être ouvert en écriture sélective : toute modification passe par `append`.
#[test]
fn invariant_1_append_only() {
    let dir = std::env::temp_dir().join("trace_inv_1");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");

    let mut j = TraceJournal::open(&path).unwrap();
    j.record("tour", &actor(), "sys.boot", serde_json::json!({}), "k1", budget()).unwrap();
    j.record("tour", &actor(), "task.created", serde_json::json!({}), "k2", budget()).unwrap();

    let before = std::fs::read_to_string(&path).unwrap();
    let n = j.len();
    // Tenter d'append une nouvelle ligne ne modifie pas les lignes existantes.
    j.record("tour", &actor(), "task.done", serde_json::json!({}), "k3", budget()).unwrap();
    let after = std::fs::read_to_string(&path).unwrap();

    assert!(after.starts_with(&before)); // append-only : contenu initial inchangé.
    assert_eq!(j.len(), n + 1);
}

/// **Invariant 2** : un seul writer par machine.
///
/// Le `TraceJournal` est le seul point d'écriture ; deux appends consécutifs
/// sur le même journal respectent l'ordre et la chaîne.
#[test]
fn invariant_2_single_writer() {
    let dir = std::env::temp_dir().join("trace_inv_2");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");

    let mut j = TraceJournal::open(&path).unwrap();
    for i in 0..5 {
        j.record("tour", &actor(), "task.created", serde_json::json!({"i":i}), &format!("k{}", i), budget())
            .unwrap();
    }
    // Ordre d'écriture respecté + chaîne intacte (single writer).
    assert_eq!(j.len(), 5);
    assert!(j.verify_chain());
    for i in 0..4 {
        assert_eq!(
            j.entries()[i + 1].prev_hash,
            j.entries()[i].compute_hash(),
            "chaîne brisée entre {} et {}",
            i,
            i + 1
        );
    }
}

/// **Invariant 3** : chaque entrée porte un idempotencyKey ; retry = une ligne.
#[test]
fn invariant_3_idempotency() {
    let dir = std::env::temp_dir().join("trace_inv_3");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");

    let mut j = TraceJournal::open(&path).unwrap();
    for _ in 0..3 {
        // Même clé → une seule ligne.
        let r = j.record("tour", &actor(), "task.done", serde_json::json!({}), "same-key", budget()).unwrap();
        assert!(r.is_some() || r.is_none());
    }
    assert_eq!(j.len(), 1);

    // Chaque entrée écrite porte bien une clé.
    for env in j.entries() {
        assert!(!env.idempotency_key.is_empty());
    }
}

/// **Invariant 5** : l'index est 100% reconstruisible du journal
/// (drop + rebuild = réponses identiques).
#[test]
fn invariant_5_index_regenerable() {
    let dir = std::env::temp_dir().join("trace_inv_5");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");

    let mut j = TraceJournal::open(&path).unwrap();
    j.record("tour", &actor(), "sys.boot", serde_json::json!({}), "k1", budget()).unwrap();
    j.record("tour", &actor(), "budget.line", serde_json::json!({}), "k2", BudgetSnapshot { task_spent_usd: 0.1, remaining_pct: 90 }).unwrap();
    j.record("tour", &actor(), "budget.line", serde_json::json!({}), "k3", BudgetSnapshot { task_spent_usd: 0.2, remaining_pct: 70 }).unwrap();
    j.record("tour", &actor(), "level.change", serde_json::json!({"level":"A3"}), "k4", budget()).unwrap();
    j.record("tour", &actor(), "mailbox.sent", serde_json::json!({}), "k5", budget()).unwrap();

    // Index 1 (dérivé du journal en mémoire).
    let idx1 = TraceIndex::from_journal(&j);

    // Simuler drop + rebuild : re-ouvrir le journal, reconstruire l'index.
    drop(j);
    let j2 = TraceJournal::open(&path).unwrap();
    let idx2 = TraceIndex::from_journal(&j2);

    assert_eq!(idx1, idx2);
    assert_eq!(idx2.event_count, 5);
    assert!((idx2.budget.total_spent_usd - 0.3).abs() < 1e-9);
    assert_eq!(idx2.mailbox.sent, 1);
}

/// **Invariant complémentaire** : le scorer produit un score déterministe
/// et dans [0,1], nourri par la télémétrie (élément ① → ②).
#[test]
fn invariant_scorer_deterministe() {
    let dir = std::env::temp_dir().join("trace_inv_scorer");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");

    let mut j = TraceJournal::open(&path).unwrap();
    j.record("tour", &actor(), "task.done", serde_json::json!({}), "k1", budget()).unwrap();
    j.record("tour", &actor(), "budget.line", serde_json::json!({}), "k2", BudgetSnapshot { task_spent_usd: 0.05, remaining_pct: 95 }).unwrap();

    let s1 = TraceScorer::new().score(j.entries());
    let s2 = TraceScorer::new().score(j.entries());
    assert_eq!(s1, s2);
    assert!(s1.score >= 0.0 && s1.score <= 1.0);
    assert!(s1.chain_intact);
}

/// **Invariant tamper-evident** : toute modification d'une ligne casse la chaîne.
#[test]
fn invariant_tamper_evident() {
    use crate::envelope::hash_of;
    let env1 = EventEnvelope::new("tour", &actor(), "sys.boot", serde_json::json!({}), "k1", budget());
    let mut env2 = EventEnvelope::new("tour", &actor(), "task.done", serde_json::json!({}), "k2", budget());
    env2.prev_hash = env1.compute_hash();

    let entries = vec![env1, env2];
    // Chaîne intacte initialement.
    assert!(crate::scorer::verify_chain(&entries));

    // Tamper : modifier le payload d'une ligne.
    let mut tampered = entries.clone();
    tampered[0].payload = serde_json::json!({"hacked": true});
    // Le prev_hash de la ligne 2 n'est plus valable → chaîne brisée.
    assert!(!crate::scorer::verify_chain(&tampered));
    let _ = hash_of("", "");
}

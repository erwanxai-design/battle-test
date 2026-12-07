//! Scorers — le « scoring » de chaque trace (élément ① RSI).
//!
//! Un scorer évalue un jeu d'enveloppes (une trace) selon des critères
//! déterministes : succès, coût, coût par succès, complétude de la chaîne.
//! C'est la **fonction de réussite** (élément ②) nourrie par la télémétrie
//! (élément ①) — la matière première du flywheel RSI.

use crate::envelope::EventEnvelope;
use crate::events::EventKind;

/// Résultat d'un scoring sur une trace.
#[derive(Debug, Clone, PartialEq)]
pub struct TraceScore {
    /// 0.0 .. 1.0 — score global pondéré.
    pub score: f64,
    /// Nombre d'événements.
    pub event_count: usize,
    /// Nombre de succès (task.done) détectés.
    pub successes: usize,
    /// Nombre d'échecs (task.failed) détectés.
    pub failures: usize,
    /// Coût total (somme des snapshots budget.task_spent_usd).
    pub cost_usd: f64,
    /// Coût par succès.
    pub cost_per_success: f64,
    /// Chaîne de hash intacte (true/false).
    pub chain_intact: bool,
}

/// Interface scorer.
pub trait Scorer {
    /// Évalue une liste d'enveloppes.
    fn score(&self, entries: &[EventEnvelope]) -> TraceScore;
}

/// Scorer standard — pondération déterministe.
///
/// Pondération :
/// - chaîne intacte : 30%
/// - succès vs échecs : 40% (taux de succès)
/// - coût par succès (plus il est bas, meilleure note) : 20%
/// - densité (événements présents) : 10%
#[derive(Debug, Clone, Default)]
pub struct TraceScorer;

impl TraceScorer {
    pub fn new() -> Self {
        TraceScorer
    }
}

impl Scorer for TraceScorer {
    fn score(&self, entries: &[EventEnvelope]) -> TraceScore {
        let event_count = entries.len();
        let mut successes = 0;
        let mut failures = 0;
        let mut cost_usd = 0.0;
        for env in entries {
            match env.event.as_str() {
                "task.done" => successes += 1,
                "task.failed" => failures += 1,
                _ => {}
            }
            if env.event == "budget.line" {
                cost_usd += env.budget.task_spent_usd;
            }
        }

        let total = successes + failures;
        let success_rate = if total == 0 {
            0.0
        } else {
            successes as f64 / total as f64
        };

        // Chaîne intacte : vérifie la chaîne prev_hash.
        let chain_intact = verify_chain(entries);

        // Coût par succès (infini si aucun succès → pénalise).
        let cost_per_success = if successes == 0 {
            f64::INFINITY
        } else {
            cost_usd / successes as f64
        };

        // Complétude : densité = événements / (événements + 1) → 0..1.
        let density = if event_count == 0 {
            0.0
        } else {
            event_count as f64 / (event_count as f64 + 1.0)
        };

        // Coût perçu : plus le coût par succès est bas, plus la note est haute.
        // Normalisation : coût 0 → 1.0 ; coût >= 1.0 → 0.0 (linéaire).
        let cost_score = if cost_per_success.is_finite() {
            (1.0 - (cost_per_success / 1.0).min(1.0)).clamp(0.0, 1.0)
        } else {
            0.0
        };

        let score = 0.30 * if chain_intact { 1.0 } else { 0.0 }
            + 0.40 * success_rate
            + 0.20 * cost_score
            + 0.10 * density;

        TraceScore {
            score: score.clamp(0.0, 1.0),
            event_count,
            successes,
            failures,
            cost_usd,
            cost_per_success,
            chain_intact,
        }
    }
}

/// Vérifie la chaîne de hash d'une liste d'enveloppes.
pub fn verify_chain(entries: &[EventEnvelope]) -> bool {
    use crate::envelope::hash_of;
    let mut expected_prev = hash_of("", "");
    for env in entries {
        if env.prev_hash != expected_prev {
            return false;
        }
        expected_prev = env.compute_hash();
    }
    true
}

/// Détecte un événement de type donné dans la trace.
pub fn has_event(entries: &[EventEnvelope], kind: &EventKind) -> bool {
    entries.iter().any(|e| e.event == kind.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn mk(event: &str, key: &str, spent: f64) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() },
            event,
            serde_json::json!({}),
            key,
            BudgetSnapshot { task_spent_usd: spent, remaining_pct: 90 },
        )
    }

    #[test]
    fn scorer_calcule_score() {
        use crate::envelope::hash_of;
        let scorer = TraceScorer::new();
        let mut entries = vec![
            mk("sys.boot", "k1", 0.0),
            mk("task.created", "k2", 0.0),
            mk("budget.line", "k3", 0.1),
            mk("task.done", "k4", 0.0),
        ];
        // Chaîne valide : chaque prev_hash = hash de la ligne précédente.
        let mut prev = hash_of("", "");
        for env in &mut entries {
            env.prev_hash = prev;
            prev = env.compute_hash();
        }
        let s = scorer.score(&entries);
        assert_eq!(s.event_count, 4);
        assert_eq!(s.successes, 1);
        assert_eq!(s.failures, 0);
        assert!((s.cost_usd - 0.1).abs() < 1e-9);
        assert!(s.chain_intact);
        assert!(s.score > 0.5);
    }

    #[test]
    fn scorer_penalise_echecs() {
        let scorer = TraceScorer::new();
        let entries = vec![
            mk("task.failed", "k1", 0.5),
            mk("budget.line", "k2", 0.5),
        ];
        let s = scorer.score(&entries);
        assert_eq!(s.successes, 0);
        assert_eq!(s.failures, 1);
        assert!(s.score < 0.5);
        assert!(s.cost_per_success.is_infinite());
    }
}

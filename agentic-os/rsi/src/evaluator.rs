//! Élément **④ RSI** — Agents d'évaluation / classifieurs.
//!
//! *« À grande échelle, aucun humain ne peut lire des millions de tokens de
//! trace : des classifieurs ultra-rapides et économiques analysent les traces
//! en continu pour assigner un score de qualité, vérifier la conformité et
//! déclencher des réajustements. »* (mission §4)
//!
//! Ce module comble le trou `book/evaluators/` : un **évaluateur continu** qui
//! lit le journal (`trace/`, élément ①), classe chaque trace, assigne une
//! **qualité** et produit des **receipts** (preuves轻量, falsifiables).
//!
//! Philosophie (§4) : *classer cheap, agir fort*. L'évaluateur est **pur et
//! déterministe** — il ne lance aucun modèle, mais reproduit la logique d'un
//! classificateur rapide (Jev-like) : il mesure la conformité à l'invariant
//! et la qualité intrinsèque de la trace.
//!
//! Chaque action produisant un claim génère un **receipt** : une preuve
//! vérifiable (hash + verdict) que le score a été produit par cet évaluateur
//! sur cette trace exacte (pattern *reelier* — « les agents font des claims,
//! les receipts sont les preuves »).

use serde_json::json;
use trace::envelope::EventEnvelope;
use trace::scorer::{Scorer, TraceScore, TraceScorer};

/// Notation de qualité attribuée par l'évaluateur.
///
/// Alignée sur l'échelle de maturité A0→A4 de la mission §5.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum QualityGrade {
    /// Traçabilité incomplète / chaîne cassée.
    Fail,
    /// Traces présentes, mais pas de réussite mesurable.
    Pass,
    /// Traces complètes + réussite déterministe.
    Good,
    /// Traces complètes + réussite + coût maîtrisé + leçons.
    Excellent,
}

impl QualityGrade {
    pub fn as_str(self) -> &'static str {
        match self {
            QualityGrade::Fail => "fail",
            QualityGrade::Pass => "pass",
            QualityGrade::Good => "good",
            QualityGrade::Excellent => "excellent",
        }
    }
}

/// Receipt : preuve轻量 d'un verdict d'évaluation.
///
/// Contient le hash de la trace évaluée, le verdict, le score et un
/// horodatage de l'évaluation — suffisant pour vérifier qu'un score a été
/// produit par l'évaluateur sur cette trace exacte (falsifiable).
#[derive(Debug, Clone, PartialEq)]
pub struct Receipt {
    /// SHA-256 du jeu d'enveloppes évaluées (trace de la trace).
    pub trace_hash: String,
    /// Verdict de qualité.
    pub grade: QualityGrade,
    /// Score composite (0.0 .. 1.0).
    pub score: f64,
    /// Nombre d'enveloppes évaluées.
    pub event_count: usize,
}

impl Receipt {
    /// Hash déterministe d'un jeu d'enveloppes (concaténation des hashes).
    pub fn trace_hash(entries: &[EventEnvelope]) -> String {
        let mut h = sha2::Sha256::new();
        use sha2::Digest;
        for env in entries {
            h.update(env.compute_hash().as_bytes());
            h.update(b"\n");
        }
        let out = h.finalize();
        out.iter().map(|b| format!("{:02x}", b)).collect()
    }
}

/// Rapport d'évaluation complet pour une trace.
#[derive(Debug, Clone, PartialEq)]
pub struct EvalReport {
    /// Score composite (0.0 .. 1.0).
    pub score: f64,
    /// Notation de qualité.
    pub grade: QualityGrade,
    /// Résultat du scorer élément ① (source).
    pub trace_score: TraceScore,
    /// Receipt associé.
    pub receipt: Receipt,
}

/// Évaluateur continu — classe les traces du journal.
///
/// Reproduit la logique d'un classificateur rapide (Jev-like) : il combine le
/// score déterministe (élément ①/②) avec des règles de conformité
/// (chaîne intacte, présence de leçons, absence de drift) pour attribuer une
/// qualité et produire un receipt.
#[derive(Debug, Clone, Default)]
pub struct Evaluator {
    scorer: TraceScorer,
}

impl Evaluator {
    /// Évaluateur standard.
    pub fn new() -> Self {
        Evaluator { scorer: TraceScorer::new() }
    }

    /// Évalue une trace (liste d'enveloppes).
    pub fn evaluate(&self, entries: &[EventEnvelope]) -> EvalReport {
        let trace_score = self.scorer.score(entries);
        let grade = Self::grade(&trace_score, entries);
        let trace_hash = Receipt::trace_hash(entries);
        let receipt = Receipt {
            trace_hash,
            grade,
            score: trace_score.score,
            event_count: trace_score.event_count,
        };
        EvalReport { score: trace_score.score, grade, trace_score, receipt }
    }

    /// Évalue plusieurs traces (batch continu) et retourne les rapports.
    pub fn evaluate_batch(&self, traces: &[Vec<EventEnvelope>]) -> Vec<EvalReport> {
        traces.iter().map(|t| self.evaluate(t)).collect()
    }

    /// Règle de notation déterministe.
    fn grade(ts: &TraceScore, entries: &[EventEnvelope]) -> QualityGrade {
        if !ts.chain_intact {
            return QualityGrade::Fail;
        }
        if ts.successes == 0 {
            return QualityGrade::Pass;
        }
        // Leçons écrites → signe d'apprentissage (élément ③) présent.
        let has_lessons = entries.iter().any(|e| e.event == "lesson.written");
        let cost_ok = ts.cost_per_success.is_finite() && ts.cost_per_success <= 1.0;
        if has_lessons && cost_ok {
            QualityGrade::Excellent
        } else {
            QualityGrade::Good
        }
    }

    /// Résumé JSON du rapport (pour loggage / audit).
    pub fn report_json(report: &EvalReport) -> serde_json::Value {
        json!({
            "score": report.score,
            "grade": report.grade.as_str(),
            "event_count": report.trace_score.event_count,
            "successes": report.trace_score.successes,
            "failures": report.trace_score.failures,
            "cost_usd": report.trace_score.cost_usd,
            "chain_intact": report.trace_score.chain_intact,
            "receipt_trace_hash": report.receipt.trace_hash,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn actor() -> Actor {
        Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() }
    }

    fn env(event: &str, spent: f64) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &actor(),
            event,
            json!({}),
            &format!("idem_{event}"),
            BudgetSnapshot { task_spent_usd: spent, remaining_pct: 90 },
        )
    }

    /// Trace valide et chaînée.
    fn trace_valide() -> Vec<EventEnvelope> {
        let mut prev = trace::envelope::hash_of("", "");
        let mut out = Vec::new();
        for e in ["sys.boot", "task.created", "task.done", "lesson.written"] {
            let mut env = env(e, 0.1);
            env.prev_hash = prev.clone();
            prev = env.compute_hash();
            out.push(env);
        }
        out
    }

    fn trace_cassee() -> Vec<EventEnvelope> {
        let mut t = trace_valide();
        // Brise la chaîne : altère un prev_hash.
        t[2].prev_hash = "deadbeef".into();
        t
    }

    #[test]
    fn trace_valide_excellent() {
        let ev = Evaluator::new();
        let r = ev.evaluate(&trace_valide());
        assert_eq!(r.grade, QualityGrade::Excellent);
        assert!(r.score > 0.5);
    }

    #[test]
    fn trace_cassee_fail() {
        let ev = Evaluator::new();
        let r = ev.evaluate(&trace_cassee());
        assert_eq!(r.grade, QualityGrade::Fail);
    }

    #[test]
    fn trace_sans_succes_pass() {
        let mut prev = trace::envelope::hash_of("", "");
        let mut out = Vec::new();
        for e in ["sys.boot", "task.created"] {
            let mut env = env(e, 0.1);
            env.prev_hash = prev.clone();
            prev = env.compute_hash();
            out.push(env);
        }
        let ev = Evaluator::new();
        let r = ev.evaluate(&out);
        assert_eq!(r.grade, QualityGrade::Pass);
    }

    #[test]
    fn receipt_trace_hash_deterministe() {
        let t = trace_valide();
        assert_eq!(Receipt::trace_hash(&t), Receipt::trace_hash(&t));
        assert_ne!(Receipt::trace_hash(&t), Receipt::trace_hash(&trace_cassee()));
    }

    #[test]
    fn batch_evalue_plusieurs_traces() {
        let ev = Evaluator::new();
        let reports = ev.evaluate_batch(&[trace_valide(), trace_cassee()]);
        assert_eq!(reports.len(), 2);
        assert_eq!(reports[0].grade, QualityGrade::Excellent);
        assert_eq!(reports[1].grade, QualityGrade::Fail);
    }

    #[test]
    fn report_json_coherent() {
        let ev = Evaluator::new();
        let r = ev.evaluate(&trace_valide());
        let j = Evaluator::report_json(&r);
        assert_eq!(j["grade"], "excellent");
        assert_eq!(j["chain_intact"], true);
        assert!(j["receipt_trace_hash"].as_str().unwrap().len() == 64);
    }

    #[test]
    fn grade_ordonne_croissant() {
        assert!(QualityGrade::Fail < QualityGrade::Pass);
        assert!(QualityGrade::Pass < QualityGrade::Good);
        assert!(QualityGrade::Good < QualityGrade::Excellent);
    }
}

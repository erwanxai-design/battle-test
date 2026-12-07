//! Élément **③ RSI** — Boucle de feedback (data flywheel) : le **writer du signal**.
//!
//! La mission §4 souligne que les événements de signal (`lesson.written`,
//! `approval.asked`, `gate.failed`, `budget.tick`) sont **déjà typés** dans
//! `trace/` (élément ①), mais qu'il manque le **writer** : la routine qui
//! produit systématiquement ces signaux à chaque tour de boucle.
//!
//! Ce module comble ce trou. Un [`FeedbackSignal`] traduit une décision de la
//! boucle (approbation, rejet, leçon, échec de gate) en un événement enveloppé
//! écrit dans le journal via [`FeedbackWriter`]. L'**idempotencyKey** est
//! déterministe (dérivé du contenu) : réécrire un même signal ne produit qu'une
//! seule ligne (invariant 3 du journal, retry = une ligne).
//!
//! Le signal alimente la boucle suivante : c'est la matière qui affine la
//! suite des actions (règle de fer §3 — le signal modifie prompts/règles/poids).

use serde_json::json;
use trace::envelope::{Actor, BudgetSnapshot};
use trace::TraceJournal;

/// Nature du signal écrit dans la boucle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignalKind {
    /// Approbation humaine / système (`approval.asked`).
    Approval,
    /// Rejet (`gate.failed`).
    Rejection,
    /// Leçon écrite après réflexion (`lesson.written`).
    Lesson,
    /// Échec d'une porte (`gate.failed`) — signal d'arrêt.
    GateFailure,
}

impl SignalKind {
    /// Préfixe d'événement associé (préfixe `decision` / `lesson`).
    pub fn event_name(&self) -> &'static str {
        match self {
            SignalKind::Approval => "decision.answered",
            SignalKind::Rejection => "decision.answered",
            SignalKind::Lesson => "lesson.written",
            SignalKind::GateFailure => "gate.failed",
        }
    }

    /// Résultat binaire encode dans le payload (approbation = accepté).
    pub fn accepted(&self) -> bool {
        match self {
            SignalKind::Approval | SignalKind::Lesson => true,
            SignalKind::Rejection | SignalKind::GateFailure => false,
        }
    }
}

/// Un signal de boucle : une décision à inscrire dans le journal.
#[derive(Debug, Clone, PartialEq)]
pub struct FeedbackSignal {
    pub kind: SignalKind,
    /// Acteur associé (session/role/level).
    pub actor: Actor,
    /// Motif textuel (pour diagnostic / réflexion).
    pub reason: String,
    /// Score composite de récompense associé (élément ②), optionnel.
    pub reward_score: Option<f64>,
    /// Coût du run associé (USD), pour le snapshot budget.
    pub cost_usd: f64,
    /// Reste de budget en %.
    pub remaining_pct: u8,
}

impl FeedbackSignal {
    /// Construit un signal.
    pub fn new(
        kind: SignalKind,
        actor: Actor,
        reason: impl Into<String>,
        cost_usd: f64,
        remaining_pct: u8,
    ) -> Self {
        FeedbackSignal {
            kind,
            actor,
            reason: reason.into(),
            reward_score: None,
            cost_usd,
            remaining_pct,
        }
    }

    /// Annote le signal avec le score composite de récompense (élément ②).
    pub fn with_reward(mut self, score: f64) -> Self {
        self.reward_score = Some(score);
        self
    }

    /// **IdempotencyKey déterministe** — hash SHA-256 du contenu normalisé.
    ///
    /// Deux signaux identiques partagent la même clé → écriture unique
    /// (retry = une ligne, invariant 3).
    pub fn idempotency_key(&self) -> String {
        let payload = json!({
            "kind": self.kind.event_name(),
            "accepted": self.kind.accepted(),
            "session": self.actor.session,
            "role": self.actor.role,
            "level": self.actor.level,
            "reason": self.reason,
            "reward": self.reward_score,
            "cost_usd": self.cost_usd,
            "remaining_pct": self.remaining_pct,
        });
        // Hash du JSON normalisé → clé stable et unique.
        let line = payload.to_string();
        let mut h = sha2::Sha256::new();
        use sha2::Digest;
        h.update(line.as_bytes());
        let out = h.finalize();
        out.iter().map(|b| format!("{:02x}", b)).collect()
    }

    /// Payload JSON du signal (inscrit dans l'enveloppe).
    pub fn payload(&self) -> serde_json::Value {
        json!({
            "signal": self.kind.event_name(),
            "accepted": self.kind.accepted(),
            "reason": self.reason,
            "reward_score": self.reward_score,
            "cost_usd": self.cost_usd,
        })
    }
}

/// Writer du signal — inscrit les [`FeedbackSignal`] dans le journal `trace/`.
///
/// C'est le produit manquant de §4 : à chaque tour de boucle, le système
/// appelle [`FeedbackWriter::write`] pour laisser une trace exploitable du
/// signal, alimentant la boucle suivante (et le scorer de l'élément ①).
#[derive(Debug, Clone, Default)]
pub struct FeedbackWriter {
    /// Machine source des signaux écrits.
    machine: String,
}

impl FeedbackWriter {
    /// Crée un writer pour une machine donnée.
    pub fn new(machine: &str) -> Self {
        FeedbackWriter { machine: machine.to_string() }
    }

    /// Écrire un signal dans le journal.
    ///
    /// Renvoie `true` si la ligne a été effectivement écrite, `false` si elle
    /// a été désambiguée par idempotencyKey (retry = aucune nouvelle ligne).
    pub fn write(&self, journal: &mut TraceJournal, signal: &FeedbackSignal) -> bool {
        let budget = BudgetSnapshot {
            task_spent_usd: signal.cost_usd,
            remaining_pct: signal.remaining_pct,
        };
        let key = signal.idempotency_key();
        match journal.record(
            &self.machine,
            &signal.actor,
            signal.kind.event_name(),
            signal.payload(),
            &key,
            budget,
        ) {
            Ok(Some(_)) => true,
            Ok(None) => false, // déduplication (idempotencyKey déjà présent).
            Err(_) => false,    // erreur d'écriture → signal perdu (sans panic).
        }
    }

    /// Écrire plusieurs signaux (ordre conservé).
    ///
    /// Renvoie le nombre de lignes effectivement écrites.
    pub fn write_all(&self, journal: &mut TraceJournal, signals: &[FeedbackSignal]) -> usize {
        signals.iter().filter(|s| self.write(journal, s)).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn actor() -> Actor {
        Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() }
    }

    fn tmp_journal(name: &str) -> TraceJournal {
        let path = std::env::temp_dir().join(format!("rsi_feedback_{name}.jsonl"));
        let _ = std::fs::remove_file(&path);
        TraceJournal::open(path).unwrap()
    }

    #[test]
    fn signal_idempotency_key_deterministe() {
        let s1 = FeedbackSignal::new(SignalKind::Lesson, actor(), "réfléchi", 0.1, 99);
        let s2 = FeedbackSignal::new(SignalKind::Lesson, actor(), "réfléchi", 0.1, 99);
        assert_eq!(s1.idempotency_key(), s2.idempotency_key());
    }

    #[test]
    fn signal_keys_differents_si_contenu_different() {
        let s1 = FeedbackSignal::new(SignalKind::Lesson, actor(), "leçon A", 0.1, 99);
        let s2 = FeedbackSignal::new(SignalKind::Lesson, actor(), "leçon B", 0.1, 99);
        assert_ne!(s1.idempotency_key(), s2.idempotency_key());
    }

    #[test]
    fn ecriture_signal_dans_journal() {
        let mut j = tmp_journal("ecrit");
        let w = FeedbackWriter::new("tour");
        let sig = FeedbackSignal::new(SignalKind::Approval, actor(), "approuvé", 0.2, 80)
            .with_reward(0.74);
        assert!(w.write(&mut j, &sig));
        assert_eq!(j.len(), 1);
        assert_eq!(j.entries()[0].event, "decision.answered");
        assert!(j.verify_chain());
    }

    #[test]
    fn retry_idempotent_ne_double_pas() {
        let mut j = tmp_journal("retry");
        let w = FeedbackWriter::new("tour");
        let sig = FeedbackSignal::new(SignalKind::GateFailure, actor(), "gate bloqué", 0.0, 100);
        assert!(w.write(&mut j, &sig));
        // même signal réécrit → désambiguïsation, aucune nouvelle ligne.
        assert!(!w.write(&mut j, &sig));
        assert_eq!(j.len(), 1);
    }

    #[test]
    fn write_all_compte_lignes_ecrites() {
        let mut j = tmp_journal("all");
        let w = FeedbackWriter::new("tour");
        let sigs = vec![
            FeedbackSignal::new(SignalKind::Lesson, actor(), "l1", 0.1, 99),
            FeedbackSignal::new(SignalKind::Lesson, actor(), "l1", 0.1, 99), // doublon
            FeedbackSignal::new(SignalKind::Rejection, actor(), "r1", 0.2, 80),
        ];
        let n = w.write_all(&mut j, &sigs);
        assert_eq!(n, 2);
        assert_eq!(j.len(), 2);
    }

    #[test]
    fn signal_payload_coherent() {
        let sig = FeedbackSignal::new(SignalKind::GateFailure, actor(), "échec", 0.0, 0)
            .with_reward(0.3);
        let p = sig.payload();
        assert_eq!(p["signal"], "gate.failed");
        assert_eq!(p["accepted"], false);
        assert_eq!(p["reward_score"], 0.3);
    }
}

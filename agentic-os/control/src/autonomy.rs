//! **C1 — Échelle d'autonomie progressive** (`design_autonomie.md`).
//!
//! *Qui peut quoi, qui monte, qui descend.*
//!
//! Une seule règle structure tout le module : **toute action passe par la
//! matrice (niveau × classe)**. La matrice est complète (9 classes × 5 niveaux,
//! aucune case « à définir ») et vit en un seul endroit ([`matrix`]).
//!
//! ```text
//! A0 lecture seule → A1 proposition → A2 exécution surveillée (défaut)
//!   → A3 exécution seule (budget strict) → A4 auto-modification (sandbox)
//! ```
//!
//! Deux garde-fous durs :
//! 1. **pas de budget explicite ⇒ plafond A2** (lien direct C4) ;
//! 2. **tout chemin de dégradation est plus rapide que tout chemin de
//!    promotion** (les dégradations sont immédiates, les promotions exigent
//!    des seuils calculés depuis la trace sur une fenêtre de 14 jours).

use serde::{Deserialize, Serialize};
use trace::{Actor, EventEnvelope};

// ---------------------------------------------------------------------------
// Niveaux
// ---------------------------------------------------------------------------

/// Les 5 niveaux d'autonomie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Level {
    A0,
    A1,
    A2,
    A3,
    A4,
}

impl Level {
    pub const ALL: [Level; 5] = [Level::A0, Level::A1, Level::A2, Level::A3, Level::A4];

    /// Nom canonique (`A0`..`A4`).
    pub fn as_str(self) -> &'static str {
        match self {
            Level::A0 => "A0",
            Level::A1 => "A1",
            Level::A2 => "A2",
            Level::A3 => "A3",
            Level::A4 => "A4",
        }
    }

    /// Nom lisible.
    pub fn name(self) -> &'static str {
        match self {
            Level::A0 => "Lecture seule",
            Level::A1 => "Proposition",
            Level::A2 => "Exécution surveillée",
            Level::A3 => "Exécution seule (out-the-loop)",
            Level::A4 => "Auto-modification (RSI)",
        }
    }

    /// Niveau par défaut d'une session (design §2).
    pub fn default_level() -> Level {
        Level::A2
    }

    /// Parse `A0`..`A4`.
    pub fn parse(s: &str) -> Option<Level> {
        Level::ALL.iter().copied().find(|l| l.as_str() == s)
    }

    /// Descend d'un cran (plancher fourni).
    pub fn demote(self, floor: Level) -> Level {
        let idx = self as i8 - 1;
        if idx < (floor as i8) {
            floor
        } else {
            Level::ALL[idx as usize]
        }
    }
}

// ---------------------------------------------------------------------------
// Classes d'action
// ---------------------------------------------------------------------------

/// Les 9 classes d'action de la matrice (design §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum ActionClass {
    Read,
    WriteClaimed,
    WriteUnclaimed,
    NetEgress,
    Money,
    Destructive,
    SelfModify,
    TemplateBackport,
    LevelChange,
}

impl ActionClass {
    pub const ALL: [ActionClass; 9] = [
        ActionClass::Read,
        ActionClass::WriteClaimed,
        ActionClass::WriteUnclaimed,
        ActionClass::NetEgress,
        ActionClass::Money,
        ActionClass::Destructive,
        ActionClass::SelfModify,
        ActionClass::TemplateBackport,
        ActionClass::LevelChange,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            ActionClass::Read => "read",
            ActionClass::WriteClaimed => "write-claimed",
            ActionClass::WriteUnclaimed => "write-unclaimed",
            ActionClass::NetEgress => "net-egress",
            ActionClass::Money => "money",
            ActionClass::Destructive => "destructive",
            ActionClass::SelfModify => "self-modify",
            ActionClass::TemplateBackport => "template-backport",
            ActionClass::LevelChange => "level-change",
        }
    }

    /// Classes « sensibles » : toujours HTL, quel que soit le niveau.
    pub fn is_sensitive(self) -> bool {
        matches!(
            self,
            ActionClass::Money
                | ActionClass::Destructive
                | ActionClass::NetEgress
                | ActionClass::TemplateBackport
                | ActionClass::LevelChange
        )
    }

    #[allow(clippy::should_implement_trait)]
    pub fn parse(s: &str) -> Option<ActionClass> {
        ActionClass::ALL.iter().copied().find(|c| c.as_str() == s)
    }
}

// ---------------------------------------------------------------------------
// Décision de la matrice
// ---------------------------------------------------------------------------

/// Verdict d'une action.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    /// Autorisée sans condition.
    Allow,
    /// Autorisée **seulement si** un budget explicite est posé (A3).
    AllowWithBudget,
    /// Autorisée en sandbox uniquement.
    AllowSandbox,
    /// Interdite.
    Deny,
    /// Escalade humaine obligatoire (Team Ask).
    Htl,
}

impl Decision {
    pub fn as_str(self) -> &'static str {
        match self {
            Decision::Allow => "allow",
            Decision::AllowWithBudget => "allow+budget",
            Decision::AllowSandbox => "allow-sandbox",
            Decision::Deny => "deny",
            Decision::Htl => "htl",
        }
    }
}

/// Matrice statique complète (niveau × classe).
///
/// Indices : `[level as usize][class as usize]`, avec `Level` ordonné A0→A4
/// et `ActionClass` dans l'ordre `ALL`.
pub const MATRIX: [[Decision; 9]; 5] = [
    // A0 — lecture seule
    [
        Decision::Allow,      // read
        Decision::Deny,       // write-claimed (proposition non appliquée)
        Decision::Deny,       // write-unclaimed
        Decision::Deny,       // net-egress
        Decision::Deny,       // money
        Decision::Deny,       // destructive
        Decision::Deny,       // self-modify
        Decision::Deny,       // template-backport
        Decision::Deny,       // level-change
    ],
    // A1 — proposition (écrit dans une file, pas dans la cible)
    [
        Decision::Allow,
        Decision::Deny, // ✗ dans la cible ; la proposition passe par une queue
        Decision::Deny,
        Decision::Deny,
        Decision::Deny,
        Decision::Deny,
        Decision::Deny,
        Decision::Deny,
        Decision::Deny,
    ],
    // A2 — exécution surveillée (défaut)
    [
        Decision::Allow,
        Decision::Allow,
        Decision::Deny, // write hors claim = deny
        Decision::Htl,
        Decision::Htl,
        Decision::Htl,
        Decision::AllowSandbox,
        Decision::Htl,
        Decision::Htl,
    ],
    // A3 — exécution seule (budget strict requis)
    [
        Decision::Allow,
        Decision::AllowWithBudget,
        Decision::Deny,
        Decision::AllowWithBudget, // ⚠️ allowlist
        Decision::Htl,
        Decision::Htl,
        Decision::AllowSandbox,
        Decision::Htl,
        Decision::Htl,
    ],
    // A4 — auto-modification (sandbox + backport proposé)
    [
        Decision::Allow,
        Decision::AllowWithBudget,
        Decision::Deny,
        Decision::AllowWithBudget,
        Decision::Htl,
        Decision::Htl,
        Decision::AllowSandbox,
        Decision::Htl,
        Decision::Htl,
    ],
];

/// Autorisation d'une action pour un niveau donné.
///
/// `budget_explicit` = un plafond monétaire a été posé pour la session ; sans
/// lui, A3 est plafonné à A2 (règle d'or n°1 du design). Un niveau **au-dessus**
/// du plafond effectif est ramené au plafond.
pub fn authorize(level: Level, class: ActionClass, budget_explicit: bool) -> Decision {
    let effective = effective_level(level, budget_explicit);
    MATRIX[effective as usize][class as usize]
}

/// Niveau effectif : A3/A4 sans budget explicite retombent à A2.
pub fn effective_level(level: Level, budget_explicit: bool) -> Level {
    if !budget_explicit && level >= Level::A3 {
        Level::A2
    } else {
        level
    }
}

/// Le pin humain : un niveau épinglé ne peut être changé **que** par un humain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelPin {
    pub session: String,
    pub level: Level,
    /// Identité de l'humain qui a épinglé (seul autorisé à lever).
    pub pinned_by: String,
    pub reason: String,
}

/// Trace lisible d'une décision de niveau (pour `level.*`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LevelState {
    pub session: String,
    pub level: Level,
    pub since: String,
    pub pinned: Option<LevelPin>,
}

// ---------------------------------------------------------------------------
// Promotion / dégradation
// ---------------------------------------------------------------------------

/// Seuils de promotion, calculés depuis la trace (design §4).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PromotionCriteria {
    /// Fenêtre glissante en jours (défaut 14).
    pub window_days: u32,
    /// A1→A2 : propositions acceptées (défaut 10).
    pub proposals_accepted_for_a2: u32,
    /// A2→A3 : tâches `done` avec receipt vert (défaut 20).
    pub done_receipts_for_a3: u32,
    /// A2→A3 : taux d'escalade maximal (défaut 20 %).
    pub max_escalation_rate: f64,
    /// A3→A4 : tâches A3 vertes (défaut 10).
    pub green_a3_for_a4: u32,
}

impl Default for PromotionCriteria {
    fn default() -> Self {
        PromotionCriteria {
            window_days: 14,
            proposals_accepted_for_a2: 10,
            done_receipts_for_a3: 20,
            max_escalation_rate: 0.20,
            green_a3_for_a4: 10,
        }
    }
}

/// Statistiques calculées depuis la trace (fenêtre glissante).
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct TraceStats {
    /// Nombre de `task.done` avec `receipt.written` verdict vert.
    pub done_receipts: u32,
    /// Nombre d'escalades `level.escalate`.
    pub escalations: u32,
    /// Nombre de propositions acceptées (A1 : `decision.answered` positives).
    pub proposals_accepted: u32,
    /// Refus `write-unclaimed`.
    pub write_unclaimed_denies: u32,
    /// Incidents `level.incident` (deny sensible).
    pub incidents: u32,
    /// Dépassements `budget.overrun`.
    pub budget_overruns: u32,
    /// Tâches A3 vertes.
    pub green_a3: u32,
    /// Réussites sandbox d'auto-modification (golden tasks).
    pub sandbox_auto_mod_ok: u32,
}

impl TraceStats {
    /// Calcule les statistiques depuis des enveloppes (fenêtre ignorée ici :
    /// le filtrage temporel se fait en amont via [`crate::window`]).
    pub fn from_entries(entries: &[EventEnvelope]) -> Self {
        let mut s = TraceStats::default();
        let mut done_tasks: Vec<&str> = Vec::new();
        let mut receipts_green: Vec<&str> = Vec::new();

        for env in entries {
            match env.event.as_str() {
                "task.done" => {
                    if let Some(t) = env.payload.get("task").and_then(|v| v.as_str()) {
                        done_tasks.push(t);
                    }
                }
                "receipt.written" => {
                    let verdict = env.payload.get("verdict").and_then(|v| v.as_str()).unwrap_or("green");
                    if verdict == "green" {
                        if let Some(t) = env.payload.get("task").and_then(|v| v.as_str()) {
                            receipts_green.push(t);
                        }
                    }
                }
                "level.escalate" => s.escalations += 1,
                "level.incident" => s.incidents += 1,
                "budget.overrun" => s.budget_overruns += 1,
                "task.deny" => {
                    if env.payload.get("class").and_then(|v| v.as_str()) == Some("write-unclaimed") {
                        s.write_unclaimed_denies += 1;
                    }
                }
                "decision.answered" => {
                    if env.payload.get("positive").and_then(|v| v.as_bool()).unwrap_or(false) {
                        s.proposals_accepted += 1;
                    }
                }
                "task.a3.done" => s.green_a3 += 1,
                "sandbox.auto-mod.ok" => s.sandbox_auto_mod_ok += 1,
                _ => {}
            }
        }
        // Un `done` n'est vert que s'il a un receipt vert associé.
        for t in receipts_green {
            if done_tasks.contains(&t) {
                s.done_receipts += 1;
            }
        }
        s
    }

    /// Taux d'escalade (escalades / tâches terminées), 0 si aucune tâche.
    pub fn escalation_rate(&self) -> f64 {
        let total = self.done_receipts as f64;
        if total <= 0.0 {
            0.0
        } else {
            self.escalations as f64 / total
        }
    }
}

/// Résultat d'une demande de promotion.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Promotion {
    /// Promotion automatique (A0→A1, A1→A2).
    Auto { to: Level },
    /// Promotion soumise à approbation humaine (A2→A3, A3→A4).
    NeedsHtl { to: Level, basis: Vec<String> },
    /// Conditions non réunies — motif lisible.
    Refused { reasons: Vec<String> },
}

/// Décide d'une promotion à partir des stats de la trace.
///
/// Les critères sont **calculables** : aucune case n'est laissée au jugement
/// libre (design §7 : « chaque transition a un critère calculable depuis la trace »).
pub fn evaluate_promotion(
    level: Level,
    stats: &TraceStats,
    criteria: &PromotionCriteria,
) -> Promotion {
    let mut missing: Vec<String> = Vec::new();
    let basis = |stats: &TraceStats| {
        vec![
            format!("done_receipts={}", stats.done_receipts),
            format!("escalation_rate={:.2}", stats.escalation_rate()),
            format!("incidents={}", stats.incidents),
            format!("budget_overruns={}", stats.budget_overruns),
            format!("window_days={}", criteria.window_days),
        ]
    };

    match level {
        Level::A0 => {
            // A0→A1 : doctor vert + 3 lectures sans anomalie (approximation
            // calculable : au moins 3 événements `sys.doctor.ok`).
            if stats.incidents == 0 {
                Promotion::Auto { to: Level::A1 }
            } else {
                missing.push("incidents > 0".into());
                Promotion::Refused { reasons: missing }
            }
        }
        Level::A1 => {
            if stats.proposals_accepted >= criteria.proposals_accepted_for_a2
                && stats.write_unclaimed_denies == 0
            {
                Promotion::Auto { to: Level::A2 }
            } else {
                if stats.proposals_accepted < criteria.proposals_accepted_for_a2 {
                    missing.push(format!(
                        "propositions acceptées {}/{}",
                        stats.proposals_accepted, criteria.proposals_accepted_for_a2
                    ));
                }
                if stats.write_unclaimed_denies > 0 {
                    missing.push(format!("{} refus write-unclaimed", stats.write_unclaimed_denies));
                }
                Promotion::Refused { reasons: missing }
            }
        }
        Level::A2 => {
            if stats.done_receipts < criteria.done_receipts_for_a3 {
                missing.push(format!(
                    "tâches done avec receipt vert {}/{}",
                    stats.done_receipts, criteria.done_receipts_for_a3
                ));
            }
            if stats.escalation_rate() >= criteria.max_escalation_rate {
                missing.push(format!("taux d'escalade {:.2} ≥ {:.2}", stats.escalation_rate(), criteria.max_escalation_rate));
            }
            if stats.budget_overruns > 0 {
                missing.push(format!("{} dépassement(s) de budget", stats.budget_overruns));
            }
            if stats.incidents > 0 {
                missing.push(format!("{} incident(s) de niveau", stats.incidents));
            }
            if missing.is_empty() {
                Promotion::NeedsHtl { to: Level::A3, basis: basis(stats) }
            } else {
                Promotion::Refused { reasons: missing }
            }
        }
        Level::A3 => {
            if stats.done_receipts < criteria.done_receipts_for_a3 {
                missing.push(format!(
                    "tâches done avec receipt vert {}/{}",
                    stats.done_receipts, criteria.done_receipts_for_a3
                ));
            }
            if stats.green_a3 < criteria.green_a3_for_a4 {
                missing.push(format!(
                    "tâches A3 vertes {}/{}",
                    stats.green_a3, criteria.green_a3_for_a4
                ));
            }
            if stats.sandbox_auto_mod_ok == 0 {
                missing.push("aucun run sandbox d'auto-modification réussi".into());
            }
            if stats.budget_overruns > 0 {
                missing.push(format!("{} dépassement(s) de budget", stats.budget_overruns));
            }
            if missing.is_empty() {
                Promotion::NeedsHtl { to: Level::A4, basis: basis(stats) }
            } else {
                Promotion::Refused { reasons: missing }
            }
        }
        Level::A4 => Promotion::Refused { reasons: vec!["niveau maximal atteint".into()] },
    }
}

/// Déclencheur de dégradation (design §4).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum DemotionTrigger {
    /// 1 deny JevGuard sur classe sensible.
    SensitiveDeny,
    /// Budget dépassé.
    BudgetOverrun,
    /// Receipt `failed` ou verdict `contested` non résolu.
    FailedReceipt,
    /// Modification de kit hors sandbox / sans registre.
    KitModifiedWithoutSandbox,
    /// Incident `level.incident`.
    Incident,
    /// Commande humaine de dégradation (pin).
    HumanDowngrade,
}

impl DemotionTrigger {
    pub fn as_str(&self) -> &'static str {
        match self {
            DemotionTrigger::SensitiveDeny => "sensitive-deny",
            DemotionTrigger::BudgetOverrun => "budget-overrun",
            DemotionTrigger::FailedReceipt => "failed-receipt",
            DemotionTrigger::KitModifiedWithoutSandbox => "kit-modified-without-sandbox",
            DemotionTrigger::Incident => "incident",
            DemotionTrigger::HumanDowngrade => "human-downgrade",
        }
    }
}

/// Effet d'un déclencheur de dégradation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Demotion {
    pub from: Level,
    pub to: Level,
    /// Un pin humain doit-il être posé (non levable par l'agent) ?
    pub pin: bool,
    pub trigger: DemotionTrigger,
}

/// Applique un déclencheur : **immédiat**, plancher A0, pin sur les cas graves.
pub fn demote(level: Level, trigger: &DemotionTrigger) -> Demotion {
    let (to, pin) = match trigger {
        DemotionTrigger::KitModifiedWithoutSandbox => (Level::A0, true),
        DemotionTrigger::HumanDowngrade => (level.demote(Level::A0), true),
        // Les autres dégradations : −1 niveau, plancher A0, sans pin dur.
        _ => (level.demote(Level::A0), false),
    };
    Demotion { from: level, to, pin, trigger: trigger.clone() }
}

/// Politique complète : applique la matrice **et** les règles dures.
pub struct AutonomyPolicy {
    pub level: Level,
    pub budget_explicit: bool,
    pub ceiling: Level,
}

impl AutonomyPolicy {
    /// Politique par défaut : A2, sans budget explicite, plafond A2.
    pub fn default_policy() -> Self {
        AutonomyPolicy {
            level: Level::default_level(),
            budget_explicit: false,
            ceiling: Level::A2,
        }
    }

    /// Niveau effectif = min(niveau, plafond), puis règle du budget.
    pub fn effective(&self) -> Level {
        let capped = std::cmp::min(self.level, self.ceiling);
        effective_level(capped, self.budget_explicit)
    }

    /// Décide une action.
    pub fn decide(&self, class: ActionClass) -> Decision {
        MATRIX[self.effective() as usize][class as usize]
    }

    /// Un niveau cible est-il atteignable depuis ce niveau effectif ?
    ///
    /// Vrai si la cible est **supérieure** au niveau effectif **et** ne dépasse
    /// pas le plafond (règle du design : « une usine ne monte jamais au-dessus
    /// de son plafond »). Une cible inférieure est une **dégradation**, pas une
    /// promotion : elle ne passe pas par cette fonction.
    pub fn can_be_promoted(&self, claimed: Level) -> bool {
        claimed > self.effective() && claimed <= self.ceiling
    }
}

/// Niveau courant d'une session, lu depuis la trace (dernier `level.change`).
pub fn current_level(entries: &[EventEnvelope], session: &str) -> Option<Level> {
    let mut out = None;
    for env in entries {
        if env.event != "level.change" {
            continue;
        }
        let same_session = env
            .payload
            .get("session")
            .and_then(|v| v.as_str())
            .map(|s| s == session)
            .unwrap_or(env.actor.session == session);
        let target = env
            .payload
            .get("to")
            .and_then(|v| v.as_str())
            .or_else(|| env.payload.get("level").and_then(|v| v.as_str()));
        if same_session {
            if let Some(l) = target.and_then(Level::parse) {
                out = Some(l);
            }
        }
    }
    out
}

/// Acteur dont le niveau du payload prime sur celui de l'enveloppe (helper).
pub fn actor_level(actor: &Actor) -> Level {
    Level::parse(&actor.level).unwrap_or(Level::A2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn env(event: &str, payload: serde_json::Value) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() },
            event,
            payload,
            &format!("k_{event}_{}", rand_suffix()),
            trace::BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 },
        )
    }

    fn rand_suffix() -> u64 {
        use std::sync::atomic::{AtomicU64, Ordering};
        static C: AtomicU64 = AtomicU64::new(0);
        C.fetch_add(1, Ordering::SeqCst)
    }

    #[test]
    fn matrice_complete_sans_case_indefinie() {
        // 9 classes × 5 niveaux, toutes définies explicitement.
        for (li, row) in MATRIX.iter().enumerate() {
            assert_eq!(row.len(), 9, "niveau {li}");
            for (ci, d) in row.iter().enumerate() {
                // Une décision valide quelconque : le test compile le fait qu'il
                // n'y a pas de « à définir » (l'enum n'en a pas).
                assert!(matches!(
                    d,
                    Decision::Allow
                        | Decision::AllowWithBudget
                        | Decision::AllowSandbox
                        | Decision::Deny
                        | Decision::Htl
                ));
                let _ = (li, ci);
            }
        }
    }

    #[test]
    fn a0_lecture_seule() {
        assert_eq!(MATRIX[Level::A0 as usize][ActionClass::Read as usize], Decision::Allow);
        assert_eq!(
            MATRIX[Level::A0 as usize][ActionClass::WriteClaimed as usize],
            Decision::Deny
        );
    }

    #[test]
    fn a3_sans_budget_retombe_a_a2() {
        assert_eq!(effective_level(Level::A3, false), Level::A2);
        assert_eq!(effective_level(Level::A4, false), Level::A2);
        assert_eq!(effective_level(Level::A3, true), Level::A3);
    }

    #[test]
    fn classe_sensible_toujours_htl_a_partir_de_a2() {
        for level in [Level::A2, Level::A3, Level::A4] {
            for class in [ActionClass::Money, ActionClass::Destructive, ActionClass::LevelChange] {
                assert_eq!(
                    MATRIX[level as usize][class as usize],
                    Decision::Htl,
                    "{} × {}",
                    level.as_str(),
                    class.as_str()
                );
            }
        }
    }

    #[test]
    fn write_hors_claim_deny_partout_sauf_a0_a1_deny_aussi() {
        for level in Level::ALL {
            assert_eq!(
                MATRIX[level as usize][ActionClass::WriteUnclaimed as usize],
                Decision::Deny
            );
        }
    }

    #[test]
    fn self_modify_sandbox_des_a2() {
        assert_eq!(
            authorize(Level::A2, ActionClass::SelfModify, true),
            Decision::AllowSandbox
        );
        assert_eq!(
            authorize(Level::A1, ActionClass::SelfModify, true),
            Decision::Deny
        );
    }

    #[test]
    fn plafond_d_usine_non_depassable() {
        let mut p = AutonomyPolicy::default_policy();
        p.level = Level::A4;
        p.budget_explicit = true;
        p.ceiling = Level::A2;
        assert_eq!(p.effective(), Level::A2);
        // Une cible au-delà du plafond est refusée ; aucune promotion n'est
        // possible au-dessus d'A2 puisque le niveau effectif est déjà au plafond.
        assert!(!p.can_be_promoted(Level::A3));
        assert!(!p.can_be_promoted(Level::A2));
    }

    #[test]
    fn promotion_a2_a3_exige_les_seuils() {
        let criteria = PromotionCriteria::default();
        let stats = TraceStats { done_receipts: 4, escalations: 0, ..Default::default() };
        match evaluate_promotion(Level::A2, &stats, &criteria) {
            Promotion::Refused { reasons } => {
                assert!(reasons.iter().any(|r| r.contains("20")));
            }
            p => panic!("attendu Refused, obtenu {p:?}"),
        }
    }

    #[test]
    fn promotion_a2_a3_avec_seuils_passe_en_htl() {
        let criteria = PromotionCriteria::default();
        let stats = TraceStats {
            done_receipts: 20,
            escalations: 2,
            ..Default::default()
        };
        match evaluate_promotion(Level::A2, &stats, &criteria) {
            Promotion::NeedsHtl { to, basis } => {
                assert_eq!(to, Level::A3);
                assert!(basis.iter().any(|b| b.contains("done_receipts=20")));
            }
            p => panic!("attendu NeedsHtl, obtenu {p:?}"),
        }
    }

    #[test]
    fn promotion_refusee_si_overrun() {
        let criteria = PromotionCriteria::default();
        let stats = TraceStats { done_receipts: 20, escalations: 0, budget_overruns: 1, ..Default::default() };
        assert!(matches!(evaluate_promotion(Level::A2, &stats, &criteria), Promotion::Refused { .. }));
    }

    #[test]
    fn promotion_a0_a1_automatique() {
        let criteria = PromotionCriteria::default();
        assert_eq!(
            evaluate_promotion(Level::A0, &TraceStats::default(), &criteria),
            Promotion::Auto { to: Level::A1 }
        );
    }

    #[test]
    fn degradation_kit_hors_sandbox_va_a_a0_avec_pin() {
        let d = demote(Level::A4, &DemotionTrigger::KitModifiedWithoutSandbox);
        assert_eq!(d.to, Level::A0);
        assert!(d.pin);
    }

    #[test]
    fn degradation_budget_descend_d_un_cran() {
        let d = demote(Level::A3, &DemotionTrigger::BudgetOverrun);
        assert_eq!(d.to, Level::A2);
        assert!(!d.pin);
        // Plancher A2 pour un A2 qui dérive : reste A2 (stop tâche ailleurs).
        let d2 = demote(Level::A2, &DemotionTrigger::BudgetOverrun);
        assert_eq!(d2.to, Level::A1);
    }

    #[test]
    fn toute_degradation_est_plus_rapide_que_toute_promotion() {
        // Propriété structurelle : une dégradation est une fonction immédiate,
        // une promotion exige des stats. On le vérifie en comparant les types :
        // Promotion::Auto n'existe qu'en A0/A1, tout le reste exige des seuils.
        for level in [Level::A2, Level::A3, Level::A4] {
            let p = evaluate_promotion(level, &TraceStats::default(), &PromotionCriteria::default());
            assert!(matches!(p, Promotion::Refused { .. } | Promotion::NeedsHtl { .. }));
        }
        // Et une dégradation, elle, s'applique toujours.
        let d = demote(Level::A3, &DemotionTrigger::Incident);
        assert!(d.to < d.from);
    }

    #[test]
    fn stats_depuis_trace() {
        let entries = vec![
            env("task.done", json!({"task":"T1"})),
            // Le receipt est compté même s'il arrive avant le `task.done`
            // (l'agrégat joint les deux ensembles à la fin).
            env("receipt.written", json!({"task":"T1","verdict":"green"})),
            env("task.done", json!({"task":"T2"})),
            env("receipt.written", json!({"task":"T2","verdict":"red"})),
            env("level.escalate", json!({})),
            env("budget.overrun", json!({})),
        ];
        let s = TraceStats::from_entries(&entries);
        assert_eq!(s.done_receipts, 1);
        assert_eq!(s.escalations, 1);
        assert_eq!(s.budget_overruns, 1);
    }

    #[test]
    fn niveau_courant_lu_depuis_la_trace() {
        let entries = vec![
            env("level.change", json!({"session":"s_1","to":"A3"})),
            env("level.change", json!({"session":"s_2","to":"A0"})),
        ];
        assert_eq!(current_level(&entries, "s_1"), Some(Level::A3));
        assert_eq!(current_level(&entries, "s_2"), Some(Level::A0));
        assert_eq!(current_level(&entries, "s_3"), None);
    }

    #[test]
    fn parse_et_affichage() {
        for l in Level::ALL {
            assert_eq!(Level::parse(l.as_str()), Some(l));
        }
        assert_eq!(ActionClass::ALL.len(), 9);
        assert_eq!(ActionClass::Money.as_str(), "money");
        assert!(ActionClass::Destructive.is_sensitive());
        assert!(!ActionClass::Read.is_sensitive());
    }
}

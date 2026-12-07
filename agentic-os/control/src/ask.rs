//! **C3 — Team Ask** : l'escalade humaine + le decision ledger
//! (`design_team_ask.md`).
//!
//! *Out-the-loop ne marche que si « monter à l'humain » est plus fiable que de
//! rester dans la boucle.*
//!
//! Deux invariants portent tout le module :
//! 1. **liste fermée de 10 déclencheurs** — toute autre « question à l'humain »
//!    est un bug de design ([`AskTrigger::ALL`]) ;
//! 2. **`default = stop`** — une expiration produit `blocked`, **jamais** une
//!    action (fail-closed humain aussi).
//!
//! Le ledger est technique : les événements `decision.*` du journal. Les vues
//! (`decisions.md`, `GET /v1/decisions`) sont **générées** depuis ce ledger.

use serde::{Deserialize, Serialize};

use crate::ids::deterministic_id;

// ---------------------------------------------------------------------------
// Déclencheurs (liste fermée)
// ---------------------------------------------------------------------------

/// Les 10 déclencheurs d'Ask (dernière màj 2026-12-05 dans le design).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum AskTrigger {
    /// 1 — classe `money` / `destructive` / `net-egress` hors allowlist.
    SensitiveClass,
    /// 2 — `budget.exhausted` → top-up / stop / re-scoped.
    BudgetExhausted,
    /// 3 — promotion A2→A3 ou A3→A4.
    Promotion,
    /// 4 — verdict jury `contested` ou score < 0.5.
    JuryContested,
    /// 5 — `template-backport` / modification de gabarit L1–L4.
    TemplateBackport,
    /// 6 — pin humain à lever.
    PinRelease,
    /// 7 — boucle détectée (> K itérations même ticket).
    LoopDetected,
    /// 8 — question hors périmètre de rôle.
    OutOfRole,
    /// 9 — incident `level.incident` (deny sensible).
    Incident,
    /// 10 — retire / upgrade d'usine (ajout daté 2026-12-05).
    FactoryLifecycle,
}

impl AskTrigger {
    /// Liste **fermée** — 10 entrées, pas une de plus.
    pub const ALL: [AskTrigger; 10] = [
        AskTrigger::SensitiveClass,
        AskTrigger::BudgetExhausted,
        AskTrigger::Promotion,
        AskTrigger::JuryContested,
        AskTrigger::TemplateBackport,
        AskTrigger::PinRelease,
        AskTrigger::LoopDetected,
        AskTrigger::OutOfRole,
        AskTrigger::Incident,
        AskTrigger::FactoryLifecycle,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            AskTrigger::SensitiveClass => "sensitive-class",
            AskTrigger::BudgetExhausted => "budget",
            AskTrigger::Promotion => "level",
            AskTrigger::JuryContested => "jury",
            AskTrigger::TemplateBackport => "backport",
            AskTrigger::PinRelease => "pin",
            AskTrigger::LoopDetected => "loop",
            AskTrigger::OutOfRole => "role",
            AskTrigger::Incident => "incident",
            AskTrigger::FactoryLifecycle => "retire",
        }
    }

    /// Qui répond par défaut.
    pub fn default_responder(self) -> &'static str {
        match self {
            AskTrigger::JuryContested => "tout humain (premier venu)",
            AskTrigger::PinRelease => "celui qui a pinné (personne d'autre)",
            AskTrigger::OutOfRole => "le rôle désigné",
            _ => "owner",
        }
    }

    /// Délai de relance (SLA) en heures — design §5.
    pub fn sla_hours(self) -> u32 {
        match self {
            AskTrigger::Incident => 4,
            AskTrigger::Promotion | AskTrigger::TemplateBackport | AskTrigger::FactoryLifecycle => 7 * 24,
            _ => 24,
        }
    }

    /// Décision structurante ? (`review_date` obligatoire au ledger).
    pub fn is_structural(self) -> bool {
        matches!(
            self,
            AskTrigger::Promotion
                | AskTrigger::TemplateBackport
                | AskTrigger::FactoryLifecycle
                | AskTrigger::PinRelease
        )
    }

    /// Parse le nom du déclencheur.
    pub fn parse(s: &str) -> Option<AskTrigger> {
        AskTrigger::ALL.iter().copied().find(|t| t.as_str() == s)
    }
}

// ---------------------------------------------------------------------------
// L'objet Ask unique
// ---------------------------------------------------------------------------

/// Valeur forcée du champ `default` (serde) : jamais « continuer ».
fn default_stop() -> &'static str {
    "stop"
}

/// Statut d'un Ask.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AskStatus {
    Asked,
    Answered,
    Expired,
}

impl AskStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            AskStatus::Asked => "asked",
            AskStatus::Answered => "answered",
            AskStatus::Expired => "expired",
        }
    }
}

/// Une option d'Ask — **toujours** avec ses effets concrets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AskOption {
    pub id: String,
    pub label: String,
    /// Conséquences concrètes (coût, niveau, périmètre).
    pub effects: Vec<String>,
}

impl AskOption {
    pub fn new(id: &str, label: &str, effects: &[&str]) -> Self {
        AskOption {
            id: id.into(),
            label: label.into(),
            effects: effects.iter().map(|s| s.to_string()).collect(),
        }
    }
}

/// L'Ask — l'objet **unique** de toutes les escalades (design §3).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ask {
    pub id: String,
    /// Tâche d'origine (la conversation reste la sienne).
    pub task: String,
    /// Identifiant de conversation où l'Ask reste.
    pub conversation: String,
    /// Une phrase — pas un rapport.
    pub question: String,
    pub trigger: AskTrigger,
    pub options: Vec<AskOption>,
    /// Citations (`fichier:ligne`, URL) au lieu d'un pavé.
    pub citations: Vec<String>,
    /// Contexte chiffré minimal (`spent`, `level`).
    pub spent: String,
    pub level: String,
    /// **Toujours** `stop` par défaut (règle §3.3). Sérialisé dans le JSON,
    /// mais forcé à `stop` au chargement : une valeur entrante est ignorée.
    #[serde(skip_deserializing, default = "default_stop")]
    pub default: &'static str,
    /// `None` = pas d'échéance explicite (l'Ask reste `asked`).
    pub deadline: Option<String>,
    pub status: AskStatus,
    pub asked_ts: String,
}

impl Ask {
    /// Règle 1 : « une question, pas un rapport ».
    pub const MAX_QUESTION_CHARS: usize = 160;

    /// Création avec validation du contenu (règles §3.1–3.3).
    pub fn new(
        task: &str,
        conversation: &str,
        question: &str,
        trigger: AskTrigger,
        options: Vec<AskOption>,
        citations: &[&str],
        spent: &str,
        level: &str,
    ) -> Result<Ask, AskError> {
        let question = question.trim();
        if question.is_empty() || question.len() > Self::MAX_QUESTION_CHARS {
            return Err(AskError::QuestionTooLong);
        }
        if options.len() < 2 {
            return Err(AskError::NotEnoughOptions);
        }
        for o in &options {
            if o.effects.is_empty() {
                return Err(AskError::OptionWithoutEffects(o.id.clone()));
            }
        }
        let id = deterministic_id("ask", &format!("{task}|{conversation}|{trigger:?}|{question}"));
        Ok(Ask {
            id,
            task: task.into(),
            conversation: conversation.into(),
            question: question.into(),
            trigger,
            options,
            citations: citations.iter().map(|s| s.to_string()).collect(),
            spent: spent.into(),
            level: level.into(),
            default: "stop",
            deadline: None,
            status: AskStatus::Asked,
            asked_ts: trace::envelope::now_iso(),
        })
    }

    /// Options standard pour un dépassement de budget (C4 §6).
    pub fn budget_options() -> Vec<AskOption> {
        vec![
            AskOption::new("top-up", "Relever le plafond", &["budget += X", "trace: budget.grant (HTL)"]),
            AskOption::new("stop", "Arrêter la tâche", &["task → blocked", "aucune dépense supplémentaire"]),
            AskOption::new(
                "re-scoped",
                "Réduire le périmètre",
                &["nouveau ticket plus petit", "budget re-posé au claim"],
            ),
        ]
    }

    /// La réponse par défaut quand personne ne répond (fail-closed).
    pub fn default_resolution(&self) -> Resolution {
        Resolution {
            ask_id: self.id.clone(),
            task: self.task.clone(),
            option: "stop".into(),
            decider: "default".into(),
            status: AskStatus::Expired,
            task_state: TaskState::Blocked,
            review_date: None,
        }
    }

    /// Répond à l'Ask (une fois, définitivement).
    pub fn answer(&self, option: &str, decider: &str, review_date: Option<&str>) -> Result<Resolution, AskError> {
        if self.status != AskStatus::Asked {
            return Err(AskError::AlreadyResolved);
        }
        if !self.options.iter().any(|o| o.id == option) {
            return Err(AskError::UnknownOption(option.into()));
        }
        // Décisions structurelles : review_date obligatoire (design §4).
        if self.trigger.is_structural() && review_date.is_none() {
            return Err(AskError::ReviewDateRequired);
        }
        Ok(Resolution {
            ask_id: self.id.clone(),
            task: self.task.clone(),
            option: option.into(),
            decider: decider.into(),
            status: AskStatus::Answered,
            task_state: if option == "stop" { TaskState::Blocked } else { TaskState::Unblocked },
            review_date: review_date.map(String::from),
        })
    }

    /// Clé d'idempotence de l'émission (déterministe : un rejeu = une ligne).
    pub fn idempotency_key(&self) -> String {
        crate::ids::idempotency_key(&format!("decision.asked/{}", self.id))
    }

    /// Payload `decision.asked` pour le journal.
    pub fn asked_payload(&self) -> serde_json::Value {
        serde_json::json!({
            "ask": self.id,
            "task": self.task,
            "conversation": self.conversation,
            "question": self.question,
            "trigger": self.trigger.as_str(),
            "options": self.options,
            "citations": self.citations,
            "spent": self.spent,
            "level": self.level,
            "default": self.default,
            "status": self.status.as_str(),
        })
    }
}

/// Erreurs de construction / réponse d'un Ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskError {
    QuestionTooLong,
    NotEnoughOptions,
    OptionWithoutEffects(String),
    AlreadyResolved,
    UnknownOption(String),
    ReviewDateRequired,
}

impl std::fmt::Display for AskError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AskError::QuestionTooLong => write!(f, "ASK_QUESTION_TOO_LONG (>160)"),
            AskError::NotEnoughOptions => write!(f, "ASK_NOT_ENOUGH_OPTIONS (<2)"),
            AskError::OptionWithoutEffects(o) => write!(f, "ASK_OPTION_WITHOUT_EFFECTS: {o}"),
            AskError::AlreadyResolved => write!(f, "ASK_ALREADY_RESOLVED"),
            AskError::UnknownOption(o) => write!(f, "ASK_UNKNOWN_OPTION: {o}"),
            AskError::ReviewDateRequired => write!(f, "ASK_REVIEW_DATE_REQUIRED"),
        }
    }
}

impl std::error::Error for AskError {}

/// État de la tâche après résolution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TaskState {
    Blocked,
    Unblocked,
}

/// Ligne du decision ledger (résolution d'un Ask).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Resolution {
    pub ask_id: String,
    pub task: String,
    pub option: String,
    pub decider: String,
    pub status: AskStatus,
    pub task_state: TaskState,
    /// Obligatoire pour les décisions structurelles.
    pub review_date: Option<String>,
}

impl Resolution {
    /// Clé d'idempotence de la réponse (déterministe : un rejeu = une ligne).
    pub fn idempotency_key(&self) -> String {
        crate::ids::idempotency_key(&format!("{}/{}", self.ask_id, self.option))
    }

    /// Payload `decision.answered` (ou `decision.expired` si `default`).
    pub fn payload(&self) -> serde_json::Value {
        serde_json::json!({
            "ask": self.ask_id,
            "task": self.task,
            "option": self.option,
            "decider": self.decider,
            "status": self.status.as_str(),
            "task_state": match self.task_state { TaskState::Blocked => "blocked", TaskState::Unblocked => "unblocked" },
            "review_date": self.review_date,
            "positive": self.option != "stop",
        })
    }

    /// Nom d'événement à écrire dans le journal.
    pub fn event(&self) -> &'static str {
        match self.status {
            AskStatus::Expired => "decision.expired",
            _ => "decision.answered",
        }
    }
}

// ---------------------------------------------------------------------------
// Vue du ledger (générée depuis le journal)
// ---------------------------------------------------------------------------

/// Une ligne de la vue `decisions.md` (génération seule, jamais éditée).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DecisionRow {
    pub asked_ts: Option<String>,
    pub answered_ts: Option<String>,
    pub question: String,
    pub trigger: String,
    pub option: Option<String>,
    pub decider: Option<String>,
    pub status: String,
}

impl DecisionRow {
    /// Ligne Markdown (format `decisions.md`).
    pub fn to_markdown(&self) -> String {
        format!(
            "| {} | {} | {} | {} | {} | {} |",
            self.asked_ts.as_deref().unwrap_or("—"),
            self.question,
            self.trigger,
            self.option.as_deref().unwrap_or("—"),
            self.decider.as_deref().unwrap_or("—"),
            self.status
        )
    }
}

/// En-tête du fichier généré.
pub const DECISIONS_MD_HEADER: &str = "| date | question | classe | option | qui | statut |\n|---|---|---|---|---|---|\n";

/// Construit la vue `decisions.md` depuis les enveloppes du journal.
pub fn decisions_view(entries: &[trace::EventEnvelope]) -> Vec<DecisionRow> {
    use std::collections::BTreeMap;

    let mut rows: BTreeMap<String, DecisionRow> = BTreeMap::new();
    for env in entries {
        match env.event.as_str() {
            "decision.asked" => {
                let id = env.payload.get("ask").and_then(|v| v.as_str()).unwrap_or("").to_string();
                let row = rows.entry(id).or_insert_with(|| DecisionRow {
                    asked_ts: None,
                    answered_ts: None,
                    question: String::new(),
                    trigger: String::new(),
                    option: None,
                    decider: None,
                    status: "asked".into(),
                });
                row.asked_ts = Some(env.ts.clone());
                row.question = env.payload.get("question").and_then(|v| v.as_str()).unwrap_or("").to_string();
                row.trigger = env.payload.get("trigger").and_then(|v| v.as_str()).unwrap_or("").to_string();
            }
            "decision.answered" | "decision.expired" => {
                let id = env.payload.get("ask").and_then(|v| v.as_str()).unwrap_or("").to_string();
                if let Some(row) = rows.get_mut(&id) {
                    row.answered_ts = Some(env.ts.clone());
                    row.option = env.payload.get("option").and_then(|v| v.as_str()).map(String::from);
                    row.decider = env.payload.get("decider").and_then(|v| v.as_str()).map(String::from);
                    row.status = env.payload.get("status").and_then(|v| v.as_str()).unwrap_or("answered").to_string();
                }
            }
            _ => {}
        }
    }
    rows.into_values().collect()
}

// ---------------------------------------------------------------------------
// Boucle de réponse (SLA, relance, oubli)
// ---------------------------------------------------------------------------

/// État du suivi d'un Ask dans la boucle de réponse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AskTracker {
    pub ask_id: String,
    pub trigger: AskTrigger,
    /// Heures écoulées depuis l'émission.
    pub hours_elapsed: u32,
    /// Nombre de relances déjà émises.
    pub reminders_sent: u32,
}

/// Action décidée par la boucle de réponse.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AskLoopAction {
    /// Rien à faire (sous le SLA).
    Wait,
    /// Une relance (maximum **1 par jour**, dans la même conversation).
    Remind,
    /// Expiration : l'Ask devient `expired`, la tâche `blocked`.
    Expire,
    /// Digest quotidien (un seul message listant les asks ouverts).
    Digest { open_asks: usize },
}

impl AskTracker {
    pub fn new(ask_id: &str, trigger: AskTrigger) -> Self {
        AskTracker { ask_id: ask_id.into(), trigger, hours_elapsed: 0, reminders_sent: 0 }
    }

    /// Fait avancer le temps de `hours` heures et décide de l'action.
    ///
    /// Règles §5 : relance seulement **après le SLA** et **au plus 1/jour** ;
    /// expiration à 2× le SLA (fenêtre d'acceptation des réponses tardives
    /// tant que la tâche est `blocked`).
    pub fn tick(&mut self, hours: u32) -> AskLoopAction {
        self.hours_elapsed = self.hours_elapsed.saturating_add(hours);
        let sla = self.trigger.sla_hours();
        if self.hours_elapsed >= sla * 2 {
            return AskLoopAction::Expire;
        }
        if self.hours_elapsed >= sla {
            // Au moins une relance dès le SLA (sinon un SLA court n'en aurait
            // jamais), puis rythme maximal d'une par 24 h de présence.
            let allowed_reminders = (self.hours_elapsed / 24).max(1);
            if self.reminders_sent < allowed_reminders {
                self.reminders_sent += 1;
                return AskLoopAction::Remind;
            }
        }
        // NOTE : `Expire` est décidé par le propriétaire de la tâche (à
        // `2 × SLA`) ; la relance ne l'anticipe jamais.
        AskLoopAction::Wait
    }

    /// Digest quotidien : un seul message pour `open_asks` asks ouverts.
    pub fn daily_digest(open_asks: usize) -> AskLoopAction {
        if open_asks == 0 {
            AskLoopAction::Wait
        } else {
            AskLoopAction::Digest { open_asks }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn ask() -> Ask {
        Ask::new(
            "T42",
            "conv-1",
            "Le plafond de la tâche est atteint : relever, arrêter ou réduire ?",
            AskTrigger::BudgetExhausted,
            Ask::budget_options(),
            &["trace/journal/events.jsonl:120"],
            "0.98 / 1.00 USD",
            "A3",
        )
        .unwrap()
    }

    fn env(event: &str, payload: serde_json::Value, key: &str) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() },
            event,
            payload,
            key,
            BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 },
        )
    }

    #[test]
    fn liste_fermee_de_dix_declencheurs() {
        assert_eq!(AskTrigger::ALL.len(), 10);
        let mut names: Vec<&str> = AskTrigger::ALL.iter().map(|t| t.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), 10);
    }

    #[test]
    fn ask_valide_porte_ses_effets_et_default_stop() {
        let a = ask();
        assert_eq!(a.default, "stop");
        assert!(a.options.iter().all(|o| !o.effects.is_empty()));
        assert!(!a.citations.is_empty());
        assert_eq!(a.status, AskStatus::Asked);
    }

    #[test]
    fn ask_refuse_question_trop_longue() {
        let long = "x".repeat(161);
        let e = Ask::new("T", "c", &long, AskTrigger::OutOfRole, Ask::budget_options(), &[], "", "A2");
        assert_eq!(e.unwrap_err(), AskError::QuestionTooLong);
    }

    #[test]
    fn ask_refuse_option_sans_effets() {
        let opts = vec![
            AskOption { id: "a".into(), label: "A".into(), effects: vec![] },
            AskOption::new("b", "B", &["x"]),
        ];
        let e = Ask::new("T", "c", "q", AskTrigger::LoopDetected, opts, &[], "", "A2");
        assert_eq!(e.unwrap_err(), AskError::OptionWithoutEffects("a".into()));
    }

    #[test]
    fn expiration_produit_blocked_jamais_action() {
        let a = ask();
        let r = a.default_resolution();
        assert_eq!(r.status, AskStatus::Expired);
        assert_eq!(r.option, "stop");
        assert_eq!(r.task_state, TaskState::Blocked);
        assert_eq!(r.event(), "decision.expired");
    }

    #[test]
    fn reponse_unique_et_definitive() {
        let a = ask();
        let r = a.answer("top-up", "erwan", None).unwrap();
        assert_eq!(r.status, AskStatus::Answered);
        assert_eq!(r.task_state, TaskState::Unblocked);
        assert_eq!(r.event(), "decision.answered");
        // Une décision opérationnelle n'exige pas de review_date.
        let mut already = ask();
        already.status = AskStatus::Answered;
        assert_eq!(already.answer("stop", "erwan", None).unwrap_err(), AskError::AlreadyResolved);
    }

    #[test]
    fn decision_structurelle_exige_une_revue() {
        let a = Ask::new(
            "T7",
            "conv",
            "Passer la session de A2 à A3 ?",
            AskTrigger::Promotion,
            Ask::budget_options(),
            &["trace:90"],
            "0.20 USD",
            "A2",
        )
        .unwrap();
        assert_eq!(a.answer("top-up", "erwan", None).unwrap_err(), AskError::ReviewDateRequired);
        let ok = a.answer("top-up", "erwan", Some("2027-01-15")).unwrap();
        assert_eq!(ok.review_date.as_deref(), Some("2027-01-15"));
    }

    #[test]
    fn sla_par_classe() {
        assert_eq!(AskTrigger::Incident.sla_hours(), 4);
        assert_eq!(AskTrigger::JuryContested.sla_hours(), 24);
        assert_eq!(AskTrigger::Promotion.sla_hours(), 168);
    }

    #[test]
    fn boucle_relance_une_fois_puis_expire() {
        let mut t = AskTracker::new("ask_1", AskTrigger::JuryContested); // SLA 24 h
        assert_eq!(t.tick(12), AskLoopAction::Wait); // 12 h : silence
        assert_eq!(t.tick(12), AskLoopAction::Remind); // 24 h : 1ʳᵉ relance
        assert_eq!(t.tick(1), AskLoopAction::Wait); // 25 h : pas de spam
        assert_eq!(t.tick(22), AskLoopAction::Wait); // 47 h : jamais 2 relances/jour
        assert_eq!(t.tick(1), AskLoopAction::Expire); // 48 h (2×SLA) : expiration
        assert_eq!(t.reminders_sent, 1);
    }

    #[test]
    fn incident_relance_plus_tot_que_jury() {
        // SLA incident = 4 h → relance dès 4 h, expiration à 8 h.
        let mut t = AskTracker::new("ask_2", AskTrigger::Incident);
        assert_eq!(t.tick(3), AskLoopAction::Wait); // sous le SLA
        assert_eq!(t.tick(1), AskLoopAction::Remind); // 4 h : relance malgré SLA court
        assert_eq!(t.tick(4), AskLoopAction::Expire); // 8 h (2×SLA) : expiration
    }

    #[test]
    fn digest_quotidien_un_seul_message() {
        assert_eq!(AskTracker::daily_digest(0), AskLoopAction::Wait);
        assert_eq!(AskTracker::daily_digest(3), AskLoopAction::Digest { open_asks: 3 });
    }

    #[test]
    fn vue_decisions_md_generee_depuis_le_journal() {
        let a = ask();
        let entries = vec![
            env("decision.asked", a.asked_payload(), "k1"),
            env(
                "decision.answered",
                a.answer("stop", "erwan", None).unwrap().payload(),
                "k2",
            ),
        ];
        let rows = decisions_view(&entries);
        assert_eq!(rows.len(), 1);
        let md = format!("{DECISIONS_MD_HEADER}{}", rows[0].to_markdown());
        assert!(md.contains("| asked |") || md.contains("answered"));
        assert!(md.contains("budget"));
        assert!(md.contains("erwan"));
    }

    #[test]
    fn cles_d_idempotence_deterministes() {
        let a = ask();
        assert_eq!(a.idempotency_key(), ask().idempotency_key());
        let r1 = a.answer("top-up", "erwan", None).unwrap();
        let r2 = ask().answer("top-up", "erwan", None).unwrap();
        assert_eq!(r1.idempotency_key(), r2.idempotency_key());
        assert_ne!(r1.idempotency_key(), a.default_resolution().idempotency_key());
    }

    #[test]
    fn serde_force_default_stop_et_round_trip() {
        let a = ask();
        let mut value = serde_json::to_value(&a).unwrap();
        // Une valeur entrante « continue » est ignorée au chargement.
        value["default"] = serde_json::json!("continue");
        let back: Ask = serde_json::from_value(value).unwrap();
        assert_eq!(back.default, "stop");
        assert_eq!(back.id, a.id);
        assert_eq!(back.status, a.status);
    }

    #[test]
    fn id_deterministe_par_contenu() {
        let a1 = ask();
        let a2 = ask();
        assert_eq!(a1.id, a2.id);
        assert!(a1.id.starts_with("ask_"));
    }
}

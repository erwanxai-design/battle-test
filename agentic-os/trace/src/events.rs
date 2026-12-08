//! Taxonomie des événements — les 11 préfixes du design `design_trace.md` §4.

use std::fmt;

/// Préfixe d'un type d'événement.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EventPrefix {
    Task,
    Claim,
    Receipt,
    Budget,
    Level,
    Decision,
    Lesson,
    Factory,
    Mailbox,
    Lease,
    Sys,
}

impl EventPrefix {
    /// Préfixe texte (sans point).
    pub fn as_str(&self) -> &'static str {
        match self {
            EventPrefix::Task => "task",
            EventPrefix::Claim => "claim",
            EventPrefix::Receipt => "receipt",
            EventPrefix::Budget => "budget",
            EventPrefix::Level => "level",
            EventPrefix::Decision => "decision",
            EventPrefix::Lesson => "lesson",
            EventPrefix::Factory => "factory",
            EventPrefix::Mailbox => "mailbox",
            EventPrefix::Lease => "lease",
            EventPrefix::Sys => "sys",
        }
    }

    /// Le nom d'événement appartient-il à la taxonomie ?
    ///
    /// C'est **la** question que se pose la relecture tolérante. Elle doit se
    /// répondre par la taxonomie (`EventKind::prefix`), pas par le premier
    /// segment du nom : `radar.swept` et `ticket.filed` sont des événements
    /// `sys` dont le nom ne commence ni par "sys" ni par un préfixe littéral.
    pub fn is_known(prefix: EventPrefix) -> bool {
        EventPrefix::all().iter().any(|p| *p == prefix)
    }

    /// Tous les préfixes (ordre canonique du design).
    pub fn all() -> &'static [EventPrefix; 11] {
        &[
            EventPrefix::Task,
            EventPrefix::Claim,
            EventPrefix::Receipt,
            EventPrefix::Budget,
            EventPrefix::Level,
            EventPrefix::Decision,
            EventPrefix::Lesson,
            EventPrefix::Factory,
            EventPrefix::Mailbox,
            EventPrefix::Lease,
            EventPrefix::Sys,
        ]
    }
}

/// Type d'événement : préfixe + suffixe (ex. `Task::Created` → `task.created`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EventKind {
    TaskCreated,
    TaskClaimed,
    TaskDone,
    TaskFailed,
    ClaimTaken,
    ClaimReleased,
    ReceiptWritten,
    BudgetLine,
    BudgetExhausted,
    LevelChange,
    LevelEscalate,
    DecisionAsked,
    DecisionAnswered,
    LessonWritten,
    FactoryMinted,
    MailboxSent,
    MailboxDelivered,
    LeaseAcquired,
    LeaseReleased,
    SysBoot,
    SysDoctorOk,
    /// RADAR : un sweep du moteur de perception s'est terminé (P2, `radar`).
    RadarSwept,
    /// RADAR : un ticket a été émis vers le kernel (issue typée `/chore`, `/bug`,
    /// `/feature`, `/research` — `spec_meta_systeme_plan.md` §2).
    TicketFiled,
    /// Variante générique (suffixe libre) pour l'extensibilité.
    Other(String),
}

impl EventKind {
    /// Préfixe associé.
    pub fn prefix(&self) -> EventPrefix {
        match self {
            EventKind::TaskCreated
            | EventKind::TaskClaimed
            | EventKind::TaskDone
            | EventKind::TaskFailed => EventPrefix::Task,
            EventKind::ClaimTaken | EventKind::ClaimReleased => EventPrefix::Claim,
            EventKind::ReceiptWritten => EventPrefix::Receipt,
            EventKind::BudgetLine | EventKind::BudgetExhausted => EventPrefix::Budget,
            EventKind::LevelChange | EventKind::LevelEscalate => EventPrefix::Level,
            EventKind::DecisionAsked | EventKind::DecisionAnswered => EventPrefix::Decision,
            EventKind::LessonWritten => EventPrefix::Lesson,
            EventKind::FactoryMinted => EventPrefix::Factory,
            EventKind::MailboxSent | EventKind::MailboxDelivered => EventPrefix::Mailbox,
            EventKind::LeaseAcquired | EventKind::LeaseReleased => EventPrefix::Lease,
            EventKind::SysBoot | EventKind::SysDoctorOk => EventPrefix::Sys,
            EventKind::RadarSwept | EventKind::TicketFiled => EventPrefix::Sys,
            EventKind::Other(p) => match p.split('.').next().unwrap_or("") {
                "task" => EventPrefix::Task,
                "claim" => EventPrefix::Claim,
                "receipt" => EventPrefix::Receipt,
                "budget" => EventPrefix::Budget,
                "level" => EventPrefix::Level,
                "decision" => EventPrefix::Decision,
                "lesson" => EventPrefix::Lesson,
                "factory" => EventPrefix::Factory,
                "mailbox" => EventPrefix::Mailbox,
                "lease" => EventPrefix::Lease,
                "sys" => EventPrefix::Sys,
                _ => EventPrefix::Sys,
            },
        }
    }

    /// Nom texte complet (ex. `task.created`).
    pub fn as_str(&self) -> &str {
        match self {
            EventKind::TaskCreated => "task.created",
            EventKind::TaskClaimed => "task.claimed",
            EventKind::TaskDone => "task.done",
            EventKind::TaskFailed => "task.failed",
            EventKind::ClaimTaken => "claim.taken",
            EventKind::ClaimReleased => "claim.released",
            EventKind::ReceiptWritten => "receipt.written",
            EventKind::BudgetLine => "budget.line",
            EventKind::BudgetExhausted => "budget.exhausted",
            EventKind::LevelChange => "level.change",
            EventKind::LevelEscalate => "level.escalate",
            EventKind::DecisionAsked => "decision.asked",
            EventKind::DecisionAnswered => "decision.answered",
            EventKind::LessonWritten => "lesson.written",
            EventKind::FactoryMinted => "factory.minted",
            EventKind::MailboxSent => "mailbox.sent",
            EventKind::MailboxDelivered => "mailbox.delivered",
            EventKind::LeaseAcquired => "lease.acquired",
            EventKind::LeaseReleased => "lease.released",
            EventKind::SysBoot => "sys.boot",
            EventKind::SysDoctorOk => "sys.doctor.ok",
            EventKind::RadarSwept => "radar.swept",
            EventKind::TicketFiled => "ticket.filed",
            EventKind::Other(s) => s.as_str(),
        }
    }
}

impl fmt::Display for EventKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_str())
    }
}

#[cfg(test)]
mod tests_taxonomie {
    use super::*;

    #[test]
    fn radar_et_ticket_sont_des_evenements_sys_connus() {
        // Régression : la relecture rejetait ces deux noms parce qu'elle lisait
        // le préfixe par `split('.')` au lieu de la taxonomie. La ligne était
        // écartée en silence et la chaîne du journal paraissait rompue.
        for name in ["radar.swept", "ticket.filed"] {
            assert!(is_known_event_name(name), "{name} doit être connu");
            assert_eq!(prefix_of(name), EventPrefix::Sys, "{name} est un événement sys");
        }
        // Tous les kinds typés connus passent.
        for kind in [
            EventKind::TaskCreated,
            EventKind::BudgetLine,
            EventKind::FactoryMinted,
            EventKind::SysBoot,
            EventKind::RadarSwept,
            EventKind::TicketFiled,
        ] {
            assert!(is_known_event_name(kind.as_str()), "{kind:?}");
        }
        // Les namespaces extensibles restent acceptés…
        assert!(is_known_event_name("sys.anything:whatever"));
        assert!(is_known_event_name("factory.specialized"));
        // …mais pas n'importe quoi.
        assert!(!is_known_event_name("radar.swept_x?"));
        assert!(!is_known_event_name("inconnu.chose"));
        assert!(!is_known_event_name("sansepoint"));
        assert!(!is_known_event_name(".debut"));
        assert!(!is_known_event_name("fin."));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tous_les_prefixes_presents() {
        assert_eq!(EventPrefix::all().len(), 11);
    }

    #[test]
    fn taxonomie_coherente() {
        assert_eq!(EventKind::TaskCreated.prefix(), EventPrefix::Task);
        assert_eq!(EventKind::ReceiptWritten.prefix(), EventPrefix::Receipt);
        assert_eq!(EventKind::SysBoot.as_str(), "sys.boot");
        assert_eq!(EventKind::LessonWritten.as_str(), "lesson.written");
    }

    #[test]
    fn kinds_radar() {
        // Les deux kinds du moteur de perception (Phase 4).
        assert_eq!(EventKind::RadarSwept.as_str(), "radar.swept");
        assert_eq!(EventKind::TicketFiled.as_str(), "ticket.filed");
        assert_eq!(EventKind::RadarSwept.prefix(), EventPrefix::Sys);
        assert_eq!(EventKind::TicketFiled.prefix(), EventPrefix::Sys);
        assert_eq!(EventKind::RadarSwept.to_string(), "radar.swept");
    }
}

/// Préfixe d'un nom d'événement, **résolu par la taxonomie**.
pub fn prefix_of(event: &str) -> EventPrefix {
    EventKind::Other(event.to_string()).prefix()
}

/// Le nom d'événement est-il valide (préfixe connu) ?
///
/// `EventKind::Other` retombe sur `Sys` par défaut, donc on teste aussi que le
/// nom ressemble à un événement de la taxonomie : soit il correspond à un
/// `EventKind` connu, soit son premier segment est l'un des 11 préfixes.
pub fn is_known_event_name(event: &str) -> bool {
    if !event.contains('.') || event.starts_with('.') || event.ends_with('.') {
        return false;
    }
    // 1. nom canonique connu (couvre `radar.swept`, `ticket.filed`, `sys.boot`, …)
    if KNOWN_EVENT_NAMES.contains(&event) {
        return true;
    }
    // 2. sinon, préfixe littéral de la taxonomie (namespace extensible)
    let head = event.split('.').next().unwrap_or("");
    EventPrefix::all().iter().any(|p| p.as_str() == head)
}

/// Les noms d'événements canoniques (kinds typés).
pub const KNOWN_EVENT_NAMES: &[&str] = &[
    "task.created",
    "task.claimed",
    "task.done",
    "task.failed",
    "claim.taken",
    "claim.released",
    "receipt.written",
    "budget.line",
    "budget.exhausted",
    "level.change",
    "level.escalate",
    "decision.asked",
    "decision.answered",
    "lesson.written",
    "factory.minted",
    "factory.configured",
    "factory.started",
    "factory.paused",
    "factory.resumed",
    "factory.failed",
    "factory.retired",
    "factory.specialized",
    "mailbox.sent",
    "mailbox.delivered",
    "lease.acquired",
    "lease.released",
    "sys.boot",
    "sys.doctor_ok",
    "radar.swept",
    "ticket.filed",
];

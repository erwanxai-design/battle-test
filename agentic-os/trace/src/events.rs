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

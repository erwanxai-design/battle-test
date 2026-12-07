//! Index dérivé — cache reconstituable à 100% du journal.
//!
//! Conforme au design §1 : *« only the db is read, only the journal is written;
//! the db is only a cache — if it lies, it is regenerated. »*
//!
//! L'index reconstruit les vues utiles (summaries, budget, levels, mailbox dedup)
//! en lisant le journal. **Invariant 5** : drop + rebuild = réponses identiques
//! (testé dans `invariants.rs`).

use std::collections::HashMap;

use crate::envelope::EventEnvelope;
use crate::events::{EventKind, EventPrefix};
use crate::journal::TraceJournal;

/// Vue budget : total dépensé, lignes comptées.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BudgetView {
    pub total_spent_usd: f64,
    pub line_count: usize,
    pub last_remaining_pct: u8,
}

/// Vue levels : niveau courant par session (dernier `level.change`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LevelView {
    pub current: HashMap<String, String>,
}

/// Vue mailbox : événements dédupliqués par idempotencyKey.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct MailboxView {
    pub sent: usize,
    pub delivered: usize,
}

/// Index dérivé — reconstruit du journal.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TraceIndex {
    pub event_count: usize,
    pub by_prefix: HashMap<EventPrefix, usize>,
    pub budget: BudgetView,
    pub levels: LevelView,
    pub mailbox: MailboxView,
    pub idempotency_keys: std::collections::HashSet<String>,
}

impl TraceIndex {
    /// Reconstruit l'index à partir d'une liste d'enveloppes.
    pub fn from_envelopes(entries: &[EventEnvelope]) -> Self {
        let mut index = TraceIndex::default();
        index.event_count = entries.len();

        for env in entries {
            // Préfixes
            let prefix = parse_prefix(&env.event);
            *index.by_prefix.entry(prefix).or_insert(0) += 1;

            // Budget
            if env.event == "budget.line" {
                index.budget.line_count += 1;
                index.budget.total_spent_usd += env.budget.task_spent_usd;
                index.budget.last_remaining_pct = env.budget.remaining_pct;
            }

            // Levels
            if env.event == "level.change" {
                if let Some(lvl) = env.payload.get("level").and_then(|v| v.as_str()) {
                    index.levels.current.insert(env.actor.session.clone(), lvl.to_string());
                }
            }

            // Mailbox
            if env.event == "mailbox.sent" {
                index.mailbox.sent += 1;
            } else if env.event == "mailbox.delivered" {
                index.mailbox.delivered += 1;
            }

            // Idempotency keys
            index.idempotency_keys.insert(env.idempotency_key.clone());
        }

        index
    }

    /// Reconstruit l'index à partir d'un journal (cache dérivé).
    pub fn from_journal(journal: &TraceJournal) -> Self {
        Self::from_envelopes(journal.entries())
    }

    /// **Rebuild D5** : reconstruit l'index en relisant le fichier avec le
    /// lecteur tolérant (lignes tronquées ignorées, doublons dédupliqués).
    ///
    /// C'est le chemin `doctor --rebuild` du design : la vérité est le
    /// journal, l'index n'est qu'un cache — s'il ment, on le régénère.
    pub fn rebuild_from_file(path: impl AsRef<std::path::Path>) -> std::io::Result<(Self, crate::replay::TolerantLoad)> {
        let load = crate::replay::load_tolerant(path, true)?;
        let index = Self::from_envelopes(&load.entries);
        Ok((index, load))
    }

    /// Nombre d'événements d'un préfixe.
    pub fn count_prefix(&self, prefix: EventPrefix) -> usize {
        self.by_prefix.get(&prefix).copied().unwrap_or(0)
    }
}

/// Détermine le préfixe d'un nom d'événement (ex. `task.created` → `Task`).
fn parse_prefix(event: &str) -> EventPrefix {
    match event.split('.').next().unwrap_or("") {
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
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::envelope::{Actor, BudgetSnapshot};

    fn env(event: &str, key: &str, budget: BudgetSnapshot) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() },
            event,
            serde_json::json!({}),
            key,
            budget,
        )
    }

    #[test]
    fn index_reconstruit_budget_levels() {
        let b = BudgetSnapshot { task_spent_usd: 0.1, remaining_pct: 90 };
        let entries = vec![
            env("sys.boot", "k1", b.clone()),
            env("budget.line", "k2", BudgetSnapshot { task_spent_usd: 0.1, remaining_pct: 90 }),
            env("budget.line", "k3", BudgetSnapshot { task_spent_usd: 0.2, remaining_pct: 70 }),
            EventEnvelope::new(
                "tour",
                &Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() },
                "level.change",
                serde_json::json!({"level":"A3"}),
                "k4",
                b,
            ),
        ];
        let idx = TraceIndex::from_envelopes(&entries);
        assert_eq!(idx.event_count, 4);
        assert!((idx.budget.total_spent_usd - 0.3).abs() < 1e-9);
        assert_eq!(idx.budget.line_count, 2);
        assert_eq!(idx.budget.last_remaining_pct, 70);
        assert_eq!(idx.levels.current.get("s_1").unwrap(), "A3");
        assert_eq!(idx.count_prefix(EventPrefix::Task), 0);
        assert_eq!(idx.count_prefix(EventPrefix::Budget), 2);
    }
}

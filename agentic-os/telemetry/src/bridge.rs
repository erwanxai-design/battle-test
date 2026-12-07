//! Pont `trace::EventEnvelope` → events `tracing` structurés.
//!
//! Chaque enveloppe du journal (élément ①) est ré-émise comme un event
//! `tracing` structuré, avec tous ses champs utiles (id, ts, event, acteur,
//! budget, hash). Le journal reste la **source de vérité** ; ce pont ajoute
//! la **visibilité en runtime** : events consultables par `tracing`,
//! exportables vers OpenTelemetry, joignables à des spans.

use tracing::{info, info_span};
use trace::envelope::EventEnvelope;

/// Émet un event `tracing` structuré pour une enveloppe du journal.
///
/// L'event porte tous les champs pertinents de l'enveloppe, ce qui permet
/// un filtrage/agrégation riche dans un backend OTel sans relire le journal.
pub fn emit_envelope(env: &EventEnvelope) {
    info!(
        name: "journal.envelope",
        target: "agentic_os::telemetry::bridge",
        id = %env.id,
        ts = %env.ts,
        event = %env.event,
        machine = %env.machine,
        session = %env.actor.session,
        role = %env.actor.role,
        level = %env.actor.level,
        idempotency_key = %env.idempotency_key,
        cost_usd = env.budget.task_spent_usd,
        remaining_pct = env.budget.remaining_pct,
        prev_hash = %env.prev_hash,
        "journal event",
    );
}

/// Crée un **span** `tracing` nommé d'après l'événement de l'enveloppe.
///
/// À utiliser comme instrument de portée :
///
/// ```ignore
/// let span = journal_span(&env);
/// let _enter = span.enter();
/// // ... opération liée à cette ligne du journal ...
/// ```
///
/// Le span est joignable à des spans parents (contexte distribué) via
/// OpenTelemetry, et ses events seront hérités.
pub fn journal_span(env: &EventEnvelope) -> tracing::Span {
    info_span!(
        "journal.envelope",
        id = %env.id,
        event = %env.event,
        machine = %env.machine,
        prev_hash = %env.prev_hash,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};
    use tracing::field::{Field, Visit};
    use tracing::subscriber::with_default;
    use tracing::Subscriber;
    use tracing_subscriber::layer::Context;
    use tracing_subscriber::prelude::*;
    use tracing_subscriber::registry::LookupSpan;
    use tracing_subscriber::Layer;

    /// Layer test : compte les events et capture les champs « message ».
    ///
    /// `Clone` est requis par `Subscriber::with` (le layer est déplacé dans le
    /// subscriber) ; les compteurs vivent donc derrière des `Arc`, ce qui
    /// laisse le test lire l'état après coup. L'implémentation de `Layer` porte
    /// sur `Counter` (type local) — l'implémenter sur `Arc<Counter>` violerait
    /// la règle d'orphan (`E0210`).
    #[derive(Clone)]
    struct Counter {
        count: Arc<AtomicUsize>,
        messages: Arc<Mutex<Vec<String>>>,
    }

    impl Counter {
        fn new() -> Self {
            Counter {
                count: Arc::new(AtomicUsize::new(0)),
                messages: Arc::new(Mutex::new(Vec::new())),
            }
        }
    }

    /// `Visit` du champ `message` d'un event (`tracing::field::Field` n'expose
    /// pas de getter : c'est le contrat `Visit` qui lit les valeurs).
    struct MessageVisitor<'a>(&'a mut Option<String>);

    impl Visit for MessageVisitor<'_> {
        fn record_str(&mut self, field: &Field, value: &str) {
            if field.name() == "message" {
                *self.0 = Some(value.to_string());
            }
        }

        fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
            if field.name() == "message" {
                *self.0 = Some(format!("{value:?}"));
            }
        }
    }

    impl<S> Layer<S> for Counter
    where
        S: Subscriber + for<'a> LookupSpan<'a>,
    {
        fn on_event(&self, event: &tracing::Event<'_>, _ctx: Context<'_, S>) {
            self.count.fetch_add(1, Ordering::SeqCst);
            let mut message = None;
            event.record(&mut MessageVisitor(&mut message));
            if let Some(m) = message {
                self.messages.lock().unwrap().push(m);
            }
        }
    }

    fn sample_env() -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &trace::envelope::Actor {
                session: "s1".into(),
                role: "worker".into(),
                level: "A2".into(),
            },
            "task.done",
            json!({"task": "t1"}),
            "idem_1",
            trace::envelope::BudgetSnapshot {
                task_spent_usd: 0.1,
                remaining_pct: 90,
            },
        )
    }

    #[test]
    fn emit_envelope_emet_un_event_structuré() {
        let counter = Counter::new();
        let subscriber = tracing_subscriber::registry().with(Counter {
            count: counter.count.clone(),
            messages: counter.messages.clone(),
        });
        with_default(subscriber, || {
            emit_envelope(&sample_env());
        });
        assert_eq!(counter.count.load(Ordering::SeqCst), 1);
        let msgs = counter.messages.lock().unwrap();
        assert_eq!(msgs.len(), 1);
        assert_eq!(msgs[0], "journal event");
    }

    #[test]
    fn journal_span_cree_un_span() {
        let counter = Counter::new();
        let subscriber = tracing_subscriber::registry().with(Counter {
            count: counter.count.clone(),
            messages: counter.messages.clone(),
        });
        with_default(subscriber, || {
            let span = journal_span(&sample_env());
            // Un event émis à l'intérieur du span doit être capturé.
            tracing::info!("inside span");
            let _enter = span.enter();
            tracing::info!("in span body");
        });
        // Au moins 2 events émis (l'un hors span, l'autre dedans).
        assert!(counter.count.load(Ordering::SeqCst) >= 2);
    }

    #[test]
    fn emit_envelope_ne_panique_sur_evenement_vide() {
        let counter = Counter::new();
        let subscriber = tracing_subscriber::registry().with(Counter {
            count: counter.count.clone(),
            messages: counter.messages.clone(),
        });
        with_default(subscriber, || {
            let env = EventEnvelope::new(
                "m",
                &trace::envelope::Actor {
                    session: "".into(),
                    role: "".into(),
                    level: "".into(),
                },
                "sys.boot",
                json!({}),
                "k",
                trace::envelope::BudgetSnapshot {
                    task_spent_usd: 0.0,
                    remaining_pct: 100,
                },
            );
            emit_envelope(&env);
        });
        assert_eq!(counter.count.load(Ordering::SeqCst), 1);
    }
}

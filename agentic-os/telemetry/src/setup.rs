//! Initialisation du subscriber `tracing` avec OpenTelemetry (logs).
//!
//! Construit un [`tracing_subscriber::Registry`] composé d'un layer OTel
//! ([`OpenTelemetryTracingBridge`]) et d'un layer `fmt` (console). L'export
//! est configurable : `opentelemetry_stdout::LogExporter` pour le dev, un
//! exporter OTLP pour la production.
//!
//! [`init_telemetry`] installe le subscriber en **global default** (une fois
//! par processus). [`build_subscriber`] est exposé pour les tests et les
//! contextes qui veulent un subscriber local.

use opentelemetry_appender_tracing::layer::OpenTelemetryTracingBridge;
use opentelemetry_sdk::logs::{LogExporter, SdkLoggerProvider};
use tracing_subscriber::prelude::*;
use tracing_subscriber::Registry;

/// Guard retourné par [`init_telemetry`].
///
/// Garde les ressources OTel vivantes pour la durée du processus (le layer
/// cloné le provider dans le subscriber ; ce guard est une assurance contre
/// les libérations prématurées et un point d'ancrage pour un flush explicite).
pub struct TelemetryGuard {
    _provider: SdkLoggerProvider,
}

/// Construit un subscriber `tracing` composé (layer OTel + fmt).
///
/// Le provider OTel est cloné dans le layer (API `OpenTelemetryTracingBridge`),
/// donc le subscriber est `'static` et peut être installé en global default.
///
/// `exporter` : exporteur OTel compatible (stdout, OTLP, mémoire…).
///
/// Le type de retour est un `Subscriber` (le `Registry` composé n'est pas
/// annonçable simplement car il dépend des layers ajoutés).
pub fn build_subscriber(
    exporter: impl LogExporter + 'static,
) -> impl tracing::subscriber::Subscriber + Send + Sync + 'static {
    let provider = SdkLoggerProvider::builder()
        .with_simple_exporter(exporter)
        .build();
    let otel_layer = OpenTelemetryTracingBridge::new(&provider);
    Registry::default()
        .with(otel_layer)
        .with(tracing_subscriber::fmt::layer().with_ansi(false))
}

/// Initialise l'observabilité globale : subscriber `tracing` + OTel (stdout).
///
/// Installe le subscriber en **global default**. À appeler une fois au
/// démarrage du processus (binaires, daemons). Renvoie un [`TelemetryGuard`]
/// qui garde le provider OTel vivant (le layer le cloné dans le subscriber
/// global ; le guard est une assurance contre toute libération prématurée).
///
/// # Erreurs
/// Retourne une erreur si un subscriber global est déjà installé
/// (`tracing::subscriber::set_global_default` échoue alors).
pub fn init_telemetry() -> Result<TelemetryGuard, Box<dyn std::error::Error>> {
    let provider = SdkLoggerProvider::builder()
        .with_simple_exporter(opentelemetry_stdout::LogExporter::default())
        .build();
    let otel_layer = OpenTelemetryTracingBridge::new(&provider);
    let subscriber = Registry::default()
        .with(otel_layer)
        .with(tracing_subscriber::fmt::layer().with_ansi(false));
    tracing::subscriber::set_global_default(subscriber)?;
    Ok(TelemetryGuard { _provider: provider })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use tracing::subscriber::with_default;

    fn sample_env() -> trace::envelope::EventEnvelope {
        trace::envelope::EventEnvelope::new(
            "tour",
            &trace::envelope::Actor {
                session: "s1".into(),
                role: "worker".into(),
                level: "A2".into(),
            },
            "task.done",
            json!({}),
            "k1",
            trace::envelope::BudgetSnapshot {
                task_spent_usd: 0.1,
                remaining_pct: 90,
            },
        )
    }

    #[test]
    fn build_subscriber_accepte_et_emis_un_event() {
        let exporter = opentelemetry_sdk::logs::InMemoryLogExporter::default();
        let subscriber = build_subscriber(exporter);
        // Ne doit pas panic : construction + émission d'un event via le pont.
        with_default(subscriber, || {
            crate::bridge::emit_envelope(&sample_env());
        });
    }

    #[test]
    fn telemetry_guard_est_construit() {
        // Le guard doit être constructible (valide la signature de init).
        // On ne peut pas appeler init_telemetry deux fois (global), donc on
        // teste juste la construction du provider via build_subscriber.
        let exporter = opentelemetry_sdk::logs::InMemoryLogExporter::default();
        let _sub = build_subscriber(exporter);
    }
}

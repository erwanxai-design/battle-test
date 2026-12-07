//! # `telemetry` — Observabilité structurée (élément transverse du core)
//!
//! Crate d'**observabilité** reposant sur la pile [`tracing`] +
//! **OpenTelemetry**. Elle comble la lacune identifiée dans l'analyse
//! open-source : le journal `trace/` (élément ①) est une source de vérité
//! tamper-evidente, mais il n'y avait **aucune instrumentation de runtime**
//! (pas de spans, pas de traces distribuées, pas de metrics exportables).
//!
//! **Choix de pile** : on utilise le pipeline **logs** d'OpenTelemetry
//! (API/SDK/exporters **stables**), via [`opentelemetry-appender-tracing`],
//! qui bridge les events `tracing` vers des `LogRecord` OTel. Les traces
//! (`tracing-opentelemetry`) restent en **bêta** et sont réservées à une
//! extension future.
//!
//! Modules :
//! - [`bridge`] : pont `trace::EventEnvelope` → events `tracing` structurés
//!   (le journal devient observables en runtime, sans perte de vérité).
//! - [`setup`] : initialisation du subscriber global `tracing` avec un
//!   appender OTel (stdout en dev, OTLP en prod).
//!
//! Le crate est **pur** au sens où il n'altère pas le journal : il *observe*.

pub mod bridge;
pub mod setup;

pub use bridge::{emit_envelope, journal_span};
pub use setup::{build_subscriber, init_telemetry, TelemetryGuard};

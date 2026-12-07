//! # `radar` — Phase 4 : le moteur de perception proactif
//!
//! Issu de `specs/rsi-5-elements/spec_meta_systeme_plan.md` §2 (« Moteur 1 — LE
//! RADAR PROACTIF ») et de `specs/metafactory-design/ROADMAP.md` (Phase 4).
//!
//! > *Sweep proactif du monde → tickets typés vers le Kernel.*
//!
//! ## Les 5 modules du corpus
//!
//! | Module du corpus | Ici | Preuve d'origine |
//! |---|---|---|
//! | `dispatcher` (poll 20 s) | [`dispatcher`] | tac-master `orchestrator/dispatcher.py` |
//! | `cron-sweeper` (news, drop-zones) | [`cron`] | `disler/pi-durable-news-agent` |
//! | `router` (Jira → projet) | [`router`] | `alexlayton/tinyfactory` |
//! | `intake` (issue → spec) | [`intake`] | `utpalsinghdev/tiny-software-factory` |
//! | `loop-watcher` (radar → auto-run) | [`loop_watcher`] | tac-master (« issues filed on **this** repo ») |
//!
//! ## Le flux
//!
//! ```text
//!  capteurs (Sensor) ─┐
//!  inbox.jsonl        ├─► Signal ─► clé canonique ─► Candidat ─► priorité
//!  issues             │                                  │
//!  cron / dispatcher ─┘                                  ▼
//!                                              Ticket typé (/bug, /chore…)
//!                                                        │
//!                                          ┌─────────────┴──────────────┐
//!                                          ▼                            ▼
//!                                  router → projet          emit → trace (ticket.filed,
//!                                                                     radar.swept)
//! ```
//!
//! ## Ce qui est **décidé** ici, et ce qui ne l'est pas
//!
//! **Décidé** : la déduplication par URL canonique, le tri déterministe, le
//! typage `/bug`/`/chore`/`/feature`, le refus explicite quand un projet ne peut
//! pas prendre un ticket, le garde de l'auto-run, la non-tempête de rattrapage
//! du cron, l'idempotence de l'émission (une clé par ticket).
//!
//! **Pas décidé** : quel capteur existe réellement. Le trait [`source::Sensor`]
//! est le point d'injection — le RADAR ne sait pas si un signal vient d'une API
//! GitHub, d'un fichier ou d'un test. C'est ce qui rend le moteur vérifiable
//! hors-ligne et l'implémentation réseau remplaçable (Phase 4 du ROADMAP).
//!
//! ## DoD couverts (tests)
//!
//! - `sweep` : signal → candidat → ticket typé, trié par priorité ;
//! - `pipeline` : boucle complète, rejeu idempotent, cron sans tempête ;
//! - `router` : toute impossibilité de routage a un motif lisible ;
//! - `intake` : une issue sans commande ou sans critère est refusée ;
//! - `loop_watcher` : plafond de runs, préséance humaine, pas de double run ;
//! - `emit` : `ticket.filed` une fois, `radar.swept` une fois, chaîne intacte.

pub mod candidate;
pub mod cron;
pub mod dispatcher;
pub mod emit;
pub mod intake;
pub mod loop_watcher;
pub mod pipeline;
pub mod rank;
pub mod router;
pub mod source;
pub mod sweep;

pub use candidate::{canonical_key, Candidate, CandidateStatus, IngestReport, Watchlist};
pub use cron::{CronEvent, CronJob, CronSweeper, Schedule};
pub use dispatcher::{Dispatcher, Tick, NOMINAL_INTERVAL_SECS};
pub use emit::{EmitOutcome, RadarEmitter};
pub use intake::{Intake, IntakeError, Issue, Spec};
pub use loop_watcher::{Decision, LoopGuard, LoopWatcher};
pub use pipeline::{HmiView, LoopReport, RadarPipeline};
pub use rank::{classify, to_ticket, RankWeights, Ticket, TicketKind};
pub use router::{Project, ProjectState, Refusal, Route, RouteReport, Router};
pub use source::{Sensor, SensorError, SensorKind, Signal, StaticSensor};
pub use sweep::{Radar, RadarConfig, RadarEvent, SweepReport};

/// Version du contrat RADAR (payloads `ticket.filed` / `radar.swept`).
///
/// Sert de garde : le kernel refuse un ticket dont `schema_version` est
/// supérieur à ce qu'il connaît. Incrémenter = changement de schéma.
pub const CONTRACT_VERSION: u32 = 1;

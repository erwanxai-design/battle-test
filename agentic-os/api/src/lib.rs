//! # `api` — la dorsale HTTP de l'Agentic OS (Phase 4)
//!
//! Rend **exécutables** les 15 routes de `specs/metafactory-design/spec_api_systeme.md`
//! (14 en HTTP v1 ; la 15e, `WS /ws`, est hors périmètre — voir plus bas).
//!
//! ## Ce que ce crate assemble
//!
//! Avant lui, les quatre moteurs existaient en pièces détachées : `trace`
//! écrivait un journal que personne ne lisait, `control` savait compter un
//! budget qu'aucune route n'exposait, `radar` déposait des tickets sans
//! consommateur. L'API est la **couture** :
//!
//! ```text
//!   trace (journal) ─┐
//!   control (C1/C3/C4/B1) ─┼─► AppState ─► Routes::dispatch ─► Envelope JSON
//!   radar (tickets) ─┤                            ▲
//!   rsi (jury) ──────┘                            │
//!                                          Server (TcpListener)
//! ```
//!
//! Règle du corpus respectée : **la vérité est dans le journal**. `/v1/status`,
//! `/v1/factories`, `/v1/jury/run` recalculent leurs vues depuis les enveloppes ;
//! rien n'est stocké à côté. Seuls `ports`, `mailboxes` et `receipts` sont des
//! registres d'instance (ce ne sont pas des événements du journal).
//!
//! ## Ce que ce crate **ne** fait pas
//!
//! - **Pas de TLS, pas de HTTP/2, pas de WebSocket** : serveur privé sur
//!   `127.0.0.1`, un thread par connexion, `Connection: close`.
//! - **Pas de MCP** : les 4 serveurs / 14 tools du ROADMAP sont une autre
//!   surface (Phase 4 « reste »), pas cette PR.
//! - **Pas de persistance des registres** : `mailboxes` et `receipts` vivent en
//!   mémoire. Une mailbox durable est la Phase 5 (transport).
//!
//! ## Démarrage
//!
//! ```bash
//! cargo run -p api --bin meta-api -- --addr 127.0.0.1:7700 --journal /tmp/os.jsonl
//! curl -s http://127.0.0.1:7700/v1/status | jq .value.journal
//! ```
//!
//! Sans `--journal`, l'API démarre sur un journal vide : `/v1/status` répond
//! `contested` au jury et `doctor` signale `journal.configured = false`. C'est
//! volontaire : une API qui refuse de démarrer sans données est une API qu'on
//! n'arrive pas à sonder quand elle est en panne.

pub mod envelope;
pub mod routes;
pub mod server;

pub use envelope::{Envelope, ErrorCode, Meta, Response, Warning, RNG};
pub use routes::{AppState, Request, Routes};
pub use server::{parse_http, parse_query, serve_once, ParseError, Server, MAX_REQUEST_BYTES};

/// Version de l'API (miroir de `Cargo.toml`, exposé dans `/v1/openapi.json`).
pub const API_VERSION: &str = env!("CARGO_PKG_VERSION");

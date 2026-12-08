//! # `trace` — Élément ① RSI : Télémétrie & Tracing
//!
//! Module issu du design `design_trace.md` (pack métafactory, mission RSI 5 éléments).
//!
//! **Tripode** :
//! - **Journal append-only JSONL** = *source de vérité* (écriture uniquement).
//! - **Enveloppe d'événement** = chaque ligne = un événement signé par chaîne
//!   de hash (`prev_hash`) → journal *tamper-evident*.
//! - **Index dérivé** = cache reconstituable à 100% du journal (test :
//!   drop + rebuild = réponses identiques).
//!
//! **Invariants** (testés dans `invariants.rs`) :
//! 1. append-only — jamais de UPDATE/DELETE sur le journal ;
//! 2. un seul writer par machine (module `TraceJournal`) ;
//! 3. chaque entrée porte un `idempotencyKey` (retry = une ligne) ;
//! 4. pas d'état « vivant » en git (le journal est exporté, non committé) ;
//! 5. l'index est 100% reconstruisible du journal.
//!
//! **Preuve d'intégrité** (`merkle.rs`, RFC 9162 §2.1) : au-dessus de la
//! chaîne `prev_hash`, un arbre de Merkle append-only fournit deux preuves
//! logarithmiques — *inclusion* (« cette ligne est dans ce journal ») et
//! *cohérence* (« ce journal est une extension du précédent, donc aucune ligne
//! n'a été réécrite »). La chaîne seule ne répond ni à l'une ni à l'autre.

pub mod envelope;
pub mod events;
pub mod index;
pub mod invariants;
pub mod journal;
pub mod merkle;
pub mod replay;
pub mod scorer;

pub use envelope::{days_from_civil, Actor, BudgetSnapshot, EventEnvelope};
pub use events::{EventKind, EventPrefix};
pub use index::TraceIndex;
pub use journal::TraceJournal;
pub use merkle::{
    consistency_proof, inclusion_proof, leaf_hash, merkle_root, root_of_lines, verify_consistency,
    verify_inclusion, ConsistencyProof, InclusionProof, TreeHead,
};
pub use replay::{load_str, load_tolerant, verify_chain_report, ChainReport, LoadIssue, LoadReport, TolerantLoad};
pub use scorer::{Scorer, TraceScore, TraceScorer};

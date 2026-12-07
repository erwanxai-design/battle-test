//! # `rsi` — La boucle récursive d'auto-amélioration (Data Flywheel)
//!
//! Crate d'orchestration de la mission *5 éléments RSI* (`mission_rsi_5_elements.md`).
//! La **Phase 1** (`trace/`) a fourni l'élément **①** — la mémoire : un journal
//! append-only, tamper-evident, scoring chaque trace.
//!
//! Ce crate assemble les **4 autres éléments** du flywheel, tournés autour de
//! ce journal (règle de fer §3 : *aucun ajustement en dehors du sandbox sans
//! preuve dans `trace/` validée par un évaluateur contre une fonction de
//! récompense*).
//!
//! ```text
//!   ① trace/ ──────▶ mémoire (journal)
//!        ▲
//!        │ lit les traces
//!   ④ evaluator ─────▶ assigne un score de qualité + receipts
//!        │
//!        ▼
//!   ② reward ─────────▶ score composite (succès / coût / leçon)
//!        │
//!        ▼
//!   ③ feedback ───────▶ écrit le signal (leçon/approbation/échec) dans ①
//!        │
//!        ▼
//!   ⑤ sandbox ─────────▶ intercepte tout ajustement avant exécution
//! ```
//!
//! - [`reward`] (②) : registre de fonctions de récompense (succès déterministe,
//!   coût, taux de leçon) — le *différentiel* entre résultat et objectif.
//! - [`feedback`] (③) : **writer du signal** — produit `lesson.written`,
//!   `approval.asked`, `gate.failed` dans le journal (comble le trou §4).
//! - [`evaluator`] (④) : **évaluateurs continus** — classe les traces,
//!   assigne un score de qualité et des receipts (le regard sur les agents).
//! - [`sandbox`] (⑤) : **damage control** — pré-vérification des outils
//!   (`pre_tool_use_guard`) + anti-loop (drift = boucle infinie).
//!
//! Tous les modules sont **purs et déterministes** (pas d'accès réseau, pas
//! d'exécution de code) : ils sont testables hors-boucle (out-the-loop).

pub mod evaluator;
pub mod feedback;
pub mod reward;
pub mod sandbox;

pub use evaluator::{Evaluator, EvalReport, QualityGrade};
pub use feedback::{FeedbackSignal, FeedbackWriter, SignalKind};
pub use reward::{RewardFunction, RewardRegistry, RewardScope, RewardWeights};
pub use sandbox::{AntiLoop, SandboxGuard, SandboxVerdict};

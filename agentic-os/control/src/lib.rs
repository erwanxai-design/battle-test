//! # `control` — Politiques de contrôle META
//!
//! Implémentation des contrats du corpus `specs/metafactory-design/` qui
//! manquaient au noyau : `agentic-os` savait **mesurer** (trace/, rsi/) mais
//! pas encore **borner ni gouverner**.
//!
//! ```text
//! C4 budget      : 5 comptes, ledger dans la trace, fail-closed 80/100 %
//! C1 autonomie   : matrice 9 classes × 5 niveaux, promotions calculables,
//!                  dégradations immédiates, pin humain
//! C3 team ask    : 10 déclencheurs fermés, default = stop, decision ledger
//! B1 usines      : 5 états, 3 interdits, registre = projection du journal
//! D5 fenêtre     : dates ISO sans dépendance, promotions sur 14 jours
//! ```
//!
//! ## Règles de conception
//!
//! - **Aucun I/O dans les modules** : les écritures passent par les traits
//!   ([`budget::BudgetSink`]) ; les tests les remplacent par de la mémoire.
//! - **La vérité est dans le journal** : toutes les vues ([`budget::BudgetLedger`],
//!   [`factory::FactoryRegistry`], [`ask::decisions_view`]) sont reconstruites
//!   depuis les enveloppes `trace/`.
//! - **Fail-closed** : budget épuisé ⇒ pas d'appel ; Ask sans réponse ⇒
//!   `blocked` ; plafond nul ⇒ refus.
//!
//! ## Démonstration
//!
//! ```bash
//! cargo run -p control --bin meta-control
//! ```

pub mod ask;
pub mod autonomy;
pub mod budget;
pub mod factory;
pub mod ids;
pub mod window;

pub use ask::{
    decisions_view, Ask, AskError, AskLoopAction, AskOption, AskStatus, AskTracker, AskTrigger,
    DecisionRow, Resolution, TaskState,
};
pub use autonomy::{
    authorize, current_level, demote, effective_level, evaluate_promotion, ActionClass, AutonomyPolicy,
    Decision, Demotion, DemotionTrigger, Level, LevelPin, Promotion, PromotionCriteria, TraceStats,
};
pub use budget::{
    Account, BudgetCheck, BudgetError, BudgetGuard, BudgetLedger, BudgetLimits, BudgetSink, ConfigLayer,
    JournalBudgetSink, LedgerLine, MemorySink, Setting, Spend,
};
pub use factory::{Factory, FactoryConfig, FactoryRegistry, FactoryState, Template, Transition, TransitionError};
pub use window::{day_of_ts, filter_window, parse_date, promotion_in_window, WindowPromotion};

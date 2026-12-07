//! ============================================================================
//! ARÈNES ÉVOLUTIVES (Niveau 2) — Logique pure testée, fusionnée des 3 builds
//! ============================================================================
//! Crate unifié réunissant la logique dense et testée (49 tests) des 3 arènes
//! du build 1. Aucune dépendance sur l'Axiome ou le Kernel : ces arènes sont
//! des **modèles purs** utilisables pour la simulation, la sélection
//! évolutionniste et l'analyse déterministe hors-boucle (out-the-loop).
//!
//!   - **2A Tournoi** : fitness Pareto (qualité/coût), époque élitisme,
//!     cross-pollination entre espèces.
//!   - **2B Spéciation** : graphe cognitif DAG (`topology.json`), mutations
//!     guidées par hypothèses, règles PROMOTE/NICHE/EXTINCT + pénalité
//!     anti-bloat.
//!   - **2C Red/Blue** : classement Elo, Proxy de Chaos MitM (7 fautes),
//!     archive de régression des exploits + condition anti-paranoïa.
//! ============================================================================

pub mod chaos;
pub mod elo;
pub mod exploit;
pub mod fitness;
pub mod genome;
pub mod hypothesis;
pub mod red_blue;
pub mod speciation;
pub mod species;
pub mod tournament;

// Ré-exports raccourcis.
pub use chaos::{ChaosInjector, ChaosKind, ChaosReport};
pub use elo::EloRating;
pub use exploit::{Exploit, ExploitArchive, Severity};
pub use fitness::{compute_fitness, FitnessInputs};
pub use genome::CognitiveGraph;
pub use hypothesis::Hypothesis;
pub use red_blue::{RedBlueEngine, RoundResult, Side};
pub use speciation::{SpeciationDecision, SpeciationEngine, SpeciationOutcome};
pub use species::{SpeciesCandidate, TopologyKind};
pub use tournament::{cross_pollinate, evaluate_epoch, TournamentResult};

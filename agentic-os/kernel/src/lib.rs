//! Kernel mutable, non autorité cryptographique. L'Axiome reste le juge.
pub mod evaluator;
pub mod router;
pub mod scheduler;
pub mod runtime;
pub mod speciation;
pub mod arena_scheduler;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Strategy { Direct, Verify, Topology }
impl Strategy {
    pub fn as_str(self) -> &'static str {
        match self { Self::Direct => "direct", Self::Verify => "verify", Self::Topology => "topology" }
    }
}

pub mod crystallizer;
pub mod red_blue;
pub mod meta;

//! Modèle déterministe de démonstration. Les résultats ne sont pas des verdicts Axiome.
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Profile {
    pub success_cap: f64,
    pub token_per_diff: f64,
    pub latency_base: f64,
    pub latency_per_diff: f64,
}
#[derive(Debug, Clone, Deserialize)]
pub struct SpeciesDef {
    pub id: String,
    pub harness_type: String,
    pub profile: Profile,
}
#[derive(Debug, Clone)]
pub struct Task { pub id: usize, pub difficulty: f64 }
#[derive(Debug, Clone)]
pub struct RunResult { pub success: bool, pub tokens: u64, pub latency_ms: f64, pub crashed: bool }
impl RunResult {
    /// Le crash est pénalisé même en l'absence de succès. W_qualité = 1 ici.
    pub fn fitness(&self) -> f64 {
        let reward = if self.success && !self.crashed {
            1.0 / (self.tokens.max(1) as f64).ln_1p() / self.latency_ms.max(1.0).sqrt()
        } else { 0.0 };
        reward - if self.crashed { 2.0 } else { 0.0 }
    }
}
pub fn simulate(p: &Profile, d: f64) -> RunResult {
    let crashed = d > p.success_cap - 0.02 && d < p.success_cap;
    RunResult { success: d < p.success_cap && !crashed,
        tokens: (p.token_per_diff * d).round() as u64 + 500,
        latency_ms: p.latency_base + p.latency_per_diff * d, crashed }
}
pub fn gen_tasks(n: usize) -> Vec<Task> {
    (0..n).map(|i| Task { id: i, difficulty: 0.08 + 0.87 * (i as f64) / n as f64 }).collect()
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn crash_is_penalized_even_without_success() {
        let r = RunResult { success: false, tokens: 10, latency_ms: 1.0, crashed: true };
        assert_eq!(r.fitness(), -2.0);
    }
    #[test] fn failed_non_crash_is_zero() {
        let r = RunResult { success: false, tokens: 10, latency_ms: 1.0, crashed: false };
        assert_eq!(r.fitness(), 0.0);
    }
}

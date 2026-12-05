//! Décision simulée; aucune branche Git ni promotion réelle ne sont effectuées.
use crate::common::*;
use crate::tournament::Candidate;
use serde::Deserialize;
use anyhow::{bail, Result};
#[derive(Debug, Deserialize, Clone)]
pub struct MutationDef { pub id: String, pub name: String, pub delta_latency: f64, pub delta_success: f64, pub niche: Option<String> }
#[derive(Debug, PartialEq, Eq)]
pub enum Decision { Promote, Niche, Extinct }
pub struct Assessment { pub child_fitness: f64, pub mother_fitness: f64, pub success_rate: f64, pub decision: Decision }
pub fn load_mutations(path: &str) -> Result<Vec<MutationDef>> {
    let v: Vec<MutationDef> = serde_json::from_str(&std::fs::read_to_string(path)?)?;
    for m in &v { if !m.delta_latency.is_finite() || m.delta_latency <= -1.0 || !m.delta_success.is_finite() { bail!("mutation invalide: {}", m.id); } }
    Ok(v)
}
pub fn trigger_speciation(mother: &Candidate, m: &MutationDef, tasks: &[Task]) -> Result<Assessment> {
    if tasks.is_empty() { bail!("benchmark de simulation vide"); }
    let mut child = mother.profile.clone();
    child.latency_base *= 1.0 + m.delta_latency; child.latency_per_diff *= 1.0 + m.delta_latency;
    child.success_cap = (child.success_cap + m.delta_success).clamp(0.0,1.0);
    let avg = |p: &Profile| tasks.iter().map(|t| simulate(p,t.difficulty).fitness()).sum::<f64>() / tasks.len() as f64;
    let mother_fitness = avg(&mother.profile); let child_fitness = avg(&child);
    let success_rate = tasks.iter().filter(|t| simulate(&child,t.difficulty).success).count() as f64 / tasks.len() as f64;
    // Un delta relatif n'est interprétable que si le score de référence est positif.
    let decision = if mother_fitness > 0.0 && child_fitness > mother_fitness * 1.10 { Decision::Promote }
        else if m.niche.is_some() && success_rate > 0.90 { Decision::Niche } else { Decision::Extinct };
    Ok(Assessment { child_fitness, mother_fitness, success_rate, decision })
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn niche_uses_success_rate_not_small_fitness() {
        let c = Candidate { id:"x".into(),harness_type:"x".into(),generation:0,score:0.0,tokens:0,successes:0,tasks:0,crashes:0,profile:Profile { success_cap:1.0,token_per_diff:100.0,latency_base:10.0,latency_per_diff:0.0 } };
        let m = MutationDef { id:"x".into(),name:"x".into(),delta_latency:0.0,delta_success:0.0,niche:Some("test".into()) };
        assert_eq!(trigger_speciation(&c,&m,&gen_tasks(5)).unwrap().decision, Decision::Niche);
        assert!(trigger_speciation(&c,&m,&[]).is_err());
    }
}

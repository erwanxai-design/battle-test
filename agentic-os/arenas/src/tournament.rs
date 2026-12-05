//! Sélection simulée sur le même ensemble de tâches, scores remis à zéro par époque.
use crate::common::*;
use anyhow::{bail, Context, Result};

#[derive(Debug, Clone)]
pub struct Candidate {
    pub id: String, pub harness_type: String, pub generation: u32,
    pub score: f64, pub tokens: u64, pub successes: u32, pub tasks: u32,
    pub crashes: u32, pub profile: Profile,
}
pub fn load_candidates(path: &str) -> Result<Vec<Candidate>> {
    let defs: Vec<SpeciesDef> = serde_json::from_str(&std::fs::read_to_string(path).context("lecture espèces")?)?;
    if defs.is_empty() { bail!("cohorte vide"); }
    let mut ids = std::collections::HashSet::new();
    for d in &defs {
        let p = &d.profile;
        if d.id.is_empty() || !ids.insert(&d.id) || !(0.0..=1.0).contains(&p.success_cap)
            || !p.token_per_diff.is_finite() || p.token_per_diff < 0.0
            || !p.latency_base.is_finite() || p.latency_base < 1.0
            || !p.latency_per_diff.is_finite() || p.latency_per_diff < 0.0 { bail!("profil invalide ou id dupliqué: {}", d.id); }
    }
    Ok(defs.into_iter().map(|d| Candidate { id: d.id, harness_type: d.harness_type,
        generation: 0, score: 0.0, tokens: 0, successes: 0, tasks: 0, crashes: 0, profile: d.profile }).collect())
}
pub fn run_epoch(cands: &mut [Candidate], tasks: &[Task]) {
    for c in cands {
        c.score = 0.0; c.tokens = 0; c.successes = 0; c.tasks = 0; c.crashes = 0;
        for t in tasks {
            let r = simulate(&c.profile, t.difficulty);
            c.tasks += 1; c.successes += u32::from(r.success); c.crashes += u32::from(r.crashed);
            c.tokens += r.tokens; c.score += r.fitness();
        }
    }
}
/// Garde ceil(N/2) élites et complète à N par mutation déterministe.
pub fn evaluate_epoch(mut cohort: Vec<Candidate>) -> Vec<Candidate> {
    let n = cohort.len();
    if n == 0 { return cohort; }
    cohort.sort_by(|a, b| b.score.total_cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
    let survivors = (n + 1) / 2;
    cohort.truncate(survivors);
    for i in 0..(n-survivors) {
        let mut child = cohort[i % survivors].clone();
        child.generation += 1;
        child.id = format!("{}-g{}-m{}", child.id, child.generation, i);
        child.profile.latency_base *= 0.85; child.profile.latency_per_diff *= 0.85;
        child.score = 0.0; child.tasks = 0; child.tokens = 0; child.successes = 0; child.crashes = 0;
        cohort.push(child);
    }
    cohort
}
#[cfg(test)] mod tests {
    use super::*;
    fn candidate(id: &str) -> Candidate { Candidate { id: id.into(), harness_type: "test".into(), generation:0, score:0.0, tokens:0, successes:0,tasks:0,crashes:0,profile: Profile { success_cap:1.0,token_per_diff:100.0,latency_base:10.0,latency_per_diff:1.0 } } }
    #[test] fn stable_population_and_fair_epochs() {
        let mut c = vec![candidate("a"),candidate("b"),candidate("c")];
        let t = gen_tasks(5); run_epoch(&mut c,&t); c = evaluate_epoch(c);
        assert_eq!(c.len(),3); run_epoch(&mut c,&t);
        assert!(c.iter().all(|x| x.tasks == 5));
        assert!(evaluate_epoch(vec![]).is_empty());
    }
}

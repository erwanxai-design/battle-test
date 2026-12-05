//! Intégration séquentielle Axiome + scheduler : scripts de confiance seulement.
use anyhow::{bail, Context, Result};
use axiom::arena_judge::{load_benchmarks, Judge, SignedVerdict};
use kernel::arena_scheduler::Scheduler;
use serde::Serialize;
use std::path::Path;
use std::time::Duration;

#[derive(Serialize)]
struct CandidateReport { id: String, passed: usize, verdicts: Vec<SignedVerdict> }
#[derive(Serialize)]
struct Report { mode: String, public_key: Vec<u8>, suite: String, scheduler_initial_budget: u64,
    scheduler_remaining: u64, results: Vec<CandidateReport> }
pub fn demo(root: &Path, confined: bool) -> Result<()> {
    let project = root.parent().context("racine projet absente")?;
    let suite = load_benchmarks(&project.join("golden_benchmarks/suite.json"),
        &root.join("2a_tournament/benchmarks/local_suite.json"))?;
    let judge = Judge::new(suite);
    let expected_key = judge.public_key();
    let mut scheduler = Scheduler::new(1000);
    let arena_name = "2A_Tournament";
    let initial = scheduler.remaining(arena_name).context("arène absente du scheduler")?;
    let per_task = 10u64;
    let candidates = [("reference", "reference.py"), ("incomplete", "incomplete.py")];
    let mut results = Vec::new();
    println!("=== Tournoi intégré local — processus de confiance uniquement ===");
    println!("Confinement expérimental : {}", if confined { "Landlock + seccomp" } else { "désactivé" });
    println!("Intégrité des deux fichiers de benchmark vérifiée; seule la suite locale est exécutée.");
    for (id, script) in candidates {
        let mut verdicts = Vec::new();
        for (index, task) in judge.suite().tasks().iter().enumerate() {
            // Exécution séquentielle : budget restant transmis au juge AVANT l'appel.
            // Chaque candidat reçoit le même quota fixe; faute de budget on s'arrête.
            // Réserver avant exécution; sur erreur ou signature invalide la réservation
            // entière reste débitée. Pas de dépassement en usage séquentiel.
            if !scheduler.charge(arena_name, per_task) { bail!("budget insuffisant : tournoi arrêté sans classement"); }
            let script_path = root.join("2a_tournament/agents_integrated").join(script);
            let verdict = if confined { judge.evaluate_confined(index, &script_path, per_task, Duration::from_secs(2)) }
                else { judge.evaluate(index, &script_path, per_task, Duration::from_secs(2)) }?;
            verdict.verify(&expected_key).context("signature de verdict invalide")?;
            let unused = per_task.checked_sub(verdict.verdict.tokens).context("quota dépassé")?;
            if !scheduler.refund(arena_name, unused) { bail!("comptabilité incohérente"); }
            println!("  {} / {} : {} — {} unités, {} ms, signature vérifiée", id, task.id(), verdict.verdict.status, verdict.verdict.tokens, verdict.verdict.latency_ms);
            verdicts.push(verdict);
        }
        let passed = verdicts.iter().filter(|v| v.verdict.passed).count();
        println!("  => {} : {}/{}", id, passed, judge.suite().tasks().len());
        results.push(CandidateReport { id: id.into(), passed, verdicts });
    }
    results.sort_by(|a,b| b.passed.cmp(&a.passed).then_with(|| a.id.cmp(&b.id)));
    let report = Report { mode: if confined { "local, confinement expérimental, tokens simulés, clé éphémère" } else { "local, non isolé, tokens simulés, clé éphémère" }.into(), public_key: expected_key.to_bytes().to_vec(),
        suite: judge.suite().name().into(), scheduler_initial_budget: initial,
        scheduler_remaining: scheduler.remaining(arena_name).context("arène absente")?, results };
    let path = root.join(if confined { "2a_tournament/confined_report.json" } else { "2a_tournament/integrated_report.json" });
    let tmp = path.with_extension("tmp"); std::fs::write(&tmp, serde_json::to_vec_pretty(&report)?)?; std::fs::rename(tmp,&path)?;
    scheduler.report();
    println!("Rapport : {}",path.display());
    println!("Clé éphémère : vérification d'intégrité, pas d'identité durable. Aucune promotion.");
    Ok(())
}

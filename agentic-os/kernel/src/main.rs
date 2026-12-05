//! One bounded tournament, atomic in-memory champion route, one routed epoch.
use kernel::{evaluator::{self, CandidateResult}, router::Router, scheduler::{Budget, Scheduler}, runtime::{Context, hash, atomic_write}, Strategy};
use serde::Deserialize;
use serde_json::json;
use std::{fs, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config { schema: String, budget: Budget, candidates: Vec<Strategy> }
fn run() -> Result<bool> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize()?;
    let config_path = match args.as_slice() {
        [] => root.join("arenas/2a_tournament/config.json"),
        [flag, path] if flag == "--config" => PathBuf::from(path),
        _ => return Err("Usage: agentic-kernel [--config fichier.json]".into()),
    };
    let config_bytes = fs::read(config_path)?;
    if config_bytes.len() > 16_384 { return Err("CONFIG_TOO_LARGE".into()); }
    let config: Config = serde_json::from_slice(&config_bytes)?;
    if config.schema != "kernel.tournament.v1" || config.candidates.len() != 2 || config.candidates[0] == config.candidates[1]
        || config.candidates.contains(&Strategy::Topology) {
        return Err("INVALID_TOURNAMENT: deux stratégies distinctes requises".into());
    }
    // Two evaluation slots plus a third, equally capped, routed champion epoch.
    let slice = config.budget.fair_slice(config.candidates.len() + 1)?;
    let context = Context::new(root, "tournaments")?;
    fs::write(context.directory.join("config.json"), &config_bytes)?;
    let mut scheduler = Scheduler::new(config.budget);
    let mut candidates = Vec::new();
    for strategy in config.candidates {
        let allocated = scheduler.reserve(slice)?;
        let label = format!("candidate-{}", strategy.as_str());
        let result = context.epoch(strategy, allocated, &label)
            .unwrap_or_else(|e| CandidateResult::failed(strategy, e.to_string()));
        println!("CANDIDATE {} eligible={}", strategy.as_str(), result.eligible);
        candidates.push(result);
    }
    let winner = evaluator::select(&mut candidates);
    let router = Router::default();
    let mut dispatch = None;
    let mut status = "no_champion";
    if let Some(index) = winner {
        let selected = &candidates[index];
        router.promote(selected.strategy, selected.evidence.clone().ok_or("MISSING_EVIDENCE")?, selected.eligible, 0)?;
        // Actual routing through the atomically loaded snapshot, not through winner's local variable.
        let route = router.snapshot().ok_or("NO_ACTIVE_ROUTE")?;
        let allocated = scheduler.reserve(slice)?;
        let result = context.epoch(route.strategy, allocated, "routed-champion")
            .unwrap_or_else(|e| CandidateResult::failed(route.strategy, e.to_string()));
        if result.eligible { status = "passed"; }
        else { router.withdraw(route.generation)?; status = "dispatch_failed"; }
        dispatch = Some(result);
    }
    let report = json!({"schema":"kernel.tournament-result.v1", "session_id":context.session,
        "status":status,"provider":"deterministic_mock", "candidate_count":candidates.len(),
        "policy":"full_pass_then_pareto_then_units_latency_strategy", "budget_total":config.budget,
        "slice":slice,"budget_reserved":scheduler.reserved(),"budget_remaining":scheduler.remaining(),
        "candidates":candidates,"active_route":router.snapshot().as_deref(),"routed_epoch":dispatch,
        "config_sha256":hash(&config_bytes), "kernel_sha256":hash(&fs::read(std::env::current_exe()?)?),
        "limitations":["mock arithmetic only", "single epoch per strategy, not statistical evidence",
            "local trust, ephemeral self-contained signing keys", "in-memory route, no persistent production promotion",
            "wall budget covers child epochs, not supervisor overhead", "no cgroup aggregate CPU/RAM guarantee"]});
    atomic_write(&context.directory.join("tournament.json"), &report)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    println!("TOURNAMENT_REPORT: {}", context.directory.join("tournament.json").display());
    Ok(status == "passed")
}
fn main() {
    match run() {
        Ok(true) => (), Ok(false) => std::process::exit(1),
        Err(e) => { eprintln!("KERNEL_ERROR: {e}"); std::process::exit(2); }
    }
}

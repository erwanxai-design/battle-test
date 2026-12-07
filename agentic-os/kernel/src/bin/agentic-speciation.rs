//! One mother, one bounded proposal, three capped epochs, isolated Git lineage.
use kernel::{evaluator::CandidateResult, runtime::{atomic_write, hash, Context, Result},
    scheduler::{Budget, Scheduler}, speciation::{improves, Lineage}, Strategy};
use serde::Deserialize;
use serde_json::json;
use std::{fs::{self, File}, io::Read, path::{Path, PathBuf}};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config { schema: String, budget: Budget, mother: String, proposal: Option<String> }
fn load(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.take((topology_contract::MAX_BYTES+1) as u64).read_to_end(&mut bytes)?;
    topology_contract::parse(&bytes)?;
    Ok(bytes)
}
fn run() -> Result<bool> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize()?;
    let args: Vec<_> = std::env::args().skip(1).collect();
    let config_path = match args.as_slice() {
        [] => root.join("arenas/2b_speciation/config.json"),
        [flag, path] if flag == "--config" => PathBuf::from(path),
        _ => return Err("Usage: agentic-speciation [--config fichier.json]".into()),
    };
    let mut raw_config = Vec::new();
    File::open(config_path)?.take(16_385).read_to_end(&mut raw_config)?;
    if raw_config.len() > 16_384 { return Err("CONFIG_TOO_LARGE".into()); }
    let config: Config = serde_json::from_slice(&raw_config)?;
    if config.schema != "kernel.speciation.v1" { return Err("INVALID_SPECIATION_SCHEMA".into()); }
    let slice = config.budget.fair_slice(3)?;
    let mother = load(&root.join(&config.mother))?;
    let child = if let Some(path) = &config.proposal { load(&root.join(path))? }
        else { serde_json::to_vec_pretty(&topology_contract::parse(&mother)?.remove_duplicate_verification()?)? };
    // All graph checks precede repository creation and candidate execution.
    let context = Context::new(root, "speciation")?;
    fs::write(context.directory.join("config.json"), &raw_config)?;
    let mother_path = context.directory.join("mother.json");
    let child_path = context.directory.join("candidate.json");
    fs::write(&mother_path, &mother)?;
    fs::write(&child_path, &child)?;
    let lineage = Lineage::create(context.directory.join("lineage"), &mother, &child)?;
    let mut scheduler = Scheduler::new(config.budget);
    let mut evaluate = |path: &Path, label: &str| -> Result<CandidateResult> {
        let allocated = scheduler.reserve(slice)?;
        Ok(context.epoch_with_topology(Strategy::Topology, allocated, label, Some(path))
            .unwrap_or_else(|e| CandidateResult::failed(Strategy::Topology, e.to_string())))
    };
    let mother_result = evaluate(&mother_path, "mother")?;
    let child_result = evaluate(&child_path, "candidate")?;
    let improvement = improves(&mother_result, &child_result);
    let mut confirmation = None;
    let mut accepted = false;
    let status;
    if mother_result.eligible {
        let path = if improvement { &child_path } else { &mother_path };
        let result = evaluate(path, "confirmation")?;
        if result.eligible {
            if improvement {
                // No branch/blob substitution between evaluation and local promotion.
                if hash(&lineage.candidate_bytes()?) != hash(&child)
                    || hash(&fs::read(&child_path)?) != hash(&child) { return Err("CANDIDATE_CHANGED".into()); }
                lineage.accept()?;
                accepted = true;
            }
            status = if accepted { "accepted" } else { "rejected" };
        } else { status = "confirmation_failed"; }
        confirmation = Some(result);
    } else { status = "baseline_failed"; }
    let champion = lineage.champion_bytes()?;
    // Source genome is never overwritten. This is an experimental, per-run artifact.
    fs::write(context.directory.join("active_brain.json"), &champion)?;
    lineage.bundle(&context.directory.join("lineage.bundle"))?;
    let report = json!({"schema":"kernel.speciation-result.v1", "session_id":context.session,
        "status":status,"accepted":accepted,"provider":"deterministic_mock",
        "mutation":if config.proposal.is_some() { "operator_proposal" } else { "remove_duplicate_verification" },
        "policy":"full_pass_baseline_and_candidate_then_strictly_lower_mock_cost_then_confirmation",
        "mother":mother_result,"candidate":child_result,"confirmation":confirmation,
        "mother_topology_sha256":hash(&mother),"candidate_topology_sha256":hash(&child),
        "active_topology_sha256":hash(&champion),
        "lineage":{"mother_commit":lineage.mother_commit,"candidate_commit":lineage.child_commit,
            "champion_commit":lineage.champion_commit()?,"bundle":"lineage.bundle",
            "candidate_branch":"species/candidate-001","mother_branch":"species/mother","active_branch":"champion"},
        "budget_total":config.budget,"budget_reserved":scheduler.reserved(),"budget_remaining":scheduler.remaining(),
        "slice":slice,"config_sha256":hash(&raw_config),
        "limitations":["one deterministic mutation, not LLM-generated", "public arithmetic smoke benchmark only",
            "sequential graph subset, no fanout or memory mutation", "experimental local Git promotion, not production",
            "no external signing root or hostile-operator protection", "same isolation limits as milestones 1 and 2"]});
    atomic_write(&context.directory.join("speciation.json"), &report)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    println!("SPECIATION_REPORT: {}", context.directory.join("speciation.json").display());
    // Rejection is a completed safety decision, not an infrastructure error.
    Ok(matches!(status, "accepted" | "rejected"))
}
fn main() {
    match run() {
        Ok(true) => (), Ok(false) => std::process::exit(1),
        Err(e) => { eprintln!("SPECIATION_ERROR: {e}"); std::process::exit(2); }
    }
}

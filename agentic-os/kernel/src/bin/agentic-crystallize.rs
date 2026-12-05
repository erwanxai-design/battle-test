use kernel::{crystallizer::{self, Request, SkillRouter, WasmSkill, FUEL_PER_CALL}, runtime::{Context, Result, hash, atomic_write}};
use serde_json::json;
use std::{fs, path::PathBuf, sync::Arc};
const CASES: &[u8] = include_bytes!("../../../golden_benchmarks/skill_cases.json");
fn run() -> Result<bool> {
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize()?;
    let args:Vec<_>=std::env::args().skip(1).collect();
    let source=match args.as_slice() { []=>root.join("genome/crystallized/arithmetic.wat"), [f,p] if f=="--wat"=>PathBuf::from(p), _=>return Err("Usage: agentic-crystallize [--wat file]".into()) };
    if fs::read(root.join("golden_benchmarks/skill_cases.json"))? != CASES { return Err("SHADOW_INVARIANT_FAILED".into()); }
    let source_bytes=fs::read(source)?;
    if source_bytes.len()>65_536 { return Err("WAT_TOO_LARGE".into()); }
    let bytes=wat::parse_bytes(&source_bytes)?.into_owned();
    let cases:Vec<Request>=serde_json::from_slice(CASES)?;
    let context=Context::new(root,"crystallization")?;
    let script=context.root.join("genome/skills/arithmetic.py");
    let reference_hash=hash(&fs::read(&script)?);
    let expected=crystallizer::reference(&script,&cases,&context.directory)?;
    let router=SkillRouter::new(script);
    let skill=Arc::new(WasmSkill::load(&bytes)?);
    let error=router.shadow_and_promote(skill.clone(),&cases,&expected).err().map(|e|e.to_string());
    let passed=error.is_none();
    let mut dispatch=None;
    if passed {
        fs::write(context.directory.join("skill.wasm"),&bytes)?;
        let response=router.execute(&cases[1],&context.directory)?;
        if response!=expected[1] { return Err("ROUTED_SKILL_MISMATCH".into()); }
        dispatch=Some(response);
    }
    let report=json!({"schema":"kernel.crystallization.v1","status":if passed{"passed"}else{"rejected"},
        "session_id":context.session,"shadow_cases":cases.len(),"shadow_cases_sha256":hash(CASES),
        "source_wat_sha256":hash(&source_bytes),"wasm_sha256":skill.sha256,"reference_sha256":reference_hash,
        "active_backend":router.name(),"error":error,"routed_response":dispatch,
        "fuel_per_call":FUEL_PER_CALL,"shadow_fuel_reserved":FUEL_PER_CALL*cases.len() as u64,
        "routed_fuel_reserved":FUEL_PER_CALL,"total_fuel_reserved":FUEL_PER_CALL*(cases.len() as u64+1),
        "artifact":if passed{Some("skill.wasm")}else{None},
        "limitations":["hand-written WAT counterpart, not automatic Python-to-Rust translation","core wasm ABI, not WIT/Protobuf yet",
        "trusted Python reference subprocess, not hostile-code cage","finite shadow suite is not formal equivalence","local in-memory promotion only"]});
    atomic_write(&context.directory.join("crystallization.json"),&report)?;
    println!("{}",serde_json::to_string_pretty(&report)?);
    println!("CRYSTALLIZATION_REPORT: {}",context.directory.join("crystallization.json").display());
    Ok(passed)
}
fn main(){match run(){Ok(true)=>(),Ok(false)=>std::process::exit(1),Err(e)=>{eprintln!("CRYSTALLIZATION_ERROR: {e}");std::process::exit(2);}}}

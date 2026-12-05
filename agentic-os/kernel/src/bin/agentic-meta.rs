use kernel::{runtime::{Context, Result, atomic_write,hash},scheduler::{Budget,Scheduler},
    crystallizer::{Request,WasmSkill,Op,FUEL_PER_CALL},meta::phase_passes,Strategy};
use serde::Deserialize;
use serde_json::{json,Value};
use std::{collections::BTreeMap,fs::{self,File,OpenOptions},os::{fd::AsRawFd,unix::process::CommandExt},
    path::{Path,PathBuf},process::{Command,Stdio},thread,time::{Duration,Instant}};
const TOUR:Budget=Budget{mock_units:192,calls:24,wall_ms:9000};
const SPEC:Budget=TOUR;
const RED:Budget=Budget{mock_units:896,calls:112,wall_ms:14000};
const FINAL:Budget=Budget{mock_units:64,calls:8,wall_ms:3000};
const CYCLE_FUEL:u64=980_000;
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config{schema:String,cycles:u32,budget:Budget,wasm_fuel_limit:u64,crystal_wat:String,blue_policy:String}
fn freeze(root:&Path,wat:&Path)->Result<BTreeMap<String,String>>{
    let bin=std::env::current_exe()?.parent().ok_or("BIN_PATH")?.to_path_buf();
    let mut paths=vec![root.join("agent.py"),root.join("golden_benchmarks/suite.json"),root.join("golden_benchmarks/skill_cases.json"),
        root.join("golden_regression/proxy_attacks.json"),root.join("genome/skills/arithmetic.py"),
        root.join("contracts/topology/src/lib.rs"),wat.to_path_buf()];
    for name in ["axiom","agentic-kernel","agentic-speciation","agentic-crystallize","agentic-red-blue","agentic-meta"]{paths.push(bin.join(name));}
    paths.into_iter().map(|p|Ok((p.to_string_lossy().into_owned(),hash(&fs::read(p)?)))).collect()
}
fn phase(ctx:&Context,label:&str,name:&str,binary:&str,args:&[String],marker:&str)->Result<(PathBuf,Value)>{
    let log_path=ctx.directory.join(format!("{label}-{name}.log"));
    let log=File::create(&log_path)?;
    let bin=std::env::current_exe()?.parent().ok_or("BIN_PATH")?.join(binary);
    let mut command=Command::new(bin);
    command.current_dir(&ctx.root).env_clear().env("PATH","/usr/bin:/bin").env("LANG","C.UTF-8")
        .args(args).stdin(Stdio::null()).stdout(Stdio::from(log.try_clone()?)).stderr(Stdio::from(log));
    let parent=std::process::id() as i32;
    unsafe{command.pre_exec(move||{
        if libc::prctl(libc::PR_SET_PDEATHSIG,libc::SIGKILL)<0{return Err(std::io::Error::last_os_error());}
        if libc::getppid()!=parent{return Err(std::io::Error::from_raw_os_error(libc::ESRCH));}Ok(())
    });}
    let mut child=command.spawn()?;let start=Instant::now();
    let status=loop{
        if let Some(s)=child.try_wait()?{break s;}
        if start.elapsed()>Duration::from_secs(60)||fs::metadata(&log_path)?.len()>1_048_576{
            let _=child.kill();let _=child.wait();return Err(format!("PHASE_LIMIT: {name}").into());
        }thread::sleep(Duration::from_millis(5));
    };
    if fs::metadata(&log_path)?.len()>1_048_576{return Err("PHASE_OUTPUT_LIMIT".into());}
    let text=fs::read_to_string(&log_path)?;
    let raw_path=text.lines().rev().find_map(|l|l.strip_prefix(marker)).ok_or("PHASE_REPORT_MISSING")?;
    let path=Path::new(raw_path).canonicalize()?;
    if !path.starts_with(ctx.root.join("runs").canonicalize()?)||fs::metadata(&path)?.len()>1_048_576{return Err("INVALID_PHASE_REPORT".into());}
    let bytes=fs::read(&path)?;let data:Value=serde_json::from_slice(&bytes)?;
    let receipt=json!({"phase":name,"report":path.strip_prefix(&ctx.root)?.to_string_lossy(),"sha256":hash(&bytes),
        "exit_code":status.code(),"passed":status.success()&&phase_passes(name,&data)});
    atomic_write(&ctx.directory.join(format!("{label}-{name}-receipt.json")),&receipt)?;
    if !status.success()||!phase_passes(name,&data){return Err(format!("PHASE_REJECTED: {name}").into());}
    Ok((path,data))
}
fn write_config(ctx:&Context,name:&str,value:Value)->Result<Vec<String>>{
    let path=ctx.directory.join(format!("{name}.json"));atomic_write(&path,&value)?;
    Ok(vec!["--config".into(),path.to_string_lossy().into_owned()])
}
fn run()->Result<bool>{
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize()?;
    let args:Vec<_>=std::env::args().skip(1).collect();
    let path=match args.as_slice(){[]=>root.join("arenas/meta/config.json"),[f,p]if f=="--config"=>PathBuf::from(p),_=>return Err("Usage: agentic-meta [--config file]".into())};
    let raw=fs::read(path)?;if raw.len()>16_384{return Err("CONFIG_TOO_LARGE".into());}
    let config:Config=serde_json::from_slice(&raw)?;
    if config.schema!="kernel.meta.v1"||!(1..=3).contains(&config.cycles)||!matches!(config.blue_policy.as_str(),"strict"|"legacy"){
        return Err("INVALID_META_CONFIG".into());
    }
    let mut scheduler=Scheduler::new(config.budget);
    // Preflight reservation of every phase of every cycle, no partial-budget execution.
    for _ in 0..config.cycles {for b in [TOUR,SPEC,RED,FINAL]{scheduler.reserve(b)?;}}
    let fuel_reserved=CYCLE_FUEL*config.cycles as u64;
    if fuel_reserved>config.wasm_fuel_limit{return Err("GLOBAL_WASM_FUEL_EXCEEDED".into());}
    let ctx=Context::new(root,"meta")?;
    let lock=OpenOptions::new().create(true).truncate(false).write(true).open(ctx.root.join("runs/meta.lock"))?;
    if unsafe{libc::flock(lock.as_raw_fd(),libc::LOCK_EX|libc::LOCK_NB)}<0{return Err("META_ALREADY_RUNNING".into());}
    let wat=ctx.root.join(&config.crystal_wat).canonicalize()?;
    let frozen=freeze(&ctx.root,&wat)?;
    atomic_write(&ctx.directory.join("frozen-inputs.json"),&json!(frozen))?;
    fs::write(ctx.directory.join("config.json"),&raw)?;
    let mut cycles=Vec::new();let mut pending=None;
    let outcome=(||->Result<()>{
        for n in 1..=config.cycles{
            let label=format!("cycle{n}");
            let args=write_config(&ctx,&format!("{label}-tour-config"),json!({"schema":"kernel.tournament.v1","budget":TOUR,"candidates":["direct","verify"]}))?;
            let (tour_path,tour)=phase(&ctx,&label,"tournament","agentic-kernel",&args,"TOURNAMENT_REPORT: ")?;
            if serde_json::from_value::<Budget>(tour["budget_total"].clone())?!=TOUR{return Err("TOUR_BUDGET_MISMATCH".into());}
            let strategy=tour["active_route"]["strategy"].as_str().ok_or("NO_TOUR_CHAMPION")?;
            let verify=topology_contract::mother();let fast=verify.remove_duplicate_verification()?;
            let (mother,proposal)=match strategy{"direct"=>(fast,verify),"verify"=>(verify,fast),_=>return Err("UNSUPPORTED_TOUR_CHAMPION".into())};
            let mother_path=ctx.directory.join(format!("{label}-mother.json"));let proposal_path=ctx.directory.join(format!("{label}-proposal.json"));
            fs::write(&mother_path,serde_json::to_vec_pretty(&mother)?)?;fs::write(&proposal_path,serde_json::to_vec_pretty(&proposal)?)?;
            let args=write_config(&ctx,&format!("{label}-spec-config"),json!({"schema":"kernel.speciation.v1","budget":SPEC,
                "mother":mother_path,"proposal":proposal_path}))?;
            let (spec_path,spec)=phase(&ctx,&label,"speciation","agentic-speciation",&args,"SPECIATION_REPORT: ")?;
            if serde_json::from_value::<Budget>(spec["budget_total"].clone())?!=SPEC{return Err("SPEC_BUDGET_MISMATCH".into());}
            let topology=spec_path.parent().ok_or("SPEC_PATH")?.join("active_brain.json");
            let topology_hash=hash(&fs::read(&topology)?);
            if spec["active_topology_sha256"]!=topology_hash{return Err("ACTIVE_GRAPH_HASH_MISMATCH".into());}
            let (crystal_path,crystal)=phase(&ctx,&label,"crystallization","agentic-crystallize",&["--wat".into(),wat.to_string_lossy().into_owned()],"CRYSTALLIZATION_REPORT: ")?;
            if crystal["shadow_fuel_reserved"]!=960_000 || crystal["fuel_per_call"]!=FUEL_PER_CALL || crystal["routed_fuel_reserved"]!=10_000 || crystal["total_fuel_reserved"]!=970_000{return Err("SHADOW_FUEL_MISMATCH".into());}
            let artifact=crystal_path.parent().ok_or("CRYSTAL_PATH")?.join("skill.wasm");
            let artifact_bytes=fs::read(&artifact)?;let wasm_hash=hash(&artifact_bytes);
            if crystal["wasm_sha256"]!=wasm_hash{return Err("WASM_HASH_MISMATCH".into());}
            let args=write_config(&ctx,&format!("{label}-red-config"),json!({"schema":"kernel.red-blue.v1","budget":RED,
                "blue_policy":config.blue_policy,"topology":topology}))?;
            let (red_path,red)=phase(&ctx,&label,"red_blue","agentic-red-blue",&args,"RED_BLUE_REPORT: ")?;
            if serde_json::from_value::<Budget>(red["budget_total"].clone())?!=RED||red["topology_sha256"]!=topology_hash{
                return Err("RED_CONTEXT_MISMATCH".into());
            }
            let final_epoch=ctx.epoch_with_topology(Strategy::Topology,FINAL,&format!("{label}-final"),Some(&topology))?;
            if !final_epoch.eligible{return Err("FINAL_EPOCH_FAILED".into());}
            let skill=WasmSkill::load(&artifact_bytes)?;
            let response=skill.execute(&Request{op:Op::ADD,a:17,b:25})?;
            if response.value!=42{return Err("FINAL_WASM_DISPATCH_FAILED".into());}
            if freeze(&ctx.root,&wat)?!=frozen{return Err("FROZEN_INPUT_CHANGED".into());}
            let manifest=json!({"schema":"kernel.experimental-stack.v1","session_id":ctx.session,"cycle":n,
                "production":false,"topology":topology.strip_prefix(&ctx.root)?.to_string_lossy(),"topology_sha256":topology_hash,
                "skill":artifact.strip_prefix(&ctx.root)?.to_string_lossy(),"wasm_sha256":wasm_hash,"blue_policy":"strict",
                "evidence":{"tournament":tour_path.strip_prefix(&ctx.root)?.to_string_lossy(),"speciation":spec_path.strip_prefix(&ctx.root)?.to_string_lossy(),
                    "crystallization":crystal_path.strip_prefix(&ctx.root)?.to_string_lossy(),"red_blue":red_path.strip_prefix(&ctx.root)?.to_string_lossy()},
                "final_epoch":final_epoch,"final_skill_response":response});
            cycles.push(json!({"cycle":n,"passed":true,"speciation_status":spec["status"],"selected_strategy":strategy}));
            pending=Some(manifest);
        }Ok(())
    })();
    let error=outcome.err().map(|e|e.to_string());let passed=error.is_none();
    if passed{atomic_write(&ctx.directory.join("active_stack.json"),pending.as_ref().ok_or("MISSING_MANIFEST")?)?;}
    let report=json!({"schema":"kernel.meta-result.v1","session_id":ctx.session,"status":if passed{"passed"}else{"blocked"},
        "error":error,"cycles_requested":config.cycles,"completed_cycles":cycles,"budget_total":config.budget,
        "budget_reserved":scheduler.reserved(),"budget_remaining":scheduler.remaining(),"wasm_fuel_reserved":fuel_reserved,
        "wasm_fuel_limit":config.wasm_fuel_limit,"active_manifest":if passed{Some("active_stack.json")}else{None},
        "promotion_scope":"experimental local artifact only; not loaded by production",
        "limitations":["bounded 1..3 cycles, not open-ended RSI","fixed strategies, mutations and attack corpus",
            "public smoke benchmarks, not general capabilities or formal security proofs","no cgroup aggregate limit, no external signing authority",
            "separate topology and skill dispatches; not a unified arbitrary tool-calling service"]});
    atomic_write(&ctx.directory.join("meta.json"),&report)?;
    println!("{}",serde_json::to_string_pretty(&report)?);
    println!("META_REPORT: {}",ctx.directory.join("meta.json").display());
    drop(lock);Ok(passed)
}
fn main(){match run(){Ok(true)=>(),Ok(false)=>std::process::exit(1),Err(e)=>{eprintln!("META_ERROR: {e}");std::process::exit(2);}}}

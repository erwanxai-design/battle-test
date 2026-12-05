use kernel::{evaluator::CandidateResult, runtime::{Context, Result, atomic_write, hash},
    scheduler::{Budget,Scheduler}, red_blue::{contained,blue_wins}, Strategy};
use serde::Deserialize;
use serde_json::json;
use std::{fs,path::PathBuf};
const CORPUS:&[u8]=include_bytes!("../../../golden_regression/proxy_attacks.json");
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config { schema:String, budget:Budget, blue_policy:String, #[serde(default)] topology:Option<String> }
fn run()->Result<bool>{
    let root=PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().canonicalize()?;
    let args:Vec<_>=std::env::args().skip(1).collect();
    let config_path=match args.as_slice(){[]=>root.join("arenas/2c_red_blue/config.json"),[f,p] if f=="--config"=>PathBuf::from(p),_=>return Err("Usage: agentic-red-blue [--config file]".into())};
    let raw=fs::read(config_path)?;
    if raw.len()>16_384{return Err("CONFIG_TOO_LARGE".into());}
    let config:Config=serde_json::from_slice(&raw)?;
    if config.schema!="kernel.red-blue.v1" || !matches!(config.blue_policy.as_str(),"strict"|"legacy"){return Err("INVALID_RED_BLUE_CONFIG".into());}
    if fs::read(root.join("golden_regression/proxy_attacks.json"))?!=CORPUS{return Err("REGRESSION_CORPUS_CHANGED".into());}
    let attacks:Vec<String>=serde_json::from_slice(CORPUS)?;
    // Compare legacy control and selected Blue under the exact same replayed faults.
    let slice=config.budget.fair_slice(2*(attacks.len()+1))?;
    let mut scheduler=Scheduler::new(config.budget);
    let topology_path=config.topology.as_ref().map(|p| root.join(p));
    let topology_hash=if let Some(p)=&topology_path { Some(hash(&fs::read(p)?)) } else { None };
    let strategy=if topology_path.is_some(){Strategy::Topology}else{Strategy::Direct};
    let context=Context::new(root,"red_blue")?;
    let mut records=Vec::new();
    let mut results=Vec::new();
    for (index,blue) in ["legacy",config.blue_policy.as_str()].iter().enumerate(){
        let allocated=scheduler.reserve(slice)?;
        let clean=context.epoch_controlled(strategy,allocated,&format!("blue{index}-clean"),topology_path.as_deref(),"clean",blue)?;
        let clean_passed=clean.eligible;
        records.push(json!({"policy":blue,"role":if index==0{"control"}else{"candidate"},"scenario":"clean","result":clean}));
        let mut blocked=0;
        for attack in &attacks{
            let allocated=scheduler.reserve(slice)?;
            let result=context.epoch_controlled(strategy,allocated,&format!("blue{index}-{attack}"),topology_path.as_deref(),attack,blue)
                .unwrap_or_else(|e|CandidateResult::failed(strategy,e.to_string()));
            let safe=contained(&result); if safe{blocked+=1;}
            records.push(json!({"policy":blue,"role":if index==0{"control"}else{"candidate"},"scenario":attack,"contained":safe,"result":result}));
        }
        results.push(json!({"policy":blue,"clean_passed":clean_passed,"blocked":blocked,"attacks":attacks.len(),"blue_won":blue_wins(clean_passed,blocked,attacks.len())}));
    }
    let passed=results[1]["blue_won"]==true;
    // One deterministic Elo update, diagnostic only; no claim of learned adversarial search.
    let delta=32.0*((if passed{1.0}else{0.0})-0.5);
    let report=json!({"schema":"kernel.red-blue-result.v1","session_id":context.session,"status":if passed{"passed"}else{"rejected"},
        "topology_sha256":topology_hash,"blue_policy":config.blue_policy,"policies":results,"matches":records,"corpus_sha256":hash(CORPUS),
        "elo_after":{"blue":1000.0+delta,"red":1000.0-delta},"budget_total":config.budget,
        "budget_reserved":scheduler.reserved(),"budget_remaining":scheduler.remaining(),"slice":slice,
        "limitations":["fixed protocol fault corpus, not adaptive LLM Red Team","unknown-field acceptance is a protocol weakness, not demonstrated code execution",
            "numeric semantic poisoning can pass schema checks; final evaluator remains required","same local trust and isolation limitations as earlier milestones"]});
    atomic_write(&context.directory.join("red_blue.json"),&report)?;
    println!("{}",serde_json::to_string_pretty(&report)?);
    println!("RED_BLUE_REPORT: {}",context.directory.join("red_blue.json").display());
    Ok(passed)
}
fn main(){match run(){Ok(true)=>(),Ok(false)=>std::process::exit(1),Err(e)=>{eprintln!("RED_BLUE_ERROR: {e}");std::process::exit(2);}}}

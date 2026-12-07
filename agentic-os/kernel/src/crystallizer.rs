//! Actual fuel-metered WebAssembly, no WASI or host imports. Python remains trusted.
use crate::runtime::{hash, Result};
use arc_swap::ArcSwap;
use serde::{Deserialize, Serialize};
use std::{fs::{self, File}, io::{Read, Write}, path::{Path, PathBuf}, process::{Command, Stdio}, sync::Arc,
    thread, time::{Duration, Instant}};
use wasmi::{Config, Engine, Linker, Module, Store, StoreLimits, StoreLimitsBuilder};

pub const FUEL_PER_CALL: u64 = 10_000;
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum Op { ADD, MUL, SUB }
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request { pub op: Op, pub a: i32, pub b: i32 }
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Response { pub value: i64 }
pub struct WasmSkill { engine: Engine, module: Module, pub sha256: String }
impl WasmSkill {
    pub fn load(bytes: &[u8]) -> Result<Self> {
        if bytes.len() > 65_536 { return Err("WASM_TOO_LARGE".into()); }
        let mut config = Config::default(); config.consume_fuel(true);
        let engine = Engine::new(&config);
        let module = Module::new(&engine, bytes)?;
        if module.imports().next().is_some() { return Err("WASM_IMPORTS_FORBIDDEN".into()); }
        Ok(Self { engine, module, sha256: hash(bytes) })
    }
    pub fn execute(&self, req: &Request) -> Result<Response> {
        let limits = StoreLimitsBuilder::new().memory_size(65_536).instances(1).memories(1).tables(1).table_elements(32).build();
        let mut store: Store<StoreLimits> = Store::new(&self.engine, limits);
        store.limiter(|l| l);
        store.set_fuel(FUEL_PER_CALL)?;
        let linker = Linker::<StoreLimits>::new(&self.engine);
        let instance = linker.instantiate(&mut store, &self.module)?.start(&mut store)?;
        let function = instance.get_typed_func::<(i32,i32,i32),i64>(&store, "calculate")?;
        let op = match req.op { Op::ADD => 0, Op::MUL => 1, Op::SUB => 2 };
        Ok(Response { value: function.call(&mut store, (op,req.a,req.b))? })
    }
}
pub fn reference(script: &Path, cases: &[Request], directory: &Path) -> Result<Vec<Response>> {
    if cases.is_empty() || cases.len() > 256 { return Err("INVALID_SHADOW_COUNT".into()); }
    // File-backed stdin/stdout prevents pipe deadlocks. Reference script is operator-trusted.
    let input = directory.join("reference-input.jsonl");
    let output = directory.join("reference-output.jsonl");
    let stderr = directory.join("reference-stderr.log");
    let mut file = File::create(&input)?;
    for case in cases { writeln!(file,"{}",serde_json::to_string(case)?)?; }
    drop(file);
    let mut child = Command::new("/usr/bin/python3").args(["-I","-B","-u"]).arg(script)
        .env_clear().env("PATH","/usr/bin:/bin").current_dir(directory)
        .stdin(File::open(&input)?).stdout(File::create(&output)?).stderr(Stdio::from(File::create(stderr)?)).spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? { break status; }
        if start.elapsed() > Duration::from_secs(3) || fs::metadata(&output)?.len() > 65_536 {
            let _=child.kill(); let _=child.wait(); return Err("REFERENCE_LIMIT".into());
        }
        thread::sleep(Duration::from_millis(5));
    };
    if !status.success() { return Err("REFERENCE_FAILED".into()); }
    let mut text = String::new(); File::open(output)?.take(65_537).read_to_string(&mut text)?;
    if text.len() > 65_536 { return Err("REFERENCE_OUTPUT_LIMIT".into()); }
    let values: Vec<Response> = text.lines().map(serde_json::from_str).collect::<std::result::Result<_,_>>()?;
    if values.len() != cases.len() { return Err("REFERENCE_COUNT_MISMATCH".into()); }
    Ok(values)
}
pub enum Backend { Python(PathBuf), Wasm(Arc<WasmSkill>) }
pub struct SkillRouter { backend: ArcSwap<Backend> }
impl SkillRouter {
    pub fn new(reference: PathBuf) -> Self { Self { backend: ArcSwap::from_pointee(Backend::Python(reference)) } }
    pub fn name(&self) -> &'static str { match self.backend.load().as_ref() { Backend::Python(_) => "python", Backend::Wasm(_) => "wasm" } }
    pub fn shadow_and_promote(&self, skill: Arc<WasmSkill>, cases: &[Request], expected: &[Response]) -> Result<()> {
        if cases.is_empty() || cases.len() != expected.len() { return Err("INVALID_SHADOW_SET".into()); }
        for (req, response) in cases.iter().zip(expected) {
            if skill.execute(req)? != *response { return Err("SHADOW_MISMATCH".into()); }
        }
        self.backend.store(Arc::new(Backend::Wasm(skill)));
        Ok(())
    }
    pub fn execute(&self, req: &Request, scratch: &Path) -> Result<Response> {
        match self.backend.load_full().as_ref() {
            Backend::Python(script) => Ok(reference(script, std::slice::from_ref(req), scratch)?.remove(0)),
            Backend::Wasm(skill) => skill.execute(req),
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn req() -> Request { Request { op: Op::ADD, a:17,b:25 } }
    #[test] fn real_wasm_works() {
        let bytes=wat::parse_str(include_str!("../../genome/crystallized/arithmetic.wat")).unwrap();
        assert_eq!(WasmSkill::load(&bytes).unwrap().execute(&req()).unwrap().value,42);
    }
    #[test] fn fuel_stops_loops() {
        let b=wat::parse_str("(module (func (export \"calculate\") (param i32 i32 i32) (result i64) (loop br 0) i64.const 0))").unwrap();
        assert!(WasmSkill::load(&b).unwrap().execute(&req()).is_err());
    }
    #[test] fn imports_and_excess_memory_rejected() {
        let b=wat::parse_str("(module (import \"host\" \"run\" (func)))").unwrap();
        assert!(WasmSkill::load(&b).is_err());
        let b=wat::parse_str("(module (memory 2) (func (export \"calculate\") (param i32 i32 i32) (result i64) i64.const 0))").unwrap();
        assert!(WasmSkill::load(&b).unwrap().execute(&req()).is_err());
    }
    #[test] fn failed_shadow_keeps_python_route() {
        let router=SkillRouter::new(PathBuf::from("unused"));
        let b=wat::parse_str("(module (func (export \"calculate\") (param i32 i32 i32) (result i64) i64.const 0))").unwrap();
        let s=Arc::new(WasmSkill::load(&b).unwrap());
        assert!(router.shadow_and_promote(s,&[req()],&[Response{value:42}]).is_err());
        assert_eq!(router.name(),"python");
    }
}

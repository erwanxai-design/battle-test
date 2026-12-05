use crate::{evaluator::{self, CandidateResult, Expected}, scheduler::Budget, Strategy};
use sha2::{Digest, Sha256};
use std::{fs::{self, File}, io::{self, Read}, os::unix::process::CommandExt, path::{Path, PathBuf},
    process::{Command, Stdio}, thread, time::{Duration, Instant}};
pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub fn hash(bytes: &[u8]) -> String { Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect() }
pub fn atomic_write(path: &Path, value: &serde_json::Value) -> Result<()> {
    let temporary = path.with_extension("tmp");
    fs::write(&temporary, serde_json::to_vec_pretty(value)?)?;
    fs::rename(temporary, path)?;
    Ok(())
}
pub struct Context {
    pub root: PathBuf, pub axiom: PathBuf, pub directory: PathBuf, pub session: String,
    pub agent_hash: String, pub axiom_hash: String, pub golden_hash: String, pub total: u64,
}
impl Context {
    pub fn new(root: PathBuf, group: &str) -> Result<Self> {
        let axiom = std::env::current_exe()?.parent().ok_or("BINARY_PATH")?.join("axiom").canonicalize()?;
        let mut nonce = [0u8; 16]; File::open("/dev/urandom")?.read_exact(&mut nonce)?;
        let session: String = nonce.iter().map(|b| format!("{b:02x}")).collect();
        let directory = root.join("runs").join(group).join(&session);
        fs::create_dir_all(&directory)?;
        let golden = fs::read(root.join("golden_benchmarks/suite.json"))?;
        // La suite unifiée est un objet { "tasks": [...] } (format Axiome build3).
        // Compter les tâches depuis le tableau `tasks` pour rester compatible.
        let parsed: serde_json::Value = serde_json::from_slice(&golden)?;
        let total = match parsed.get("tasks").and_then(|t| t.as_array()) {
            Some(tasks) => tasks.len() as u64,
            None => serde_json::from_slice::<Vec<serde_json::Value>>(&golden)?.len() as u64,
        };
        Ok(Self { agent_hash: hash(&fs::read(root.join("agent.py"))?), axiom_hash: hash(&fs::read(&axiom)?),
            golden_hash: hash(&golden), root, axiom, directory, session, total })
    }
    pub fn epoch(&self, strategy: Strategy, budget: Budget, label: &str) -> Result<CandidateResult> {
        self.epoch_with_topology(strategy, budget, label, None)
    }
    pub fn epoch_with_topology(&self, strategy: Strategy, budget: Budget, label: &str, topology: Option<&Path>) -> Result<CandidateResult> {
        self.epoch_controlled(strategy, budget, label, topology, "clean", "strict")
    }
    pub fn epoch_controlled(&self, strategy: Strategy, budget: Budget, label: &str, topology: Option<&Path>, chaos: &str, blue: &str) -> Result<CandidateResult> {
        let topology_hash = if let Some(path) = topology {
            let mut bytes = Vec::new();
            File::open(path)?.take((topology_contract::MAX_BYTES+1) as u64).read_to_end(&mut bytes)?;
            topology_contract::parse(&bytes)?;
            Some(hash(&bytes))
        } else { None };
        let epoch_id = format!("{}-{label}", self.session);
        let log_path = self.directory.join(format!("{label}.log"));
        let log = File::create(&log_path)?;
        let mut cmd = Command::new(&self.axiom);
        cmd.current_dir(&self.root).env_clear().env("PATH", "/usr/bin:/bin").env("LANG", "C.UTF-8")
            .env("AXIOM_STRATEGY", strategy.as_str()).env("AXIOM_EPOCH_ID", &epoch_id)
            .env("AXIOM_BUDGET", budget.mock_units.to_string()).env("AXIOM_MAX_CALLS", budget.calls.to_string())
            .env("AXIOM_TIMEOUT_MS", budget.wall_ms.to_string())
            .env("AXIOM_CHAOS",chaos).env("AXIOM_BLUE_POLICY",blue)
            .stdin(Stdio::null()).stdout(Stdio::from(log.try_clone()?)).stderr(Stdio::from(log));
        if let Some(path) = topology { cmd.env("AXIOM_TOPOLOGY_FILE", path); }
        let kernel_pid = std::process::id() as i32;
        unsafe { cmd.pre_exec(move || {
            if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL) < 0 { return Err(io::Error::last_os_error()); }
            if libc::getppid() != kernel_pid { return Err(io::Error::from_raw_os_error(libc::ESRCH)); }
            Ok(())
        }); }
        let started = Instant::now();
        let mut child = cmd.spawn()?;
        let status = loop {
            if let Some(status) = child.try_wait()? { break status; }
            // Supervisor overhead (binary hashing/signature) is outside child wall budget.
            // Outer watchdog prevents a stuck supervisor from blocking the kernel forever.
            if started.elapsed() > Duration::from_millis(budget.wall_ms + 20_000)
                || fs::metadata(&log_path)?.len() > 262_144 {
                let _ = child.kill(); let _ = child.wait();
                return Err("AXIOM_WATCHDOG_OR_OUTPUT_LIMIT".into());
            }
            thread::sleep(Duration::from_millis(5));
        };
        if fs::metadata(&log_path)?.len() > 262_144 { return Err("AXIOM_OUTPUT_LIMIT".into()); }
        let output = fs::read_to_string(&log_path)?;
        let raw_path = output.lines().rev().find_map(|s| s.strip_prefix("VERDICT_SIGNED: "))
            .ok_or("AXIOM_REPORT_MISSING")?;
        let path = Path::new(raw_path).canonicalize()?;
        if !path.starts_with(self.root.join("runs").canonicalize()?) || path.file_name().and_then(|s| s.to_str()) != Some("verdict.json") {
            return Err("INVALID_EVIDENCE_PATH".into());
        }
        if fs::metadata(&path)?.len() > 262_144 { return Err("EVIDENCE_TOO_LARGE".into()); }
        let raw = fs::read(&path)?;
        let expected = Expected { strategy, epoch_id: &epoch_id, budget, topology_hash: topology_hash.as_deref(), chaos, blue_policy: blue,
            agent_hash: &self.agent_hash, axiom_hash: &self.axiom_hash, golden_hash: &self.golden_hash,
            total: self.total, supervisor_code: status.code() };
        let measurement = evaluator::verify(&raw, &expected)?;
        // Copy exact evidence bytes; origin is an invocation of our selected local Axiome.
        let evidence = self.directory.join(format!("{label}.verdict.json"));
        fs::write(&evidence, &raw)?;
        Ok(CandidateResult::measured(measurement, evidence.strip_prefix(&self.root)?.to_string_lossy().into_owned()))
    }
}

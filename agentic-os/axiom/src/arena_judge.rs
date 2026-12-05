//! Juge local de confiance : proxy FD factice, verdict Ed25519 et tests déterministes.
//! Confinement optionnel expérimental; ne pas lui soumettre de code non fiable.
use anyhow::{bail, Context, Result};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey, Verifier};
use serde::{Deserialize, Serialize};
use rand::RngCore;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::fd::AsRawFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub const AXIOM_BENCH_HASH: &str = "b2e3af709bb4f984b19a49479a5ada409a2dd2b43898df3bfb14f3fa1a1b5526";
pub const LOCAL_SUITE_HASH: &str = "a94794ed57294dec2a02756f84913c0462637c233ee0aea55dabc9c683d15146";
const MAX_OUTPUT: u64 = 16384;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RawSuite { name: String, version: u32, tasks: Vec<Task> }
pub struct Suite { name: String, tasks: Vec<Task> }
impl Suite {
    pub fn name(&self) -> &str { &self.name }
    pub fn tasks(&self) -> &[Task] { &self.tasks }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task { id: String, input: Value, expected: Value }
impl Task { pub fn id(&self) -> &str { &self.id } }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer { output: Value }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProxyRequest { prompt: String }
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Verdict {
    pub candidate_sha256: String, pub suite_sha256: String, pub task_id: String,
    pub passed: bool, pub status: String, pub tokens: u64, pub latency_ms: u128, pub confinement: String,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct SignedVerdict { pub verdict: Verdict, pub signature: Vec<u8> }
impl SignedVerdict {
    /// La clé attendue doit provenir d'un canal de confiance, pas du verdict.
    pub fn verify(&self, expected_key: &VerifyingKey) -> Result<()> {
        let bytes = serde_json::to_vec(&self.verdict)?;
        let sig = Signature::from_slice(&self.signature)?;
        expected_key.verify(&bytes, &sig)?;
        Ok(())
    }
}
fn digest(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn check_hash(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = std::fs::read(path).with_context(|| format!("lecture {}",path.display()))?;
    if digest(&bytes) != expected { bail!("intégrité invalide : {}", path.display()); }
    Ok(bytes)
}
pub fn load_benchmarks(axiom_path: &Path, suite_path: &Path) -> Result<Suite> {
    // Intégrité seule : le premier fichier n'est PAS exécuté par ce juge local.
    check_hash(axiom_path, AXIOM_BENCH_HASH)?;
    let suite: RawSuite = serde_json::from_slice(&check_hash(suite_path, LOCAL_SUITE_HASH)?)?;
    if suite.version != 1 || suite.tasks.is_empty() || suite.name.is_empty() { bail!("suite invalide"); }
    let mut ids = HashSet::new();
    for t in &suite.tasks { if t.id.is_empty() || !ids.insert(&t.id) || !t.input.is_object() { bail!("tâche invalide"); } }
    Ok(Suite { name: suite.name, tasks: suite.tasks })
}
#[derive(Default, Debug)]
struct ProxyStats { tokens: u64, calls: u64, denied: bool, invalid: bool }
fn proxy(mut stream: UnixStream, max: u64) -> ProxyStats {
    let mut stats = ProxyStats::default();
    // Le timeout ne garantit pas la gestion de descendants malveillants; cette démo
    // est réservée à des scripts de confiance.
    let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
    let mut reader = match stream.try_clone() { Ok(s) => BufReader::new(s), Err(_) => { stats.invalid = true; return stats; } };
    loop {
        // Limite réellement l'allocation avant le parsing, même sans saut de ligne.
        let mut line = Vec::new();
        match reader.by_ref().take(4097).read_until(b'\n', &mut line) {
            Ok(0) => break,
            Ok(_) => {},
            Err(_) => { stats.invalid = true; break; }
        }
        if line.len() > 4096 || !line.ends_with(b"\n") { stats.invalid = true; break; }
        let request: ProxyRequest = match serde_json::from_slice(&line) { Ok(v) => v, Err(_) => { stats.invalid = true; break; } };
        // Unités de démonstration : nombre de mots, PAS de vrais tokens LLM.
        let units = request.prompt.split_whitespace().count() as u64;
        if units == 0 { stats.invalid = true; break; }
        if stats.tokens.checked_add(units).map_or(true, |n| n > max) {
            stats.denied = true;
            let _ = stream.write_all(b"{\"error\":\"BUDGET_EXCEEDED\"}\n");
            break;
        }
        stats.tokens += units; stats.calls += 1;
        let response = json!({"content":"stub", "tokens":units}).to_string() + "\n";
        if stream.write_all(response.as_bytes()).is_err() { stats.invalid = true; break; }
    }
    stats
}
/// Le juge possède une clé éphémère; le consommateur garde indépendamment la clé publique.
pub struct Judge { key: SigningKey, suite: Suite }
impl Judge {
    pub fn new(suite: Suite) -> Self { let mut seed = [0u8; 32]; rand::rngs::OsRng.fill_bytes(&mut seed); Self { key: SigningKey::from_bytes(&seed), suite } }
    pub fn suite(&self) -> &Suite { &self.suite }
    pub fn public_key(&self) -> VerifyingKey { self.key.verifying_key() }
    pub fn evaluate(&self, task_index: usize, script: &Path, budget: u64, timeout: Duration) -> Result<SignedVerdict> {
        self.evaluate_mode(task_index, script, budget, timeout, false)
    }
    pub fn evaluate_confined(&self, task_index: usize, script: &Path, budget: u64, timeout: Duration) -> Result<SignedVerdict> {
        self.evaluate_mode(task_index, script, budget, timeout, true)
    }
    fn evaluate_mode(&self, task_index: usize, script: &Path, budget: u64, timeout: Duration, confined: bool) -> Result<SignedVerdict> {
        let task = self.suite.tasks.get(task_index).context("indice de tâche invalide")?;
        let source_hash = digest(&std::fs::read(script)?);
        let (parent, child_socket) = UnixStream::pair()?;
        let fd = child_socket.as_raw_fd();
        let mut cmd = Command::new("python3");
        cmd.arg(script).env_clear().env("LLM_PROXY_FD", fd.to_string())
            .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null());
        let sandbox_script = script.to_path_buf();
        unsafe { cmd.pre_exec(move || {
            if confined { return crate::arena_confinement::apply(&sandbox_script, fd); }
            let flags = libc::fcntl(fd, libc::F_GETFD);
            if flags < 0 || libc::fcntl(fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 { return Err(std::io::Error::last_os_error()); }
            Ok(())
        }); }
        let start = Instant::now();
        let mut child = cmd.spawn().context("démarrage candidat")?;
        drop(child_socket);
        let proxy_thread = thread::spawn(move || proxy(parent,budget));
        let stdout = child.stdout.take().context("stdout absent")?;
        let reader = thread::spawn(move || { let mut v = Vec::new(); let result = stdout.take(MAX_OUTPUT+1).read_to_end(&mut v); (result,v) });
        let input = serde_json::to_vec(&task.input)?;
        let write_ok = child.stdin.take().context("stdin absent")?.write_all(&input).is_ok();
        if !write_ok { let _ = child.kill(); }
        let process_status = loop {
            if let Some(s) = child.try_wait()? { break if !write_ok { "stdin_error" } else if s.success() { "ok" } else { "exit_error" }; }
            if start.elapsed() >= timeout { let _ = child.kill(); let _ = child.wait(); break "timeout"; }
            thread::sleep(Duration::from_millis(2));
        };
        let elapsed = start.elapsed().as_millis();
        let (read_result, out) = reader.join().map_err(|_| anyhow::anyhow!("stdout thread"))?;
        read_result?;
        let p = proxy_thread.join().map_err(|_| anyhow::anyhow!("proxy thread"))?;
        let status = if process_status == "timeout" { "timeout" }
            else if p.denied { "budget_exceeded" }
            else if p.invalid || p.calls == 0 { "proxy_error" }
            else if out.len() as u64 > MAX_OUTPUT { "output_limit" }
            else if process_status != "ok" { process_status }
            else if !serde_json::from_slice::<Answer>(&out).map(|a| a.output == task.expected).unwrap_or(false) { "wrong_or_invalid_output" }
            else { "ok" };
        let verdict = Verdict { candidate_sha256: source_hash, suite_sha256: LOCAL_SUITE_HASH.into(),
            task_id: task.id.clone(), passed: status == "ok", status: status.into(), tokens: p.tokens, latency_ms: elapsed,
            confinement: if confined { "landlock_seccomp_experimental" } else { "none" }.into() };
        let signature = self.key.sign(&serde_json::to_vec(&verdict)?).to_bytes().to_vec();
        Ok(SignedVerdict { verdict, signature })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn paths() -> (std::path::PathBuf,std::path::PathBuf,std::path::PathBuf) {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        (root.join("golden_benchmarks/suite.json"), root.join("arenas/2a_tournament/benchmarks/local_suite.json"),
         root.join("arenas/2a_tournament/agents_integrated/reference.py"))
    }
    #[test]
    fn signed_verdict_detects_tampering_and_wrong_key() {
        let (gold, local, script) = paths();
        let judge = Judge::new(load_benchmarks(&gold, &local).unwrap());
        let mut result = judge.evaluate(0, &script, 10, Duration::from_secs(2)).unwrap();
        assert!(result.verdict.passed);
        assert_eq!(result.verdict.tokens, 3);
        assert!(result.verify(&judge.public_key()).is_ok());
        let other = Judge::new(load_benchmarks(&gold, &local).unwrap());
        assert!(result.verify(&other.public_key()).is_err());
        result.verdict.tokens += 1;
        assert!(result.verify(&judge.public_key()).is_err());
    }
    #[test]
    fn proxy_denies_request_before_exceeding_quota() {
        let (gold, local, script) = paths();
        let judge = Judge::new(load_benchmarks(&gold, &local).unwrap());
        let result = judge.evaluate(0, &script, 2, Duration::from_secs(2)).unwrap();
        assert_eq!(result.verdict.status, "budget_exceeded");
        assert_eq!(result.verdict.tokens, 0);
        assert!(!result.verdict.passed);
        assert!(result.verify(&judge.public_key()).is_ok());
        assert!(judge.evaluate(1000, &script, 10, Duration::from_secs(2)).is_err());
    }
    #[cfg(all(target_os="linux", target_arch="x86_64"))]
    #[test]
    fn confined_candidate_cannot_read_golden_create_sockets_or_fork() {
        let (gold, local, _) = paths();
        let probe = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap()
            .join("arenas/2a_tournament/agents_integrated/confinement_probe.py");
        let judge = Judge::new(load_benchmarks(&gold, &local).unwrap());
        let v = judge.evaluate_confined(0, &probe, 10, Duration::from_secs(2)).expect("confinement non disponible : refus explicite");
        assert!(v.verdict.passed, "sonde confinée : {}", v.verdict.status);
        assert_eq!(v.verdict.tokens, 3);
        assert_eq!(v.verdict.confinement, "landlock_seccomp_experimental");
        v.verify(&judge.public_key()).unwrap();
    }
    #[cfg(all(target_os="linux", target_arch="x86_64"))]
    #[test]
    fn confinement_setup_error_fails_spawn() {
        let (parent, child_sock) = UnixStream::pair().unwrap();
        let fd = child_sock.as_raw_fd();
        let mut command = Command::new("/usr/bin/true");
        unsafe { command.pre_exec(move || crate::arena_confinement::apply(Path::new("/nonexistent-script-landlock"), fd)); }
        assert!(command.spawn().is_err(), "configuration invalide : démarrage interdit");
        drop(parent);
        drop(child_sock);
    }
    #[test]
    fn refuses_wrong_hash_and_missing_benchmarks() {
        let (gold, local, _) = paths();
        assert!(check_hash(&local, "not-the-hash").is_err());
        assert!(load_benchmarks(&gold, &local.with_extension("missing")).is_err());
    }
}

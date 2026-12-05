//! Tournoi local entre scripts de confiance. Aucun confinement ni proxy FD ici.
use anyhow::{bail, Context, Result};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

const BENCH_HASH: &str = "a94794ed57294dec2a02756f84913c0462637c233ee0aea55dabc9c683d15146";
const MAX_OUTPUT: u64 = 16 * 1024;
const TIMEOUT: Duration = Duration::from_secs(2);

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Suite { name: String, version: u32, tasks: Vec<Task> }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Task { id: String, input: Value, expected: Value }
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Answer { output: Value }
#[derive(Debug, Serialize)]
struct Observation { task: String, passed: bool, elapsed_ms: u128, status: String }
#[derive(Serialize)]
struct CandidateReport { id: String, source_sha256: String, observations: Vec<Observation>, passed: usize }
#[derive(Serialize)]
struct Report { suite: String, suite_sha256: String, note: String, candidates: Vec<CandidateReport> }

fn hash(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn load_suite(path: &Path, expected_hash: &str) -> Result<Suite> {
    let bytes = std::fs::read(path).context("lecture suite locale")?;
    if hash(&bytes) != expected_hash { bail!("intégrité de la suite locale invalide"); }
    let suite: Suite = serde_json::from_slice(&bytes)?;
    if suite.version != 1 || suite.tasks.is_empty() || suite.name.is_empty() { bail!("suite invalide"); }
    let mut ids = HashSet::new();
    for task in &suite.tasks {
        if task.id.is_empty() || !ids.insert(&task.id) || !task.input.is_object() {
            bail!("tâche invalide ou identifiant dupliqué");
        }
    }
    Ok(suite)
}
fn judge_output(bytes: &[u8], expected: &Value) -> bool {
    serde_json::from_slice::<Answer>(bytes).map(|a| a.output == *expected).unwrap_or(false)
}

/// Le timeout limite le processus direct seulement; ne protège pas contre un candidat hostile.
fn run(program: &str, args: &[&str], input: &[u8], timeout: Duration) -> Result<(Vec<u8>, u128, String)> {
    let start = Instant::now();
    let mut child = Command::new(program).args(args).stdin(Stdio::piped()).stdout(Stdio::piped())
        .stderr(Stdio::null()).spawn().context("démarrage du candidat")?;
    let stdout = child.stdout.take().context("stdout absent")?;
    let reader = thread::spawn(move || {
        let mut bytes = Vec::new();
        let result = stdout.take(MAX_OUTPUT + 1).read_to_end(&mut bytes);
        (result, bytes)
    });
    let write_result = child.stdin.take().context("stdin absent")?.write_all(input);
    if write_result.is_err() { let _ = child.kill(); }
    let status = loop {
        if let Some(status) = child.try_wait()? { break if write_result.is_err() { "stdin_error" } else if status.success() { "ok" } else { "exit_error" }; }
        if start.elapsed() >= timeout {
            let _ = child.kill(); let _ = child.wait(); break "timeout";
        }
        thread::sleep(Duration::from_millis(2));
    };
    let elapsed = start.elapsed().as_millis();
    let (read_result, bytes) = reader.join().map_err(|_| anyhow::anyhow!("lecture interrompue"))?;
    read_result?;
    let final_status = if bytes.len() as u64 > MAX_OUTPUT { "output_limit" } else { status };
    Ok((bytes, elapsed, final_status.to_string()))
}
fn evaluate(program: &str, args: &[&str], task: &Task, timeout: Duration) -> Observation {
    let input = match serde_json::to_vec(&task.input) {
        Ok(input) => input,
        Err(_) => return Observation { task: task.id.clone(), passed: false, elapsed_ms: 0, status: "input_error".into() },
    };
    match run(program, args, &input, timeout) {
        Ok((out, ms, mut status)) => {
            let passed = status == "ok" && judge_output(&out, &task.expected);
            if status == "ok" && !passed { status = "wrong_or_invalid_output".into(); }
            Observation { task: task.id.clone(), passed, elapsed_ms: ms, status }
        }
        Err(_) => Observation { task: task.id.clone(), passed: false, elapsed_ms: 0, status: "runner_error".into() },
    }
}

pub fn demo(root: &Path) -> Result<()> {
    let suite = load_suite(&root.join("2a_tournament/benchmarks/local_suite.json"), BENCH_HASH)?;
    // Ce catalogue est volontairement fermé : seuls les scripts du dépôt sont démarrés.
    let candidates = [("reference", "reference.py"), ("incomplete", "incomplete.py")];
    let mut reports = Vec::new();
    println!("=== Tournoi local réel (programmes de confiance, SANS cage) ===");
    println!("Suite locale SHA-256 {} : {} tâches", BENCH_HASH, suite.tasks.len());
    for (id, filename) in candidates {
        let script = root.join("2a_tournament/agents").join(filename);
        let bytes = std::fs::read(&script)?;
        let path = script.to_str().context("chemin non UTF-8")?;
        let observations: Vec<_> = suite.tasks.iter().map(|t| evaluate("python3", &[path], t, TIMEOUT)).collect();
        let passed = observations.iter().filter(|r| r.passed).count();
        println!("  {} : {}/{} tests", id, passed, observations.len());
        for o in &observations { println!("    {} : {} ({} ms)", o.task, o.status, o.elapsed_ms); }
        reports.push(CandidateReport { id: id.into(), source_sha256: hash(&bytes), observations, passed });
    }
    // Pas de classement par latence sur une seule exécution, ni promotion en production.
    reports.sort_by(|a,b| b.passed.cmp(&a.passed).then_with(|| a.id.cmp(&b.id)));
    let report = Report { suite: suite.name, suite_sha256: BENCH_HASH.into(),
        note: "Exécution de confiance sans cage, sans proxy FD, jetons non mesurés, aucun verdict signé ni promotion".into(), candidates: reports };
    let report_path = root.join("2a_tournament/local_report.json");
    let tmp = report_path.with_extension("tmp");
    std::fs::write(&tmp, serde_json::to_vec_pretty(&report)?)?;
    std::fs::rename(tmp, &report_path)?;
    println!("Rapport : {}", report_path.display());
    println!("Résultats non signés, pas de mesure tokens ni promotion. Ne pas exécuter de code non fiable.");
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn independent_judge_rejects_false_or_extra_data() {
        let expected = serde_json::json!(9);
        assert!(judge_output(br#"{"output":9}"#, &expected));
        assert!(!judge_output(br#"{"output":8}"#, &expected));
        assert!(!judge_output(br#"{"output":9,"status":"OK"}"#, &expected));
        assert!(!judge_output(b"bad json", &expected));
    }
    #[test] fn refuses_modified_or_missing_suite() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("2a_tournament/benchmarks/local_suite.json");
        assert!(load_suite(&path, BENCH_HASH).is_ok());
        assert!(load_suite(&path, "0000").is_err());
        assert!(load_suite(&path.with_extension("missing"), BENCH_HASH).is_err());
    }
    #[test] fn timeout_and_exit_are_failures() {
        let task = Task { id:"x".into(), input: serde_json::json!({}), expected: serde_json::json!(0) };
        let timeout = evaluate("python3", &["-c", "import time; time.sleep(5)"], &task, Duration::from_millis(100));
        assert_eq!(timeout.status, "timeout"); assert!(!timeout.passed);
        let exit = evaluate("python3", &["-c", "import sys;sys.exit(1)"], &task, Duration::from_secs(2));
        assert_eq!(exit.status, "exit_error"); assert!(!exit.passed);
    }
    #[test] fn output_limit_rejects_excessive_output() {
        let task = Task { id:"limit".into(), input: serde_json::json!({}), expected: serde_json::json!(0) };
        let result = evaluate("python3", &["-c", "print('x' * 20000)"], &task, Duration::from_secs(2));
        assert_eq!(result.status, "output_limit");
        assert!(!result.passed);
    }
    #[test] fn actual_candidate_is_judged_against_each_expected_value() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let suite = load_suite(&root.join("2a_tournament/benchmarks/local_suite.json"), BENCH_HASH).unwrap();
        for (file, expected) in [("reference.py", 5), ("incomplete.py", 4)] {
            let path = root.join("2a_tournament/agents").join(file);
            let args = [path.to_str().unwrap()];
            let n = suite.tasks.iter().filter(|t| evaluate("python3", &args, t, Duration::from_secs(2)).passed).count();
            assert_eq!(n, expected, "{file}");
        }
    }
}

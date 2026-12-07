//! Spéciation locale : mutations figées, worktrees Git temporaires et juge confiné.
//! Les seuls scripts lancés sont dérivés d'un fichier de confiance épinglé par hash.
use anyhow::{bail, Context, Result};
use axiom::arena_judge::{load_benchmarks, Judge, SignedVerdict};
use kernel::arena_scheduler::Scheduler;
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::fs::{self, DirBuilder};
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MOTHER_HASH: &str = "694d419be3b8d773756088e77334614e4e9afbc4fc351cb0902d8aa10f7ea3e3";
const ARENA: &str = "2B_Speciation";
const TASK_QUOTA: u64 = 10;
struct Lab(PathBuf);
impl Lab {
    fn new() -> Result<Self> {
        let nanos = SystemTime::now().duration_since(UNIX_EPOCH)?.as_nanos();
        for i in 0..32 {
            let p = std::env::temp_dir().join(format!("agentic-speciation-{}-{nanos}-{i}", std::process::id()));
            match DirBuilder::new().mode(0o700).create(&p) {
                Ok(()) => return Ok(Self(p)),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e.into()),
            }
        }
        bail!("impossible de créer un laboratoire temporaire privé")
    }
}
impl Drop for Lab { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }
fn sha(bytes: &[u8]) -> String { format!("{:x}", Sha256::digest(bytes)) }
fn git(home: &Path, cwd: Option<&Path>, args: &[&str]) -> Result<String> {
    let mut cmd = Command::new("git");
    cmd.env_clear().env("PATH", "/usr/bin:/bin").env("HOME", home)
        .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_AUTHOR_NAME", "Arena Lab").env("GIT_AUTHOR_EMAIL", "lab@localhost")
        .env("GIT_COMMITTER_NAME", "Arena Lab").env("GIT_COMMITTER_EMAIL", "lab@localhost")
        .args(["-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false"]);
    if let Some(cwd) = cwd { cmd.arg("-C").arg(cwd); }
    let out = cmd.args(args).output().context("exécution git")?;
    if !out.status.success() { bail!("git {:?} : {}", args, String::from_utf8_lossy(&out.stderr).trim()); }
    Ok(String::from_utf8(out.stdout)?.trim().to_owned())
}
fn replace_once(source: &str, from: &str, to: &str) -> Result<String> {
    if source.matches(from).count() != 1 { bail!("mutation ambiguë ou introuvable"); }
    Ok(source.replacen(from, to, 1))
}
#[derive(Serialize)]
struct CandidateResult {
    branch: String, hypothesis: String, commit: String, source_sha256: String,
    passed: usize, total: usize, decision: String, verdicts: Vec<SignedVerdict>,
}
#[derive(Serialize)]
struct Report {
    mode: String, suite: String, public_key: Vec<u8>, initial_budget: u64,
    remaining_budget: u64, bundle_sha256: String, candidates: Vec<CandidateResult>,
}
/// Une éligibilité locale exige 100 % de réussite et une amélioration >10 %.
/// Ce n'est ni une fitness complète ni une promotion en production.
fn decision(parent: usize, child: usize, total: usize) -> &'static str {
    if total > 0 && parent <= total && child == total && (child as u128)*10 > (parent as u128)*11 {
        "ELIGIBLE_DEMO_UNIQUEMENT"
    } else { "REJETE" }
}
fn evaluate(judge: &Judge, scheduler: &mut Scheduler, script: &Path, branch: &str,
    hypothesis: &str, commit: String) -> Result<CandidateResult> {
    let expected_key = judge.public_key();
    let mut verdicts = Vec::new();
    let source_hash = sha(&fs::read(script)?);
    for (index, task) in judge.suite().tasks().iter().enumerate() {
        if !scheduler.charge(ARENA, TASK_QUOTA) { bail!("budget 2B insuffisant ; aucun classement publié"); }
        let v = judge.evaluate_confined(index, script, TASK_QUOTA, Duration::from_secs(2))?;
        v.verify(&expected_key).context("verdict non vérifié")?;
        if v.verdict.candidate_sha256 != source_hash { bail!("source modifiée pendant l'évaluation"); }
        if v.verdict.confinement != "landlock_seccomp_experimental" { bail!("confinement absent"); }
        let unused = TASK_QUOTA.checked_sub(v.verdict.tokens).context("quota dépassé")?;
        if !scheduler.refund(ARENA, unused) { bail!("comptabilité 2B invalide"); }
        println!("  {} / {} : {} ({} unités)", branch, task.id(), v.verdict.status, v.verdict.tokens);
        verdicts.push(v);
    }
    let passed = verdicts.iter().filter(|v| v.verdict.passed).count();
    Ok(CandidateResult { branch: branch.into(), hypothesis: hypothesis.into(), commit, source_sha256: source_hash,
        passed, total: verdicts.len(), decision: "REFERENCE".into(), verdicts })
}
pub fn run(root: &Path, output_dir: &Path) -> Result<()> {
    let project = root.parent().context("racine projet absente")?;
    let original = fs::read(root.join("2a_tournament/agents_integrated/incomplete.py"))?;
    if sha(&original) != MOTHER_HASH { bail!("source mère modifiée : expérience de confiance refusée"); }
    let source = String::from_utf8(original)?;
    let suite = load_benchmarks(&project.join("golden_benchmarks/suite.json"),
        &root.join("2a_tournament/benchmarks/local_suite.json"))?;
    let judge = Judge::new(suite);
    let mut scheduler = Scheduler::new(1000);
    let budget = scheduler.remaining(ARENA).context("arène 2B absente")?;
    let lab = Lab::new()?;
    let repo = lab.0.join("mother");
    fs::create_dir(&repo)?;
    git(&lab.0, Some(&repo), &["init", "-q", "-b", "main"])?;
    fs::write(repo.join("agent.py"), &source)?;
    git(&lab.0, Some(&repo), &["add", "--", "agent.py"])?;
    git(&lab.0, Some(&repo), &["commit", "-q", "--no-gpg-sign", "-m", "Espece mere"])?;
    let mother_commit = git(&lab.0, Some(&repo), &["rev-parse", "HEAD"])?;
    println!("=== Spéciation réelle locale : Git + juge confiné expérimental ===");
    println!("Laboratoire temporaire, pas de modification du projet ni de promotion réelle.");
    let mother = evaluate(&judge, &mut scheduler, &repo.join("agent.py"), "main", "mère", mother_commit)?;
    let parent_passed = mother.passed;
    let mut results = vec![mother];
    let mutations = [
        ("spec/fix-tri", "réparer le tri", "result = task[\"numbers\"]  # défaut intentionnel", "result = sorted(task[\"numbers\"])"),
        ("spec/regression-somme", "ajouter une erreur de somme", "result = sum(task[\"numbers\"])", "result = sum(task[\"numbers\"]) + 1"),
    ];
    for (i, (branch, hypothesis, from, to)) in mutations.iter().enumerate() {
        let worktree = lab.0.join(format!("clone-{i}"));
        let path = worktree.to_str().context("chemin Git non UTF-8")?;
        git(&lab.0, Some(&repo), &["worktree", "add", "-q", "-b", branch, path, "main"])?;
        let modified = replace_once(&source, from, to)?;
        fs::write(worktree.join("agent.py"), modified)?;
        git(&lab.0, Some(&worktree), &["add", "--", "agent.py"])?;
        git(&lab.0, Some(&worktree), &["commit", "-q", "--no-gpg-sign", "-m", hypothesis])?;
        let commit = git(&lab.0, Some(&worktree), &["rev-parse", "HEAD"])?;
        let mut child = evaluate(&judge, &mut scheduler, &worktree.join("agent.py"), branch, hypothesis, commit)?;
        child.decision = decision(parent_passed, child.passed, child.total).into();
        println!("  => {} : {}/{} ; {}", branch, child.passed, child.total, child.decision);
        results.push(child);
    }
    fs::create_dir_all(output_dir)?;
    // Le bundle persiste le mini-dépôt malgré la suppression des worktrees temporaires.
    let bundle_tmp = lab.0.join("speciation.bundle");
    git(&lab.0, Some(&repo), &["bundle", "create", bundle_tmp.to_str().context("chemin bundle")?, "--all"])?;
    let bundle = fs::read(&bundle_tmp)?;
    let report = Report { mode: "expérience locale, confinement expérimental, aucune promotion".into(),
        suite: judge.suite().name().into(), public_key: judge.public_key().to_bytes().to_vec(), initial_budget: budget,
        remaining_budget: scheduler.remaining(ARENA).context("arène 2B absente")?, bundle_sha256: sha(&bundle), candidates: results };
    let out_bundle = output_dir.join("speciation.bundle");
    let out_report = output_dir.join("speciation_report.json");
    let tmp_bundle = output_dir.join("speciation.bundle.tmp");
    let tmp_report = output_dir.join("speciation_report.json.tmp");
    fs::write(&tmp_bundle, &bundle)?; fs::write(&tmp_report, serde_json::to_vec_pretty(&report)?)?;
    fs::rename(&tmp_bundle, &out_bundle)?; fs::rename(&tmp_report, &out_report)?;
    scheduler.report();
    println!("Bundle Git : {}\nRapport : {}", out_bundle.display(), out_report.display());
    println!("La clé publique est éphémère ; le rapport et le bundle ne sont pas authentifiés globalement.");
    Ok(())
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn mutation_is_single_and_decision_requires_full_gate() {
        assert_eq!(replace_once("one two", "one", "three").unwrap(), "three two");
        assert!(replace_once("one one", "one", "x").is_err());
        assert!(replace_once("absent", "one", "x").is_err());
        assert_eq!(decision(4, 5, 5), "ELIGIBLE_DEMO_UNIQUEMENT");
        assert_eq!(decision(4, 4, 5), "REJETE");
        assert_eq!(decision(5, 5, 5), "REJETE");
        assert_eq!(decision(0, 0, 0), "REJETE");
    }
    #[cfg(all(target_os="linux", target_arch="x86_64"))]
    #[test] fn worktree_experiment_end_to_end() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let lab = Lab::new().unwrap();
        run(root, &lab.0).unwrap();
        let report: serde_json::Value = serde_json::from_slice(&fs::read(lab.0.join("speciation_report.json")).unwrap()).unwrap();
        assert_eq!(report["candidates"][0]["passed"], 4);
        assert_eq!(report["candidates"][1]["passed"], 5);
        assert_eq!(report["candidates"][1]["decision"], "ELIGIBLE_DEMO_UNIQUEMENT");
        assert_eq!(report["candidates"][2]["passed"], 2);
        assert_eq!(report["candidates"][2]["decision"], "REJETE");
        assert_eq!(report["remaining_budget"], 305);
        assert_eq!(report["bundle_sha256"], sha(&fs::read(lab.0.join("speciation.bundle")).unwrap()));
        let bundle = lab.0.join("speciation.bundle");
        let contents = git(&lab.0, None, &["bundle", "list-heads", bundle.to_str().unwrap()]).unwrap();
        assert!(contents.contains("refs/heads/main"));
        assert!(contents.contains("refs/heads/spec/fix-tri"));
        assert!(contents.contains("refs/heads/spec/regression-somme"));
    }
}

//! Narrow mutation policy and an isolated Git lineage. Never edits the source genome.
use crate::{evaluator::CandidateResult, runtime::Result};
use std::{fs, path::{Path, PathBuf}, process::Command};

pub fn improves(parent: &CandidateResult, child: &CandidateResult) -> bool {
    match (&parent.measurement, &child.measurement) {
        (Some(p), Some(c)) if parent.eligible && child.eligible =>
            p.topology_sha256.is_some() && c.topology_sha256.is_some()
                && p.total == c.total && c.score == c.total && p.score == p.total
                && c.usage.mock_units < p.usage.mock_units,
        _ => false,
    }
}
pub struct Lineage { pub path: PathBuf, pub mother_commit: String, pub child_commit: String }
impl Lineage {
    fn git_at(path: &Path, args: &[&str]) -> Result<Vec<u8>> {
        // No network commands, no inherited Git config, templates, hooks or signing.
        // Only a fresh local repository with topology.json is ever operated on.
        let output = Command::new("/usr/bin/git").current_dir(path).env_clear()
            .env("PATH", "/usr/bin:/bin").env("LANG", "C").env("HOME", path)
            .env("GIT_CONFIG_NOSYSTEM", "1").env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args(["-c", "user.name=Agentic OS Local", "-c", "user.email=local@agentic.invalid",
                "-c", "core.hooksPath=/dev/null", "-c", "commit.gpgsign=false", "-c", "tag.gpgsign=false"])
            .args(args).output()?;
        if !output.status.success() {
            return Err(format!("GIT_FAILED: {}", String::from_utf8_lossy(&output.stderr)).into());
        }
        Ok(output.stdout)
    }
    pub fn create(path: PathBuf, mother: &[u8], child: &[u8]) -> Result<Self> {
        fs::create_dir(&path)?;
        Self::git_at(&path, &["init", "-q", "--template=", "-b", "champion"])?;
        fs::write(path.join("topology.json"), mother)?;
        Self::git_at(&path, &["add", "--", "topology.json"])?;
        Self::git_at(&path, &["commit", "-q", "-m", "mother: declarative starting genome"])?;
        let mother_commit = String::from_utf8(Self::git_at(&path, &["rev-parse", "HEAD"])?)?.trim().to_owned();
        Self::git_at(&path, &["branch", "species/mother"])?;
        Self::git_at(&path, &["checkout", "-q", "-b", "species/candidate-001"])?;
        fs::write(path.join("topology.json"), child)?;
        Self::git_at(&path, &["add", "--", "topology.json"])?;
        Self::git_at(&path, &["commit", "-q", "--allow-empty", "-m", "candidate: bounded topology proposal"])?;
        let child_commit = String::from_utf8(Self::git_at(&path, &["rev-parse", "HEAD"])?)?.trim().to_owned();
        Self::git_at(&path, &["checkout", "-q", "champion"])?;
        let lineage = Self { path, mother_commit, child_commit };
        lineage.check_scope()?;
        Ok(lineage)
    }
    pub fn check_scope(&self) -> Result<()> {
        let names = Self::git_at(&self.path, &["diff", "--name-only", "species/mother", "species/candidate-001"])?;
        if String::from_utf8(names)?.lines().any(|s| s != "topology.json") { return Err("MUTATION_SCOPE_VIOLATION".into()); }
        Ok(())
    }
    pub fn candidate_bytes(&self) -> Result<Vec<u8>> {
        Self::git_at(&self.path, &["show", "species/candidate-001:topology.json"])
    }
    pub fn accept(&self) -> Result<()> {
        self.check_scope()?;
        if self.champion_commit()? != self.mother_commit { return Err("STALE_LINEAGE_HEAD".into()); }
        Self::git_at(&self.path, &["merge", "-q", "--ff-only", "species/candidate-001"])?;
        Ok(())
    }
    pub fn champion_commit(&self) -> Result<String> {
        Ok(String::from_utf8(Self::git_at(&self.path, &["rev-parse", "champion"])?)?.trim().to_owned())
    }
    pub fn champion_bytes(&self) -> Result<Vec<u8>> {
        Self::git_at(&self.path, &["show", "champion:topology.json"])
    }
    pub fn bundle(&self, destination: &Path) -> Result<()> {
        let path = destination.to_str().ok_or("BUNDLE_PATH")?;
        Self::git_at(&self.path, &["bundle", "create", path, "--all"])?;
        Self::git_at(&self.path, &["bundle", "verify", path])?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{evaluator::{Measurement, Usage}, Strategy};
    fn result(units: u64, passed: bool) -> CandidateResult {
        CandidateResult::measured(Measurement {
            schema: "axiom.verdict.v1".into(), provider: "deterministic_mock".into(), mode: "normal".into(), chaos: "clean".into(), blue_policy: "strict".into(),
            strategy: Strategy::Topology, epoch_id: "t".into(), topology_sha256: Some("hash".into()),
            passed, score: if passed { 3 } else { 0 }, total: 3,
            usage: Usage { calls: 3, mock_units: units, error: None }, budget_mock_units: 64, max_calls: 8,
            timeout_ms: 3000, elapsed_ms: 10, exit_code: Some(0), kill_reason: None,
            agent_sha256: "a".into(), axiom_sha256: "b".into(), golden_sha256: "c".into(),
            landlock_abi: 2, isolation: "test".into() }, "e".into())
    }
    #[test] fn only_strict_improvement_on_passing_baseline() {
        assert!(improves(&result(22,true), &result(11,true)));
        assert!(!improves(&result(22,true), &result(22,true)));
        assert!(!improves(&result(22,true), &result(23,true)));
        assert!(!improves(&result(22,false), &result(11,true)));
        assert!(!improves(&result(22,true), &result(11,false)));
    }
}

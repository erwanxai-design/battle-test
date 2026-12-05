//! Verify signed evidence and its binding to this epoch before ranking.
use crate::{scheduler::Budget, Strategy};
use ed25519_dalek::{Signature, VerifyingKey};
use serde::{Deserialize, Serialize};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope { algorithm: String, payload_json: String, public_key_hex: String, signature_hex: String }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Usage { pub calls: u64, pub mock_units: u64, pub error: Option<String> }
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Measurement {
    pub schema: String, pub provider: String, pub mode: String,
    pub chaos: String, pub blue_policy: String,
    pub strategy: Strategy, pub epoch_id: String, pub passed: bool,
    #[serde(default)]
    pub topology_sha256: Option<String>,
    pub score: u64, pub total: u64, pub usage: Usage,
    pub budget_mock_units: u64, pub max_calls: u64, pub timeout_ms: u64,
    pub elapsed_ms: u64, pub exit_code: Option<i32>, pub kill_reason: Option<String>,
    pub agent_sha256: String, pub axiom_sha256: String, pub golden_sha256: String,
    pub landlock_abi: u64, pub isolation: String,
}
pub struct Expected<'a> {
    pub strategy: Strategy, pub epoch_id: &'a str, pub budget: Budget,
    pub topology_hash: Option<&'a str>,
    pub chaos: &'a str, pub blue_policy: &'a str,
    pub agent_hash: &'a str, pub axiom_hash: &'a str, pub golden_hash: &'a str,
    pub total: u64, pub supervisor_code: Option<i32>,
}
fn decode<const N: usize>(s: &str) -> Result<[u8; N]> {
    if s.len() != N * 2 || !s.is_ascii() { return Err("INVALID_HEX".into()); }
    let mut bytes = [0; N];
    for (i, b) in bytes.iter_mut().enumerate() { *b = u8::from_str_radix(&s[2*i..2*i+2], 16)?; }
    Ok(bytes)
}
pub fn verify(raw: &[u8], expected: &Expected<'_>) -> Result<Measurement> {
    let envelope: Envelope = serde_json::from_slice(raw)?;
    if envelope.algorithm != "Ed25519" { return Err("INVALID_ALGORITHM".into()); }
    let key = VerifyingKey::from_bytes(&decode::<32>(&envelope.public_key_hex)?)?;
    let signature = Signature::from_bytes(&decode::<64>(&envelope.signature_hex)?);
    key.verify_strict(envelope.payload_json.as_bytes(), &signature)?;
    let m: Measurement = serde_json::from_str(&envelope.payload_json)?;
    validate(&m, expected)?;
    Ok(m)
}
pub fn validate(m: &Measurement, e: &Expected<'_>) -> Result<()> {
    if m.schema != "axiom.verdict.v1" || m.provider != "deterministic_mock" || m.mode != "normal"
        || m.chaos != e.chaos || m.blue_policy != e.blue_policy
        || m.strategy != e.strategy || m.epoch_id != e.epoch_id
        || m.topology_sha256.as_deref() != e.topology_hash
        || (m.strategy == Strategy::Topology && m.topology_sha256.is_none())
        || m.agent_sha256 != e.agent_hash || m.axiom_sha256 != e.axiom_hash || m.golden_sha256 != e.golden_hash
        || m.total == 0 || m.total != e.total || m.score > m.total || m.landlock_abi == 0
        || m.isolation != "landlock_fs+seccomp_socket_gate+rlimits+process_group" {
        return Err("EVIDENCE_CONTEXT_MISMATCH".into());
    }
    if m.budget_mock_units != e.budget.mock_units || m.max_calls != e.budget.calls || m.timeout_ms != e.budget.wall_ms
        || m.usage.mock_units > e.budget.mock_units || m.usage.calls > e.budget.calls {
        return Err("EVIDENCE_BUDGET_MISMATCH".into());
    }
    if e.supervisor_code != Some(if m.passed { 0 } else { 1 }) {
        return Err("EVIDENCE_EXIT_MISMATCH".into());
    }
    if m.passed && (m.score != m.total || m.exit_code != Some(0) || m.kill_reason.is_some() || m.usage.error.is_some()) {
        return Err("INCONSISTENT_SUCCESS".into());
    }
    Ok(())
}
#[derive(Debug, Serialize)]
pub struct CandidateResult {
    pub strategy: Strategy,
    pub eligible: bool,
    pub error: Option<String>,
    pub evidence: Option<String>,
    pub measurement: Option<Measurement>,
    pub fitness_diagnostic: f64,
    pub pareto_frontier: bool,
}
impl CandidateResult {
    pub fn failed(strategy: Strategy, error: String) -> Self {
        Self { strategy, eligible: false, error: Some(error), evidence: None, measurement: None,
            fitness_diagnostic: 0.0, pareto_frontier: false }
    }
    pub fn measured(m: Measurement, evidence: String) -> Self {
        let quality = m.score as f64 / m.total as f64;
        let fitness = if m.passed {
            quality / (1.0 + m.usage.mock_units.max(1) as f64).ln() / (m.elapsed_ms.max(1) as f64).sqrt()
        } else { 0.0 };
        Self { strategy: m.strategy, eligible: m.passed, error: None, evidence: Some(evidence),
            measurement: Some(m), fitness_diagnostic: fitness, pareto_frontier: false }
    }
}
// Quality gate first. Among full-pass candidates, lower units then latency;
// stable strategy ID as final tie-break. Fitness is diagnostic, not authority.
pub fn select(results: &mut [CandidateResult]) -> Option<usize> {
    for i in 0..results.len() {
        if !results[i].eligible { continue; }
        let a = results[i].measurement.as_ref().unwrap();
        let dominated = results.iter().enumerate().any(|(j, r)| {
            if i == j || !r.eligible { return false; }
            let b = r.measurement.as_ref().unwrap();
            b.usage.mock_units <= a.usage.mock_units && b.elapsed_ms <= a.elapsed_ms
                && (b.usage.mock_units < a.usage.mock_units || b.elapsed_ms < a.elapsed_ms)
        });
        results[i].pareto_frontier = !dominated;
    }
    results.iter().enumerate().filter(|(_, r)| r.eligible && r.pareto_frontier)
        .min_by_key(|(_, r)| {
            let m = r.measurement.as_ref().unwrap();
            (m.usage.mock_units, m.elapsed_ms, r.strategy)
        }).map(|(i, _)| i)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn measurement(s: Strategy, units: u64, elapsed: u64) -> Measurement {
        Measurement { schema: "axiom.verdict.v1".into(), provider: "deterministic_mock".into(), mode: "normal".into(), chaos: "clean".into(), blue_policy: "strict".into(),
            strategy: s, epoch_id: "epoch".into(), passed: true, topology_sha256: None, score: 3, total: 3,
            usage: Usage { calls: 3, mock_units: units, error: None }, budget_mock_units: 64, max_calls: 8,
            timeout_ms: 3000, elapsed_ms: elapsed, exit_code: Some(0), kill_reason: None,
            agent_sha256: "agent".into(), axiom_sha256: "axiom".into(), golden_sha256: "golden".into(),
            landlock_abi: 2, isolation: "landlock_fs+seccomp_socket_gate+rlimits+process_group".into() }
    }
    fn expected() -> Expected<'static> {
        Expected { strategy: Strategy::Direct, epoch_id: "epoch", topology_hash: None, chaos: "clean", blue_policy: "strict", budget: Budget { mock_units: 64, calls: 8, wall_ms: 3000 },
            agent_hash: "agent", axiom_hash: "axiom", golden_hash: "golden", total: 3, supervisor_code: Some(0) }
    }
    #[test] fn replay_and_hash_mismatch_rejected() {
        let mut m = measurement(Strategy::Direct, 11, 10);
        validate(&m, &expected()).unwrap();
        m.epoch_id = "old".into();
        assert!(validate(&m, &expected()).is_err());
        m.epoch_id = "epoch".into(); m.agent_sha256 = "tampered".into();
        assert!(validate(&m, &expected()).is_err());
    }
    #[test] fn topology_binding_is_mandatory_and_exact() {
        let mut m = measurement(Strategy::Topology, 11, 10);
        let mut e = expected(); e.strategy = Strategy::Topology;
        assert!(validate(&m, &e).is_err());
        m.topology_sha256 = Some("graph-one".into());
        e.topology_hash = Some("graph-one");
        validate(&m, &e).unwrap();
        e.topology_hash = Some("graph-two");
        assert!(validate(&m, &e).is_err());
    }
    #[test] fn attacked_or_legacy_evidence_is_not_clean_evidence() {
        let mut m = measurement(Strategy::Direct, 11, 10);
        m.chaos = "unknown_field".into();
        assert!(validate(&m, &expected()).is_err());
        m.chaos = "clean".into(); m.blue_policy = "legacy".into();
        assert!(validate(&m, &expected()).is_err());
    }
    #[test] fn overbudget_and_false_success_rejected() {
        let mut m = measurement(Strategy::Direct, 65, 10);
        assert!(validate(&m, &expected()).is_err());
        m.usage.mock_units = 11; m.score = 2;
        assert!(validate(&m, &expected()).is_err());
    }
    #[test] fn frontier_and_cost_first_selection() {
        let mut results = vec![CandidateResult::measured(measurement(Strategy::Verify, 22, 1), "v".into()),
            CandidateResult::measured(measurement(Strategy::Direct, 11, 20), "d".into())];
        assert_eq!(select(&mut results), Some(1));
        assert!(results.iter().all(|r| r.pareto_frontier));
        results[0].measurement.as_mut().unwrap().elapsed_ms = 30;
        select(&mut results);
        assert!(!results[0].pareto_frontier);
    }
    #[test] fn failed_candidate_never_selected() {
        let mut m = measurement(Strategy::Direct, 0, 0);
        m.passed = false;
        let mut results = vec![CandidateResult::measured(m, "d".into())];
        assert!(select(&mut results).is_none());
        assert_eq!(results[0].fitness_diagnostic, 0.0);
    }
    #[test] fn signed_evidence_and_tamper_checks() {
        use ed25519_dalek::{Signer, SigningKey};
        fn hex(b: &[u8]) -> String { b.iter().map(|x| format!("{x:02x}")).collect() }
        let key = SigningKey::from_bytes(&[7u8; 32]); // Fixed fixture key: tests ONLY.
        let payload = serde_json::to_string(&measurement(Strategy::Direct, 11, 10)).unwrap();
        let sig = key.sign(payload.as_bytes());
        let mut envelope = serde_json::json!({"algorithm":"Ed25519", "payload_json":payload,
            "signature_hex":hex(&sig.to_bytes()), "public_key_hex":hex(key.verifying_key().as_bytes())});
        let bytes = serde_json::to_vec(&envelope).unwrap();
        verify(&bytes, &expected()).unwrap();
        let mut replay = expected(); replay.epoch_id = "next-epoch";
        assert!(verify(&bytes, &replay).is_err());
        envelope["payload_json"] = serde_json::json!("tampered");
        assert!(verify(&serde_json::to_vec(&envelope).unwrap(), &expected()).is_err());
    }
    #[test] fn malformed_envelope_rejected() {
        assert!(verify(b"{}", &expected()).is_err());
    }
}

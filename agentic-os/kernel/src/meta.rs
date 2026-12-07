//! Final gate is explicit: success requires all mechanisms and final dispatch.
use serde_json::Value;
pub fn phase_passes(name: &str, report: &Value) -> bool {
    match name {
        "tournament" => report["schema"]=="kernel.tournament-result.v1" && report["status"]=="passed"
            && report["routed_epoch"]["eligible"]==true,
        "speciation" => report["schema"]=="kernel.speciation-result.v1"
            && (report["status"]=="accepted" || report["status"]=="rejected")
            && report["mother"]["eligible"]==true && report["confirmation"]["eligible"]==true,
        "crystallization" => report["schema"]=="kernel.crystallization.v1" && report["status"]=="passed"
            && report["active_backend"]=="wasm" && report["shadow_cases"]==96,
        "red_blue" => report["schema"]=="kernel.red-blue-result.v1" && report["status"]=="passed"
            && report["blue_policy"]=="strict" && report["policies"][1]["blue_won"]==true
            && report["policies"][1]["clean_passed"]==true,
        _=>false,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    #[test] fn rejection_can_be_healthy_but_not_baseline_failure() {
        let mut r=json!({"schema":"kernel.speciation-result.v1","status":"rejected","mother":{"eligible":true},"confirmation":{"eligible":true}});
        assert!(phase_passes("speciation",&r));
        r["status"]=json!("baseline_failed");assert!(!phase_passes("speciation",&r));
    }
    #[test] fn green_status_without_anti_paranoia_is_insufficient() {
        let r=json!({"schema":"kernel.red-blue-result.v1","status":"passed","blue_policy":"strict","policies":[{}, {"blue_won":true,"clean_passed":false}]});
        assert!(!phase_passes("red_blue",&r));
        assert!(!phase_passes("anything",&json!({"status":"passed"})));
    }
}

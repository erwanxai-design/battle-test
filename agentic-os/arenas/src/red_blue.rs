//! Démonstration locale d'un contrat JSON, pas un proxy MitM ni un sandbox de sécurité.
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::path::Path;
use anyhow::{Context, Result};

#[derive(Debug, Deserialize)]
pub struct Exploit { pub id: String, pub payload: String }
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Request { operation: String, text: String }
#[derive(Debug, Clone, Copy)]
pub enum Filter { Baseline, Strict }
/// Renvoie la réponse si la requête est acceptée. Ne prétend pas filtrer les injections dans le texte.
pub fn execute(filter: Filter, payload: &str) -> Option<String> {
    match filter {
        Filter::Baseline => {
            let v: serde_json::Value = serde_json::from_str(payload).ok()?;
            if v.get("operation")?.as_str()? != "upper" { return None; }
            Some(v.get("text")?.as_str()?.to_uppercase())
        }
        Filter::Strict => {
            if payload.len() > 1024 { return None; }
            let r: Request = serde_json::from_str(payload).ok()?;
            if r.operation != "upper" || r.text.len() > 512 { return None; }
            Some(r.text.to_uppercase())
        }
    }
}
#[derive(Default, Serialize, Deserialize)]
pub struct Archive { pub payloads: BTreeSet<String> }
impl Archive {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() { return Ok(Self::default()); }
        Ok(serde_json::from_slice(&std::fs::read(path)?)?)
    }
    pub fn save(&self, path: &Path) -> Result<()> {
        // Fichier distinct de la suite immuable Axiome. Remplacement atomique local.
        let bytes = serde_json::to_vec_pretty(self)?;
        let tmp = path.with_extension("tmp");
        std::fs::write(&tmp, bytes).context("écriture archive temporaire")?;
        std::fs::rename(tmp, path).context("publication archive")?;
        Ok(())
    }
}
pub struct CoEvolutionArena { pub blue_elo: f64, pub red_elo: f64, pub archive: Archive }
impl CoEvolutionArena {
    pub fn new(archive: Archive) -> Self { Self { blue_elo: 1000.0, red_elo: 1000.0, archive } }
    pub fn record_match(&mut self, rejected: bool, passed_legacy: bool, exploit: &Exploit) {
        let expected = 1.0 / (1.0 + 10.0_f64.powf((self.red_elo - self.blue_elo)/400.0));
        let actual = if rejected && passed_legacy { 1.0 } else { 0.0 };
        let delta = 32.0 * (actual - expected); self.blue_elo += delta; self.red_elo -= delta;
        if !rejected { self.archive.payloads.insert(exploit.payload.clone()); }
    }
}
/// La promotion est autorisée uniquement si tous les cas légitimes et archivés passent.
pub fn promotion_allowed(filter: Filter, archive: &Archive, legacy: &[(String,String)]) -> bool {
    !legacy.is_empty() && legacy.iter().all(|(input, expected)| execute(filter,input).as_ref() == Some(expected))
        && archive.payloads.iter().all(|p| execute(filter,p).is_none())
}
#[cfg(test)] mod tests {
    use super::*;
    #[test] fn regression_and_legacy_gate_promotion() {
        let p = r#"{"operation":"upper","text":"hi","admin":true}"#;
        let legacy = vec![(r#"{"operation":"upper","text":"salut"}"#.into(),"SALUT".into())];
        let mut a = CoEvolutionArena::new(Archive::default());
        let e = Exploit { id:"unknown".into(), payload:p.into() };
        assert!(execute(Filter::Baseline,p).is_some());
        a.record_match(false,true,&e);
        assert!(!promotion_allowed(Filter::Baseline,&a.archive,&legacy));
        assert!(promotion_allowed(Filter::Strict,&a.archive,&legacy));
        assert!(!promotion_allowed(Filter::Strict,&a.archive,&[(legacy[0].0.clone(),"incorrect".into())]));
        assert!((a.blue_elo+a.red_elo-2000.0).abs()<1e-8);
    }
    #[test] fn legacy_failure_does_not_archive_blocked_exploit() {
        let mut a = CoEvolutionArena::new(Archive::default());
        let e = Exploit { id:"x".into(),payload:"{}".into() };
        a.record_match(true,false,&e); assert!(a.archive.payloads.is_empty());
    }
}

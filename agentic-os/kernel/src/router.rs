//! Atomic immutable snapshots; serialized writers with generation checks.
use crate::Strategy;
use arc_swap::ArcSwapOption;
use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Route { pub strategy: Strategy, pub generation: u64, pub evidence: String }
pub struct Router { active: ArcSwapOption<Route>, writer: Mutex<u64> }
impl Default for Router {
    fn default() -> Self { Self { active: ArcSwapOption::empty(), writer: Mutex::new(0) } }
}
impl Router {
    pub fn snapshot(&self) -> Option<Arc<Route>> { self.active.load_full() }
    pub fn promote(&self, strategy: Strategy, evidence: String, eligible: bool, expected_generation: u64) -> Result<Arc<Route>, &'static str> {
        if !eligible || evidence.is_empty() { return Err("INELIGIBLE_PROMOTION"); }
        let mut counter = self.writer.lock().map_err(|_| "ROUTER_POISONED")?;
        let generation = *counter;
        if generation != expected_generation { return Err("STALE_GENERATION"); }
        let next = generation.checked_add(1).ok_or("GENERATION_OVERFLOW")?;
        let route = Arc::new(Route { strategy, generation: next, evidence });
        self.active.store(Some(route.clone()));
        *counter = next;
        Ok(route)
    }
    pub fn withdraw(&self, expected_generation: u64) -> Result<(), &'static str> {
        let mut counter = self.writer.lock().map_err(|_| "ROUTER_POISONED")?;
        if *counter != expected_generation { return Err("STALE_GENERATION"); }
        let next = counter.checked_add(1).ok_or("GENERATION_OVERFLOW")?;
        self.active.store(None);
        *counter = next;
        Ok(())
    }

}

#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn rejects_invalid_and_stale_promotions() {
        let r = Router::default();
        assert!(r.promote(Strategy::Verify, "e".into(), false, 0).is_err());
        assert!(r.snapshot().is_none());
        r.promote(Strategy::Direct, "a".into(), true, 0).unwrap();
        assert!(r.promote(Strategy::Verify, "b".into(), true, 0).is_err());
        assert_eq!(r.snapshot().unwrap().strategy, Strategy::Direct);
    }
    #[test] fn withdrawal_invalidates_old_generation() {
        let r = Router::default();
        r.promote(Strategy::Direct, "a".into(), true, 0).unwrap();
        r.withdraw(1).unwrap();
        assert!(r.snapshot().is_none());
        assert!(r.promote(Strategy::Verify, "b".into(), true, 0).is_err());
        assert_eq!(r.promote(Strategy::Verify, "b".into(), true, 2).unwrap().generation, 3);
    }
    #[test] fn snapshots_survive_atomic_replacement() {
        let r = Arc::new(Router::default());
        let old = r.promote(Strategy::Direct, "a".into(), true, 0).unwrap();
        let reader = r.clone();
        let t = std::thread::spawn(move || {
            for _ in 0..10000 {
                let x = reader.snapshot().unwrap();
                assert!((x.generation == 1 && x.strategy == Strategy::Direct)
                    || (x.generation == 2 && x.strategy == Strategy::Verify));
            }
        });
        r.promote(Strategy::Verify, "b".into(), true, 1).unwrap();
        t.join().unwrap();
        assert_eq!(old.generation, 1);
        assert_eq!(r.snapshot().unwrap().generation, 2);
    }
}

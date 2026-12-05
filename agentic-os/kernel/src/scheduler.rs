//! Conservative reservation: no refunds from a candidate's self-reported usage.
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Budget { pub mock_units: u64, pub calls: u64, pub wall_ms: u64 }
impl Budget {
    fn fits(self, limit: Self) -> bool {
        self.mock_units <= limit.mock_units && self.calls <= limit.calls && self.wall_ms <= limit.wall_ms
    }
    pub fn fair_slice(self, candidates: usize) -> Result<Self, &'static str> {
        if candidates == 0 { return Err("EMPTY_TOURNAMENT"); }
        let n = candidates as u64;
        let b = Self { mock_units: self.mock_units / n, calls: self.calls / n, wall_ms: self.wall_ms / n };
        if b.mock_units == 0 || b.calls == 0 || !(50..=60_000).contains(&b.wall_ms) {
            return Err("INVALID_SLICE");
        }
        Ok(b)
    }
}
#[derive(Debug)]
pub struct Scheduler { total: Budget, remaining: Budget }
impl Scheduler {
    pub fn new(total: Budget) -> Self { Self { total, remaining: total } }
    pub fn reserve(&mut self, requested: Budget) -> Result<Budget, &'static str> {
        if !requested.fits(self.remaining) { return Err("GLOBAL_BUDGET_EXCEEDED"); }
        self.remaining.mock_units -= requested.mock_units;
        self.remaining.calls -= requested.calls;
        self.remaining.wall_ms -= requested.wall_ms;
        Ok(requested)
    }
    pub fn reserved(&self) -> Budget {
        Budget { mock_units: self.total.mock_units - self.remaining.mock_units,
            calls: self.total.calls - self.remaining.calls, wall_ms: self.total.wall_ms - self.remaining.wall_ms }
    }
    pub fn remaining(&self) -> Budget { self.remaining }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn b(n: u64) -> Budget { Budget { mock_units: n, calls: n, wall_ms: n } }
    #[test] fn rejects_overdraw_without_mutation() {
        let mut s = Scheduler::new(b(100));
        s.reserve(b(60)).unwrap();
        assert!(s.reserve(b(41)).is_err());
        assert_eq!(s.remaining(), b(40));
    }
    #[test] fn all_dimensions_enforced() {
        for request in [Budget { calls: 11, ..b(1) }, Budget { wall_ms: 11, ..b(1) }, Budget { mock_units: 11, ..b(1) }] {
            assert!(Scheduler::new(b(10)).reserve(request).is_err());
        }
    }
    #[test] fn fair_slices_and_remainder() {
        let mut s = Scheduler::new(b(101));
        let slice = b(101).fair_slice(2).unwrap();
        s.reserve(slice).unwrap(); s.reserve(slice).unwrap();
        assert_eq!(s.remaining(), b(1));
        assert!(b(1).fair_slice(2).is_err());
        assert!(b(100).fair_slice(0).is_err());
    }
}

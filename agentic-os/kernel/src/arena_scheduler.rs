//! Scheduler à slots d'arènes (hérité du build 3).
//!
//! Contrairement au `scheduler::Scheduler` (budget global en `Budget`), ce
//! répartiteur alloue un budget tokens par **arène** (2A/2B/2C) et en suit
//! la consommation. Il est utilisé par les arènes intégrées (Niveau 2) qui
//! font tourner des candidats en parallèle sous des enveloppes dédiées.

/// Une arène avec son enveloppe de budget et sa consommation courante.
pub struct ArenaSlot {
    pub name: &'static str,
    pub token_budget: u64,
    pub used_tokens: u64,
}

/// Répartiteur de budget. Par défaut : Tournoi 40% / Spéciation 35% / Red-Blue 25%.
pub struct Scheduler {
    slots: Vec<ArenaSlot>,
}

impl Scheduler {
    pub fn new(total_tokens: u64) -> Self {
        let slots = vec![
            ArenaSlot {
                name: "2A_Tournament",
                token_budget: ((total_tokens as u128 * 40) / 100) as u64,
                used_tokens: 0,
            },
            ArenaSlot {
                name: "2B_Speciation",
                token_budget: ((total_tokens as u128 * 35) / 100) as u64,
                used_tokens: 0,
            },
            ArenaSlot {
                name: "2C_RedBlue",
                token_budget: ((total_tokens as u128 * 25) / 100) as u64,
                used_tokens: 0,
            },
        ];
        Self { slots }
    }

    /// Consomme `n` tokens sur une arène. Retourne `false` si hors budget.
    pub fn charge(&mut self, arena: &str, n: u64) -> bool {
        if let Some(s) = self.slots.iter_mut().find(|s| s.name == arena) {
            if let Some(next) = s.used_tokens.checked_add(n) {
                if next <= s.token_budget {
                    s.used_tokens = next;
                    return true;
                }
            }
        }
        false
    }

    /// Rembourse une réservation déjà comptabilisée. Usage séquentiel uniquement :
    /// l'appelant doit suivre lui-même l'identité et le montant de sa réservation.
    pub fn refund(&mut self, arena: &str, n: u64) -> bool {
        if let Some(slot) = self.slots.iter_mut().find(|s| s.name == arena) {
            if let Some(remaining) = slot.used_tokens.checked_sub(n) {
                slot.used_tokens = remaining;
                return true;
            }
        }
        false
    }

    /// Budget restant; None signifie que l'arène n'existe pas.
    pub fn remaining(&self, arena: &str) -> Option<u64> {
        self.slots.iter().find(|s| s.name == arena).map(|s| s.token_budget - s.used_tokens)
    }

    /// Affiche l'état de consommation des arènes.
    pub fn report(&self) {
        println!("[SCHEDULER] Répartition des budgets tokens :");
        for s in &self.slots {
            let pct = if s.token_budget > 0 {
                ((s.used_tokens as u128 * 100) / s.token_budget as u128) as u64
            } else {
                0
            };
            println!(
                "  - {} : {}/{} tokens ({}%)",
                s.name, s.used_tokens, s.token_budget, pct
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn charge_cannot_overflow_or_exceed_budget() {
        let mut s = Scheduler::new(u64::MAX);
        let b = s.remaining("2A_Tournament").unwrap();
        assert!(s.charge("2A_Tournament", b));
        assert!(!s.charge("2A_Tournament", u64::MAX));
        assert_eq!(s.remaining("2A_Tournament"), Some(0));
        assert!(s.refund("2A_Tournament", 1));
        assert_eq!(s.remaining("2A_Tournament"), Some(1));
        assert!(!s.refund("2A_Tournament", u64::MAX));
        assert!(!s.refund("unknown", 0));
        assert!(!s.charge("unknown", 1));
        assert_eq!(s.remaining("unknown"), None);
    }
}

//! Identifiants déterministes (`ask_<hex>`, `key_<hex>`).
//!
//! Le design impose un `idempotencyKey` **obligatoire** et déterministe :
//! réémettre la même intention (même contenu) ne doit produire qu'une ligne de
//! journal. On dérive donc les clés du **contenu** (SHA-256), pas du temps.
//!
//! Pour les identifiants purement uniques (un Ask, une ligne de ledger), on
//! combine le contenu avec un compteur local, ce qui reste reproductible dans
//! un scénario simulé (les tests peuvent le prédire).

use sha2::{Digest, Sha256};

/// Génère `prefix_<16 hex>` à partir d'une chaîne (déterministe).
pub fn deterministic_id(prefix: &str, content: &str) -> String {
    let mut h = Sha256::new();
    h.update(prefix.as_bytes());
    h.update(b"|");
    h.update(content.as_bytes());
    let out = h.finalize();
    let hex: String = out.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("{prefix}_{hex}")
}

/// Clé d'idempotence déterministe pour une écriture de journal.
///
/// `scope` = `task.done/s_1/T42`, `budget.line/s_1/T42/3`…
pub fn idempotency_key(scope: &str) -> String {
    deterministic_id("key", scope)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deterministe() {
        assert_eq!(idempotency_key("task.done/s_1/T42"), idempotency_key("task.done/s_1/T42"));
        assert_ne!(idempotency_key("task.done/s_1/T42"), idempotency_key("task.done/s_1/T43"));
        assert!(idempotency_key("x").starts_with("key_"));
        assert!(deterministic_id("ask", "T1").starts_with("ask_"));
    }
}

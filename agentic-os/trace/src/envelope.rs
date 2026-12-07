//! Enveloppe d'événement — le format d'une ligne du journal.
//!
//! Chaque ligne du journal est une [`EventEnvelope`] contenant :
//! - un `id` unique,
//! - un `ts` (timestamp ISO-8601),
//! - une `machine` et un `actor` (session/role/level),
//! - un `event` (taxonomie),
//! - un `payload`,
//! - un `idempotencyKey` (obligatoire),
//! - un `prev_hash` = SHA-256 de la ligne précédente (chaîne de hash),
//! - un snapshot `budget`.
//!
//! La chaîne de `prev_hash` rend le journal *tamper-evident* : toute ligne
//! supprimée ou modifiée casse la chaîne (vérifiable via `verify_chain`).

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// Préfixe générique pour construire un id d'événement.
pub fn new_event_id() -> String {
    format!("evt_{}", uuid_like())
}

/// Génère un identifiant unique (simple, sans dépendance externe).
fn uuid_like() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    // 8 hex + 4 hex + 4 hex + 12 hex = 28 hex (suffisant pour un id local)
    format!(
        "{:08x}{:04x}{:04x}{:012x}",
        (nanos >> 0) & 0xFFFFFFFF,
        (nanos >> 32) & 0xFFFF,
        (nanos >> 48) & 0xFFFF,
        (nanos >> 64) & 0xFFFFFFFFFFFF
    )
}

/// Acteur : qui a produit l'événement, avec son niveau d'autonomie au moment T.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Actor {
    pub session: String,
    pub role: String,
    /// Niveau d'autonomie C1 (A0..A4) au moment de l'événement.
    pub level: String,
}

/// Instant du budget (C4) au moment de l'événement.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BudgetSnapshot {
    pub task_spent_usd: f64,
    pub remaining_pct: u8,
}

/// Enveloppe d'événement — une ligne du journal.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EventEnvelope {
    pub id: String,
    pub ts: String,
    pub machine: String,
    pub actor: Actor,
    pub event: String,
    pub payload: serde_json::Value,
    #[serde(rename = "idempotencyKey")]
    pub idempotency_key: String,
    /// SHA-256 de la ligne précédente (chaîne).
    pub prev_hash: String,
    pub budget: BudgetSnapshot,
}

impl EventEnvelope {
    /// Crée une nouvelle enveloppe (prev_hash = hash du vide pour la première).
    pub fn new(
        machine: &str,
        actor: &Actor,
        event: &str,
        payload: serde_json::Value,
        idempotency_key: &str,
        budget: BudgetSnapshot,
    ) -> Self {
        EventEnvelope {
            id: new_event_id(),
            ts: now_iso(),
            machine: machine.to_string(),
            actor: actor.clone(),
            event: event.to_string(),
            payload,
            idempotency_key: idempotency_key.to_string(),
            prev_hash: hash_of("", ""),
            budget,
        }
    }

    /// Recalcule le hash de cette enveloppe (normalisée pour chaînage stable).
    pub fn compute_hash(&self) -> String {
        let line = serde_json::to_string(self).expect("envelope serialisable");
        hash_of(&line, "")
    }

    /// Renvoie la ligne JSONL normalisée (avec son hash inclus).
    pub fn to_line(&self) -> String {
        serde_json::to_string(self).expect("envelope serialisable")
    }
}

/// Calcule un hash SHA-256 sur `(line, salt)`.
pub fn hash_of(line: &str, salt: &str) -> String {
    let mut h = Sha256::new();
    h.update(line.as_bytes());
    h.update(salt.as_bytes());
    let out = h.finalize();
    // GenericArray<u8, U32> n'implémente pas LowerHex → conversion hex explicite.
    out.iter().map(|b| format!("{:02x}", b)).collect()
}

/// Timestamp ISO-8601 (UTC, secondes).
pub fn now_iso() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    // Conversion simple secs → ISO-8601 UTC (sans dépendance chrono).
    let days = secs / 86400;
    let rem = secs % 86400;
    let (h, m, s) = (rem / 3600, (rem % 3600) / 60, rem % 60);
    // Jour de l'époch 1970-01-01 + days (approximation civil, correcte jusqu'en 2106).
    let (y, mo, d) = civil_from_days(days);
    format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}Z", y, mo, d, h, m, s)
}

/// Convertit une date civile (année, mois, jour) en nombre de jours depuis
/// 1970-01-01 (variante inverse de l'algorithme de Howard Hinnant).
///
/// Utilisée par la fenêtre glissante de promotion (`design_autonomie.md` §4) :
/// comparer des dates `YYYY-MM-DD` sans dépendance `chrono`.
pub fn days_from_civil(y: i64, m: u64, d: u64) -> u64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = if y >= 0 { y } else { y - 399 } / 400;
    let yoe = (y - era * 400) as u64; // [0, 399]
    let mp = if m > 2 { m - 3 } else { m + 9 }; // [0, 11]
    let doy = (153 * mp + 2) / 5 + d - 1; // [0, 365]
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy; // [0, 146096]
    (era * 146097 + doe as i64 - 719468) as u64
}

/// Convertit un nombre de jours depuis 1970-01-01 en (year, month, day).
/// Algorithme de Howard Hinnant — nécessite le décalage d'époque `+ 719468`
/// (conversion des jours depuis 1970-01-01 vers l'ère de l'algorithme,
/// jours depuis 0000-03-01) ; son absence fausserait l'année (~0057 au lieu de 20xx).
fn civil_from_days(z: u64) -> (u64, u64, u64) {
    let z = z as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let yy = if m <= 2 { y + 1 } else { y };
    (yy as u64, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn envelope_chaine_hash_coherente() {
        let actor = Actor {
            session: "s_1".into(),
            role: "worker".into(),
            level: "A2".into(),
        };
        let env = EventEnvelope::new(
            "tour",
            &actor,
            "task.created",
            serde_json::json!({"task": "t1"}),
            "idem_1",
            BudgetSnapshot {
                task_spent_usd: 0.0,
                remaining_pct: 100,
            },
        );
        // première ligne : prev_hash = hash du vide
        assert_eq!(env.prev_hash, hash_of("", ""));
        let h = env.compute_hash();
        assert_eq!(h, hash_of(&env.to_line(), ""));
        assert!(!h.is_empty());
    }

    #[test]
    fn timestamp_iso_valide() {
        let ts = now_iso();
        assert!(ts.ends_with("Z"));
        assert_eq!(ts.len(), 20);
        // format YYYY-MM-DDTHH:MM:SSZ
        assert!(ts.starts_with("20"));
    }
}

#[cfg(test)]
mod tests_dates {
    use super::*;

    /// Vecteurs de référence calculés indépendamment (Python `date`) :
    /// 1970-01-01 → 0 · 2000-01-01 → 10957 · 2026-12-07 → 20794.
    #[test]
    fn days_from_civil_vecteurs() {
        assert_eq!(days_from_civil(1970, 1, 1), 0);
        assert_eq!(days_from_civil(2000, 1, 1), 10957);
        assert_eq!(days_from_civil(2026, 12, 7), 20794);
        assert_eq!(days_from_civil(2026, 11, 23), 20780);
        assert_eq!(days_from_civil(2026, 12, 31), 20818);
        assert_eq!(days_from_civil(1970, 3, 1), 59);
    }

    /// L'aller-retour jours ↔ date civile est l'identité.
    #[test]
    fn aller_retour_civil_days() {
        for day in [0u64, 59, 10957, 20780, 20794, 20818, 30000] {
            let (y, m, d) = civil_from_days(day);
            assert_eq!(days_from_civil(y as i64, m, d), day, "jour {day} → {y}-{m}-{d}");
        }
    }
}

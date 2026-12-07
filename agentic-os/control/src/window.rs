//! **C1 §4 — Fenêtre glissante** : promotions calculées sur 14 jours.
//!
//! Le design impose que chaque transition de niveau soit **calculable depuis
//! la trace**, pas jugée à la main. Or les seuils (« ≥ 20 tâches done sur une
//! fenêtre glissante de 14 jours ») n'ont de sens que datés.
//!
//! Ce module fournit :
//! - un parseur de dates ISO (`YYYY-MM-DD`, `YYYY-MM-DDTHH:MM:SSZ`) **sans
//!   dépendance** (via [`trace::days_from_civil`]) ;
//! - un filtre de fenêtre glissante ;
//! - la promotion calculée **sur la fenêtre** pour une session.
//!
//! Tout est pur : aucune horloge implicite, `end_day` est un paramètre.

use trace::{days_from_civil, EventEnvelope};

use crate::autonomy::{
    current_level, evaluate_promotion, Level, Promotion, PromotionCriteria, TraceStats,
};

/// Parse une date `YYYY-MM-DD` en jours depuis 1970-01-01.
pub fn parse_date(s: &str) -> Option<u64> {
    let (y, rest) = s.split_once('-')?;
    let (m, d) = rest.split_once('-')?;
    // Refuse les suffixes inattendus sur le jour (ex. `2026-12-07T…`).
    if d.len() != 2 {
        return None;
    }
    let y: i64 = y.parse().ok()?;
    let m: u64 = m.parse().ok()?;
    let d: u64 = d.parse().ok()?;
    if !(1..=12).contains(&m) || !(1..=31).contains(&d) {
        return None;
    }
    Some(days_from_civil(y, m, d))
}

/// Jour (depuis l'époque) d'un timestamp ISO-8601 UTC (`YYYY-MM-DDTHH:MM:SSZ`).
pub fn day_of_ts(ts: &str) -> Option<u64> {
    parse_date(ts.get(0..10)?)
}

/// Filtre les enveloppes d'une session sur `[start_day, end_day]` inclus.
pub fn filter_window(
    entries: &[EventEnvelope],
    session: &str,
    start_day: u64,
    end_day: u64,
) -> Vec<EventEnvelope> {
    entries
        .iter()
        .filter(|e| e.actor.session == session)
        .filter(|e| {
            day_of_ts(&e.ts)
                .map(|day| day >= start_day && day <= end_day)
                .unwrap_or(false)
        })
        .cloned()
        .collect()
}

/// Résultat d'une évaluation de promotion sur fenêtre.
#[derive(Debug, Clone, PartialEq)]
pub struct WindowPromotion {
    pub session: String,
    pub level: Level,
    pub start: String,
    pub end: String,
    pub stats: TraceStats,
    pub promotion: Promotion,
}

/// Évalue la promotion d'une session sur une fenêtre de `window_days` jours
/// se terminant à `end_day` (inclus).
///
/// Le niveau de départ est lu dans la trace ([`current_level`]) ; s'il est
/// absent, on prend A2 (défaut du design).
pub fn promotion_in_window(
    entries: &[EventEnvelope],
    session: &str,
    end_day: u64,
    criteria: &PromotionCriteria,
) -> WindowPromotion {
    let span = (criteria.window_days as u64).max(1) - 1;
    let start_day = end_day.saturating_sub(span);
    let in_window = filter_window(entries, session, start_day, end_day);
    let stats = TraceStats::from_entries(&in_window);
    let level = current_level(entries, session).unwrap_or(Level::default_level());
    let promotion = evaluate_promotion(level, &stats, criteria);

    let fmt = |day: u64| {
        let (y, m, d) = civil(day);
        format!("{y:04}-{m:02}-{d:02}")
    };
    WindowPromotion {
        session: session.into(),
        level,
        start: fmt(start_day),
        end: fmt(end_day),
        stats,
        promotion,
    }
}

/// Conversion jour → (année, mois, jour) — via la trace (sans duplication).
fn civil(day: u64) -> (u64, u64, u64) {
    // On repasse par le parseur inverse de `trace::envelope` — il est public
    // via `days_from_civil` seulement ; pour l'affichage on refait le calcul
    // avec l'algorithme d'Hinnant, déjà testé dans `trace`.
    let z = day as i64 + 719468;
    let era = if z >= 0 { z } else { z - 146096 } / 146097;
    let doe = (z - era * 146097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if m <= 2 { y + 1 } else { y };
    (y as u64, m, d)
}

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn env_at(session: &str, event: &str, payload: serde_json::Value, ts: &str) -> EventEnvelope {
        let mut e = EventEnvelope::new(
            "tour",
            &Actor { session: session.into(), role: "worker".into(), level: "A2".into() },
            event,
            payload,
            &format!("k_{event}_{ts}"),
            BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 },
        );
        e.ts = ts.into();
        e
    }

    /// 20 tâches done + receipts verts + 2 escalades, toutes le 2026-12-05.
    fn trace_verte(session: &str) -> Vec<EventEnvelope> {
        let mut out = Vec::new();
        for i in 0..20 {
            let task = format!("T{i}");
            out.push(env_at(session, "task.done", serde_json::json!({"task": task}), "2026-12-05T10:00:00Z"));
            out.push(env_at(
                session,
                "receipt.written",
                serde_json::json!({"task": task, "verdict": "green"}),
                "2026-12-05T10:01:00Z",
            ));
        }
        out.push(env_at(session, "level.escalate", serde_json::json!({}), "2026-12-05T11:00:00Z"));
        out.push(env_at(session, "level.escalate", serde_json::json!({}), "2026-12-05T12:00:00Z"));
        out
    }

    #[test]
    fn parse_dates_valides() {
        assert_eq!(parse_date("1970-01-01"), Some(0));
        assert_eq!(parse_date("2026-12-07"), Some(20794));
        assert_eq!(parse_date("2026-13-07"), None);
        assert_eq!(parse_date("2026-12-7"), None);
        assert_eq!(parse_date("nope"), None);
        assert_eq!(day_of_ts("2026-12-07T10:00:00Z"), Some(20794));
    }

    #[test]
    fn fenetre_filtre_par_date_et_session() {
        let entries = vec![
            env_at("s_1", "task.done", serde_json::json!({"task":"A"}), "2026-11-01T10:00:00Z"),
            env_at("s_1", "task.done", serde_json::json!({"task":"B"}), "2026-12-05T10:00:00Z"),
            env_at("s_2", "task.done", serde_json::json!({"task":"C"}), "2026-12-05T10:00:00Z"),
        ];
        let day = parse_date("2026-12-07").unwrap();
        let window = filter_window(&entries, "s_1", day - 13, day);
        assert_eq!(window.len(), 1);
        assert_eq!(window[0].payload["task"], "B");
    }

    #[test]
    fn promotion_sur_14_jours_passe_en_htl() {
        let criteria = PromotionCriteria::default();
        let day = parse_date("2026-12-07").unwrap();
        let entries = trace_verte("s_1");
        let wp = promotion_in_window(&entries, "s_1", day, &criteria);
        assert_eq!(wp.start, "2026-11-24");
        assert_eq!(wp.end, "2026-12-07");
        assert_eq!(wp.stats.done_receipts, 20);
        assert!(matches!(wp.promotion, Promotion::NeedsHtl { to: Level::A3, .. }));
    }

    #[test]
    fn taches_hors_fenetre_ignorees() {
        let criteria = PromotionCriteria::default();
        let day = parse_date("2026-12-07").unwrap();
        // Les 20 tâches sont en novembre (hors des 14 jours) : refus.
        let mut entries = trace_verte("s_1");
        for e in entries.iter_mut() {
            e.ts = "2026-11-01T10:00:00Z".into();
        }
        let wp = promotion_in_window(&entries, "s_1", day, &criteria);
        assert_eq!(wp.stats.done_receipts, 0);
        assert!(matches!(wp.promotion, Promotion::Refused { .. }));
    }

    #[test]
    fn niveau_de_depart_lu_dans_la_trace() {
        let criteria = PromotionCriteria::default();
        let day = parse_date("2026-12-07").unwrap();
        let mut entries = trace_verte("s_1");
        entries.push(env_at("s_1", "level.change", serde_json::json!({"session":"s_1","to":"A1"}), "2026-12-06T10:00:00Z"));
        let wp = promotion_in_window(&entries, "s_1", day, &criteria);
        assert_eq!(wp.level, Level::A1);
        // A1→A2 : seuils de propositions, pas de tâches → refus motivé.
        assert!(matches!(wp.promotion, Promotion::Refused { .. }));
    }
}

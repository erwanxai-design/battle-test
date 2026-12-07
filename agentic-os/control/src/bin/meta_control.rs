//! `meta-control` — démonstration bout-en-bout de la Phase 3.
//!
//! Scénario (les 4 politiques en une exécution, journal réel en JSONL) :
//!
//! 1. **Budget (C4)** : deux appels dans le plafond, le troisième dépasse
//!    ⇒ séquence exacte `budget.exhausted → level.change → decision.asked →
//!    task.failed(=blocked)`, aucun appel exécuté ;
//! 2. **Rejeu (D5)** : le journal est relu par le lecteur tolérant, l'index et
//!    le ledger sont reconstruits — mêmes soldes ;
//! 3. **Autonomie (C1)** : matrice appliquée à quelques actions ;
//!    promotion A2→A3 évaluée sur les stats ;
//! 4. **Usines (B1)** : mint → configure → start → retire (tombstone) ; le
//!    registre est reconstruit depuis le journal.
//!
//! Sortie : checks humains lisibles + un fichier JSON de preuve
//! (`control/evidence/meta-control-report.json`) + le journal JSONL.

use std::fs;
use std::path::PathBuf;

use control::{
    decisions_view, Account, ActionClass, AutonomyPolicy, BudgetGuard, BudgetLedger, BudgetLimits,
    ConfigLayer, FactoryRegistry, FactoryState, JournalBudgetSink, Level, PromotionCriteria,
    Setting, Spend, Template, TraceStats,
};
use serde_json::json;
use trace::envelope::{Actor, BudgetSnapshot};
use trace::{load_tolerant, TraceIndex, TraceJournal};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn main() {
    match run() {
        Ok(ok) => {
            println!("\n{}", if ok { "✅ meta-control: PASSED" } else { "❌ meta-control: FAILED" });
            std::process::exit(if ok { 0 } else { 1 });
        }
        Err(e) => {
            eprintln!("❌ meta-control: {e}");
            std::process::exit(1);
        }
    }
}

fn run() -> Result<bool> {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let evidence_dir = root.join("evidence");
    fs::create_dir_all(&evidence_dir)?;
    let journal_path = evidence_dir.join("meta-control-journal.jsonl");
    let _ = fs::remove_file(&journal_path);

    let mut checks: Vec<(String, bool)> = Vec::new();

    // ------------------------------------------------------------------
    // 1. Budget (C4)
    // ------------------------------------------------------------------
    let mut limits = BudgetLimits::kit_defaults();
    limits.task = Setting::new(1.00, ConfigLayer::KitToml);
    limits.session = Setting::new(2.00, ConfigLayer::KitToml);

    let mut journal = TraceJournal::open(&journal_path)?;
    let actor = Actor { session: "s_demo".into(), role: "worker".into(), level: "A3".into() };
    let spent_before;
    {
        let ledger = BudgetLedger::from_entries(&[], limits.clone());
        let mut sink = JournalBudgetSink { journal: &mut journal, machine: "tour".into(), actor: actor.clone() };
        let mut guard = BudgetGuard::new(ledger, &mut sink, "tour", actor.clone());

        let s1 = guard.try_spend(Account::Task, 0.40, "T-demo-1", "s_demo");
        let s2 = guard.try_spend(Account::Task, 0.40, "T-demo-1", "s_demo");
        checks.push(("deux appels sous le plafond tracés".into(), matches!(s1, Spend::Charged { .. }) && matches!(s2, Spend::Charged { .. })));

        // 3ᵉ appel : 0.40 + 0.40 + 0.50 = 1.30 > 1.00 → stop + chorégraphie.
        let s3 = guard.try_spend(Account::Task, 0.50, "T-demo-1", "s_demo");
        checks.push(("appel au-delà du plafond refusé (fail-closed)".into(), matches!(s3, Spend::Refused { .. })));
        checks.push(("aucune dépense non tracée".into(), (guard.ledger.spent_on(Account::Task) - 0.80).abs() < 1e-9));
        spent_before = guard.ledger.spent_on(Account::Task);
    }

    // Séquence d'événements attendue.
    let kinds: Vec<&str> = journal.entries().iter().map(|e| e.event.as_str()).collect();
    let expected = vec![
        "budget.line",
        "budget.line",
        "budget.exhausted",
        "level.change",
        "decision.asked",
        "task.failed",
    ];
    checks.push(("séquence de dépassement exacte".into(), kinds == expected));
    let level_ev = journal.entries().iter().find(|e| e.event == "level.change");
    let level_after = level_ev
        .and_then(|e| e.payload.get("to").and_then(|v| v.as_str()))
        .map(String::from);
    checks.push(("dégradation −1 niveau vers A2".into(), level_after.as_deref() == Some("A2")));
    let ask = journal.entries().iter().find(|e| e.event == "decision.asked");
    checks.push((
        "ask avec default = stop".into(),
        ask.map(|e| e.payload["default"] == "stop").unwrap_or(false),
    ));

    // ------------------------------------------------------------------
    // 2. Rejeu (D5) : rebuild depuis les octets
    // ------------------------------------------------------------------
    let loaded = load_tolerant(&journal_path, true)?;
    checks.push(("relecture tolérante sans anomalie".into(), loaded.clean()));
    checks.push(("chaîne de hash intacte après rejeu".into(), loaded.chain_intact()));
    let index = TraceIndex::from_envelopes(&loaded.entries);
    checks.push(("index : 2 lignes de budget".into(), index.budget.line_count == 2));
    let replayed = BudgetLedger::from_entries(&loaded.entries, limits.clone());
    checks.push((
        "ledger rejoué = même solde".into(),
        (replayed.spent_on(Account::Task) - spent_before).abs() < 1e-9,
    ));
    checks.push((
        "ledger rejoué : 80 % du plafond atteint".into(),
        replayed
            .used_pct(Account::Task)
            .map(|p| (p - 80.0).abs() < 1e-9)
            .unwrap_or(false),
    ));

    // ------------------------------------------------------------------
    // 3. Autonomie (C1)
    // ------------------------------------------------------------------
    let policy = AutonomyPolicy { level: Level::A3, budget_explicit: false, ceiling: Level::A4 };
    checks.push((
        "A3 sans budget explicite retombe en A2".into(),
        policy.effective() == Level::A2,
    ));
    checks.push((
        "classe money = HTL même en A4".into(),
        AutonomyPolicy { level: Level::A4, budget_explicit: true, ceiling: Level::A4 }
            .decide(ActionClass::Money)
            == control::Decision::Htl,
    ));
    checks.push((
        "write hors claim refusé partout".into(),
        Level::ALL.iter().all(|l| control::authorize(*l, ActionClass::WriteUnclaimed, true) == control::Decision::Deny),
    ));
    let stats = TraceStats { done_receipts: 21, escalations: 2, ..Default::default() };
    let promo = control::evaluate_promotion(Level::A2, &stats, &PromotionCriteria::default());
    checks.push((
        "promotion A2→A3 avec seuils = HTL".into(),
        matches!(promo, control::Promotion::NeedsHtl { to: Level::A3, .. }),
    ));
    // Matrice complète : 5 niveaux × 9 classes, aucune case vide.
    let cells = Level::ALL
        .iter()
        .flat_map(|l| ActionClass::ALL.iter().map(move |c| control::authorize(*l, *c, true)))
        .count();
    checks.push(("matrice 9×5 complète (45 décisions)".into(), cells == 45));

    // ------------------------------------------------------------------
    // 4. Usines (B1) : mint → configure → start → pause → retire
    // ------------------------------------------------------------------
    let mut reg = FactoryRegistry::default();
    let mut factory_events: Vec<(String, serde_json::Value)> = Vec::new();
    reg.mint("alpha", Template::Tsf2, "", "tour")?;
    factory_events.push(("factory.minted".into(), json!({"factory":"alpha","template":"TSF2"})));
    let refused_start = reg.start("alpha").is_err();
    checks.push(("start sans configure refusé".into(), refused_start));
    reg.configure("alpha", "owner-alpha")?;
    factory_events.push(("factory.configured".into(), json!({"factory":"alpha","owner_agent":"owner-alpha","budget_account":"factory:day/alpha"})));
    reg.start("alpha")?;
    factory_events.push(("factory.started".into(), json!({"factory":"alpha"})));
    reg.pause("alpha", "budget")?;
    factory_events.push(("factory.paused".into(), json!({"factory":"alpha","reason":"budget"})));
    reg.resume("alpha")?;
    factory_events.push(("factory.resumed".into(), json!({"factory":"alpha"})));
    reg.retire("alpha")?;
    factory_events.push(("factory.retired".into(), json!({"factory":"alpha"})));
    checks.push(("retire est terminal (pas de résurrection)".into(), reg.resurrect("alpha").is_err()));
    checks.push(("aucune ressource tenue après retire".into(), reg.retired_with_held_resources().is_empty()));

    // Les événements d'usine sont écrits dans un second journal (même format).
    let factory_journal_path = evidence_dir.join("meta-control-factories.jsonl");
    let _ = fs::remove_file(&factory_journal_path);
    {
        let mut fj = TraceJournal::open(&factory_journal_path)?;
        let snapshot = BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 };
        for (i, (kind, payload)) in factory_events.iter().enumerate() {
            fj.record("tour", &actor, kind, payload.clone(), &format!("f-{i}-{kind}"), snapshot.clone())?;
        }
    }
    let fload = load_tolerant(&factory_journal_path, true)?;
    let rebuilt = FactoryRegistry::from_entries(&fload.entries);
    checks.push((
        "registre reconstruit = RETIRED".into(),
        rebuilt.get("alpha").map(|f| f.state) == Some(FactoryState::Retired),
    ));

    // ------------------------------------------------------------------
    // 5. Vue décisions générée
    // ------------------------------------------------------------------
    let decisions = decisions_view(&loaded.entries);
    checks.push(("vue decisions.md : 1 ligne".into(), decisions.len() == 1));

    // ------------------------------------------------------------------
    // Rapport
    // ------------------------------------------------------------------
    let passed = checks.iter().filter(|(_, ok)| *ok).count();
    for (label, ok) in &checks {
        println!("{} {}", if *ok { "✓" } else { "✗" }, label);
    }
    println!("\n{passed}/{} checks", checks.len());

    let report = json!({
        "schema": "control.meta-control.v1",
        "checks": checks.iter().map(|(l, ok)| json!({"label": l, "ok": ok})).collect::<Vec<_>>(),
        "passed": passed,
        "total": checks.len(),
        "artifacts": {
            "journal": journal_path.display().to_string(),
            "factories": factory_journal_path.display().to_string(),
            "events": kinds,
        },
        "budget": {
            "task_limit_usd": limits.task.value_usd,
            "spent_usd": spent_before,
            "used_pct": replayed.used_pct(Account::Task),
        },
        "decisions": decisions.iter().map(|d| d.to_markdown()).collect::<Vec<_>>(),
    });
    fs::write(evidence_dir.join("meta-control-report.json"), serde_json::to_string_pretty(&report)?)?;

    Ok(passed == checks.len())
}

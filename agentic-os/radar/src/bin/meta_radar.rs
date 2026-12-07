//! `meta-radar` — démonstration exécutable de la Phase 4.
//!
//! Rejoue la boucle complète **hors-ligne** (aucun réseau) avec :
//! - trois capteurs simulés (search GitHub, HN, dépôt `inbox.jsonl`) ;
//! - un capteur en panne (pour prouver la résilience) ;
//! - deux issues sur le dépôt du radar (loop-watcher) ;
//! - trois tours de boucle, un journal `trace` sur disque ;
//! - la vue radar rendue en texte (ce que la HMI affichera).
//!
//! Usage :
//! ```text
//! cargo run -p radar --bin meta-radar            # journal dans un fichier temporaire
//! cargo run -p radar --bin meta-radar -- --json  # rapport JSON sur stdout
//! ```

use radar::cron::{CronJob, CronSweeper};
use radar::dispatcher::Dispatcher;
use radar::emit::RadarEmitter;
use radar::intake::Issue;
use radar::pipeline::RadarPipeline;
use radar::router::{Project, Router};
use radar::source::{Sensor, SensorError, SensorKind, Signal, StaticSensor};
use radar::{Radar, RadarConfig};
use trace::envelope::BudgetSnapshot;
use trace::TraceJournal;

fn signal(url: &str, name: &str, text: &str, source: SensorKind, score: f64, reference: &str) -> Signal {
    let mut s = Signal::new(url, name, source);
    s.text = text.into();
    s.score = Some(score);
    s.reference = reference.into();
    s
}

fn main() {
    let json_mode = std::env::args().any(|a| a == "--json");

    // --- Capteurs simulés (en production : implémentations réseau) ----------
    let mut github = StaticSensor::new(
        SensorKind::GithubSearch,
        vec![
            signal(
                "https://github.com/acme/radar-ui",
                "acme/radar-ui",
                "l'interface du radar crash quand un sweep échoue",
                SensorKind::GithubSearch,
                4200.0,
                "search:q=radar",
            ),
            signal(
                "https://github.com/acme/agentic-kernel",
                "acme/agentic-kernel",
                "nouvel outil de routage de tâches pour le kernel",
                SensorKind::GithubSearch,
                1800.0,
                "search:q=agentic",
            ),
        ],
    );
    let mut news = StaticSensor::new(
        SensorKind::HackerNews,
        vec![
            // Corrobore le premier : deux sources → meilleure priorité.
            signal(
                "https://github.com/acme/radar-ui",
                "acme/radar-ui",
                "",
                SensorKind::HackerNews,
                310.0,
                "hn:44312",
            ),
            // Hors-sujet (domaine non-outil) : doit être filtré.
            signal(
                "https://www.youtube.com/watch?v=talk",
                "une conférence",
                "vidéo",
                SensorKind::HackerNews,
                900.0,
                "hn:44313",
            ),
        ],
    );
    let mut inbox = StaticSensor::from_inbox_jsonl(
        r#"{"url":"https://github.com/acme/doc-site","name":"doc-site","description":"mise à jour de la documentation du radar","category":"docs"}
{"url":"https://gitlab.com/other/outil","name":"outil","description":"un dépôt sans projet cible"}"#,
    )
    .0;
    // Capteur en panne : le RADAR doit continuer et le signaler.
    let mut broken = StaticSensor::failing(
        SensorKind::Rss,
        SensorError::new("rss", "HTTP 503 (service indisponible)", true),
    );

    // --- Pipeline ----------------------------------------------------------
    let mut config = RadarConfig::default();
    config.promote_per_sweep = 5;
    config.interval_secs = 1;
    let dispatcher = Dispatcher::new(config, Some(3)).expect("configuration valide");
    let router = Router::new(vec![
        Project::new("radar").matches(&["radar"]),
        Project::new("agentic-os").matches(&["agentic", "kernel"]),
        Project::new("docs").stabilizing().matches(&["doc"]),
    ]);
    let cron = CronSweeper::with_intervals(&[
        (CronJob::News, 2),
        (CronJob::DropZones, 1),
        (CronJob::Github, 5),
    ]);
    let mut pipeline = RadarPipeline::new(Radar::new(), dispatcher, cron, router);

    let issues = vec![
        Issue::new(
            101,
            "Le sweep perd les tickets du plafond",
            "/bug les tickets au-delà du plafond ne sont jamais routés\n\n\
             ## Critères d'acceptation\n\
             - [ ] un sweep suivant route le reliquat\n\
             - [ ] aucun ticket émis n'est perdu\n",
        ),
        Issue::new(
            102,
            "Idée floue",
            "/feature on pourrait faire un mode sombre\n\nplaceholder",
        ),
    ];

    // --- Journal -----------------------------------------------------------
    let journal_path = std::env::temp_dir().join("meta-radar-demo.jsonl");
    let _ = std::fs::remove_file(&journal_path);
    let mut journal = TraceJournal::open(&journal_path).expect("ouverture du journal");
    let budget = BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 88 };

    let mut reports = Vec::new();
    for turn in 1..=3u64 {
        let mut sensors: Vec<Box<dyn Sensor>> = vec![
            Box::new(github.clone()),
            Box::new(news.clone()),
            Box::new(inbox.clone()),
            Box::new(broken.clone()),
        ];
        let report = pipeline.step(&mut sensors, &issues, 1);

        if !json_mode {
            println!("\n══ tour {turn} ══════════════════════════════════════════════════");
            if let Some(sweep) = &report.sweep {
                println!("{}", sweep.summary());
                for ev in &pipeline.radar.events {
                    println!("{}", radar::emit::render_event(ev));
                }
            } else {
                println!("(pas de sweep : cadence non atteinte)");
            }
            if !report.cron_due.is_empty() {
                let jobs: Vec<&str> = report.cron_due.iter().map(|j| j.as_str()).collect();
                println!("  · cron dus : {}", jobs.join(", "));
            }
            for t in &report.tickets {
                println!("  ➜ {} {} — {}", t.id, t.kind.command(), t.title);
            }
            for r in &report.routes.routed {
                println!("     routé vers `{}` (task {})", r.project, r.task_key);
            }
            for (id, refusal) in &report.routes.refused {
                println!("     refusé {id} : {refusal}");
            }
            for d in &report.loop_decisions {
                println!("  · issue → {d:?}");
            }
            for e in &report.intake_errors {
                println!("  · intake refusé : {e}");
            }
        }

        // Émission vers le journal : uniquement les tickets du tour.
        if let Some(sweep) = &report.sweep {
            let mut emitter = RadarEmitter::new(&mut journal, "demo", "A1");
            let outcome = emitter
                .emit(&pipeline.radar, sweep, budget.clone())
                .expect("émission du journal");
            if !json_mode {
                println!(
                    "  · journal : {} ticket(s) filé(s), {} doublon(s) ignoré(s), sweep tracé={}",
                    outcome.tickets_filed, outcome.tickets_skipped_duplicate, outcome.sweep_recorded
                );
            }
        }
        reports.push(report);
    }

    // --- Vue radar (HMI) ---------------------------------------------------
    let view = pipeline.hmi_view();
    if json_mode {
        let out = serde_json::json!({
            "reports": reports,
            "hmi": view,
            "journal": {
                "path": journal_path.display().to_string(),
                "events": journal.entries().len(),
                "chain_ok": journal.verify_chain(),
            },
            "tickets": pipeline.radar.tickets,
        });
        println!("{}", serde_json::to_string_pretty(&out).unwrap());
        return;
    }

    println!("\n══ vue radar (HMI) ════════════════════════════════════════════");
    println!("File d'attente ({} candidat(s)) :", view.queue.len());
    for (i, (id, name, prio, sources)) in view.queue.iter().enumerate() {
        println!("  {:>2}. {:<32} priorité {prio:>5.2}  ({sources} source(s))  {id}", i + 1, name);
    }
    println!("Captures par source :");
    for (source, n) in &view.by_source {
        println!("  · {source:<16} {n:>3} candidat(s)");
    }
    println!("Grille cron :");
    for row in &view.cron {
        println!(
            "  · {:<11} toutes les {:>5}s  dernier={:?}  {}",
            row.job, row.every_secs, row.last_run_secs, row.next
        );
    }
    println!("Sweeps : {}   Tickets émis : {}", view.sweeps, view.tickets_issued);
    println!(
        "\nJournal : {} ({} événements, chaîne {})",
        journal_path.display(),
        journal.entries().len(),
        if journal.verify_chain() { "intacte" } else { "ROMPUE" }
    );

    // Preuve d'idempotence affichée : rejouer le dernier sweep n'écrit rien.
    if let Some(last) = reports.last() {
        if let Some(sweep) = &last.sweep {
            let mut emitter = RadarEmitter::new(&mut journal, "demo", "A1");
            let replay = emitter
                .emit(&pipeline.radar, sweep, budget)
                .expect("rejeu du journal");
            println!(
                "Rejeu du dernier sweep : {} nouveau(x) ticket(s), {} doublon(s) — idempotence {}",
                replay.tickets_filed,
                replay.tickets_skipped_duplicate,
                if replay.tickets_filed == 0 { "prouvée" } else { "ROMPUE" }
            );
        }
    }
    let _ = std::fs::remove_file(&journal_path);
}

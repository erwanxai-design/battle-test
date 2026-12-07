//! Garde de régression de la suite `radar`.
//!
//! Depuis la Phase 3, les compteurs de tests sont des preuves (60/26/27 = 113).
//! Même contrat ici : **le nombre de tests ne doit jamais baisser par
//! inadvertance**. Ajouter une fonctionnalité ajoute des tests ; supprimer un
//! test demande de baisser la constante exprès.
//!
//! Ce fichier sert aussi de test d'intégration : il n'utilise que l'API
//! publique du crate (`radar::…`), pas les internes.

use radar::candidate::Watchlist;
use radar::cron::{CronJob, CronSweeper};
use radar::dispatcher::{Dispatcher, Tick, NOMINAL_INTERVAL_SECS};
use radar::intake::Issue;
use radar::loop_watcher::Decision;
use radar::pipeline::RadarPipeline;
use radar::rank::{classify, TicketKind};
use radar::router::{Project, Refusal, Router};
use radar::source::{Sensor, SensorError, SensorKind, Signal, StaticSensor};
use radar::sweep::{Radar, RadarConfig};
use radar::{CONTRACT_VERSION, RadarEmitter};

/// Nombre de tests unitaires du crate (somme des `#[test]` des modules).
const UNIT_TESTS: usize = 89;

#[test]
fn le_nombre_de_tests_unitaire_ne_baisse_pas() {
    // Recompte à partir de la source : c'est une lecture de fichier, pas une
    // introspection du binaire de test. On compte les `#[test]` des modules.
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut count = 0;
    for entry in std::fs::read_dir(&root).expect("src lisible") {
        let path = entry.expect("entrée lisible").path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let content = std::fs::read_to_string(&path).expect("fichier lisible");
        // Uniquement la partie tests (après `mod tests {`).
        if let Some(idx) = content.find("mod tests {") {
            count += content[idx..].matches("#[test]").count();
        }
    }
    assert!(
        count >= UNIT_TESTS,
        "le crate radar est descendu à {count} tests (< {UNIT_TESTS})"
    );
}

#[test]
fn contrat_stable_et_kinds_trace() {
    assert_eq!(CONTRACT_VERSION, 1);
    assert_eq!(trace::EventKind::TicketFiled.as_str(), "ticket.filed");
    assert_eq!(trace::EventKind::RadarSwept.as_str(), "radar.swept");
}

#[test]
fn boucle_publique_de_bout_en_bout() {
    // Exercice de l'API publique seule : capteur → sweep → ticket → route.
    let mut radar = Radar::new();
    let mut sensor = StaticSensor::new(
        SensorKind::Inbox,
        vec![Signal::new("https://github.com/acme/radar", "radar", SensorKind::Inbox)],
    );
    let report = radar.sweep(&mut [Box::new(sensor.clone())], &RadarConfig::default());
    assert_eq!(report.tickets_filed, 1);

    let router = Router::new(vec![Project::new("radar").matches(&["radar"])]);
    let route = router.route(&radar.tickets[0]).expect("routable");
    assert_eq!(route.project, "radar");

    // Rejeu : aucun nouveau ticket.
    let replay = radar.sweep(&mut [Box::new(sensor)], &RadarConfig::default());
    assert_eq!(replay.tickets_filed, 0);
}

#[test]
fn pipeline_publique_et_vue_radar() {
    let mut pipeline = RadarPipeline::demo();
    let issue = Issue::new(
        1,
        "corriger le sweep",
        "/bug le sweep émet un doublon\n\n- [ ] un rejeu n'émet pas de ticket\n",
    );
    let mut sensor = StaticSensor::new(SensorKind::Rss, Vec::new());
    let report = pipeline.step(&mut [Box::new(sensor)], &[issue], 1);
    assert!(report.sweep.is_some());
    assert!(matches!(report.loop_decisions[0], Decision::AutoRun { .. }));
    let view = pipeline.hmi_view();
    assert_eq!(view.sweeps, 1);
    assert_eq!(view.cron.len(), 3);
}

#[test]
fn dispatcher_refuse_une_cadence_nulle_et_accepte_la_nominale() {
    let mut config = RadarConfig::default();
    assert_eq!(config.interval_secs, NOMINAL_INTERVAL_SECS);
    config.interval_secs = 0;
    assert!(Dispatcher::new(config, None).is_err());

    let mut d = Dispatcher::nominal();
    let mut radar = Radar::new();
    let mut sensor = StaticSensor::new(SensorKind::Inbox, Vec::new());
    assert!(matches!(d.tick(&mut radar, &mut [Box::new(sensor)]), Tick::Swept(_)));
}

#[test]
fn cron_du_corpus_et_routage_refuse() {
    let mut cron = CronSweeper::default();
    assert_eq!(cron.due().len(), 3);
    cron.mark_ran(CronJob::DropZones, 0);
    assert!(cron.invariant_ok());

    let router = Router::new(vec![Project::new("gelé").frozen().matches(&["acme"])]);
    let mut radar = Radar::new();
    let mut sensor = StaticSensor::new(
        SensorKind::Inbox,
        vec![Signal::new("https://github.com/acme/x", "x", SensorKind::Inbox)],
    );
    radar.sweep(&mut [Box::new(sensor)], &RadarConfig::default());
    assert!(matches!(router.route(&radar.tickets[0]), Err(Refusal::Frozen { .. })));
}

#[test]
fn classification_et_watchlist_publiques() {
    assert_eq!(classify("/bug crash", &[]), TicketKind::Bug);
    assert_eq!(classify("mise à jour des dépendances", &[]), TicketKind::Chore);

    let mut wl = Watchlist::default();
    let mut a = Signal::new("https://github.com/o/r", "o/r", SensorKind::GithubSearch);
    a.reference = "1".into();
    let mut b = Signal::new("https://github.com/o/r", "o/r", SensorKind::HackerNews);
    b.reference = "2".into();
    let report = wl.ingest(&[a, b]);
    assert_eq!(report.candidates_created, 1);
    assert_eq!(report.candidates_merged, 1);
    assert_eq!(wl.candidates["gh:o/r"].source_count(), 2);
}

#[test]
fn capteur_en_panne_n_arrete_pas_le_radar() {
    let mut radar = Radar::new();
    let broken = StaticSensor::failing(SensorKind::Rss, SensorError::new("rss", "503", true));
    let ok = StaticSensor::new(
        SensorKind::Inbox,
        vec![Signal::new("https://github.com/o/ok", "ok", SensorKind::Inbox)],
    );
    let report = radar.sweep(&mut [Box::new(broken), Box::new(ok)], &RadarConfig::default());
    assert_eq!(report.sensors_failed, 1);
    assert_eq!(report.tickets_filed, 1);
    assert!(report.is_healthy());
}

#[test]
fn emitter_sur_disque_et_idempotence() {
    let dir = std::env::temp_dir().join(format!("radar-suite-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("journal.jsonl");
    let _ = std::fs::remove_file(&path);

    let mut radar = Radar::new();
    let mut sensor = StaticSensor::new(
        SensorKind::Inbox,
        vec![Signal::new("https://github.com/o/e", "e", SensorKind::Inbox)],
    );
    let report = radar.sweep(&mut [Box::new(sensor)], &RadarConfig::default());
    {
        let mut journal = trace::TraceJournal::open(&path).unwrap();
        let mut emitter = RadarEmitter::new(&mut journal, "suite", "A1");
        let budget = trace::envelope::BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 80 };
        let first = emitter.emit(&radar, &report, budget.clone()).unwrap();
        assert_eq!(first.tickets_filed, 1);
        assert!(first.sweep_recorded);
        // Rejeu : rien de plus.
        let second = emitter.emit(&radar, &report, budget).unwrap();
        assert_eq!(second.tickets_filed, 0);
        assert_eq!(second.tickets_skipped_duplicate, 1);
        assert!(!second.sweep_recorded, "le sweep ne doit pas être tracé deux fois");
        assert!(emitter.journal.verify_chain());
        assert_eq!(emitter.filed_in_journal(), 1);
    }
    let _ = std::fs::remove_dir_all(&dir);
}

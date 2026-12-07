//! **Boucle complète** : les 5 modules du corpus câblés ensemble.
//!
//! ```text
//!   cron-sweeper ─┐
//!   dispatcher  ──┼─► capteurs ─► watchlist ─► tri ─► tickets ─► router ─► projets
//!                 │                                        └─► intake ─► specs
//!   loop-watcher ─┘        (issues sur le radar → auto-run)
//! ```
//!
//! Cette couche est volontairement **sans I/O** : elle reçoit des capteurs, un
//! journal optionnel (via [`crate::emit::RadarEmitter`]), et rend un rapport.
//! Le binaire `meta-radar` est le seul à décider d'écrire sur disque.
//!
//! Ce que la boucle prouve (DoD) :
//! 1. un signal → un ticket **typé** (`/bug`…), dans l'ordre de priorité ;
//! 2. un ticket → une **route** projet, ou un refus motivé ;
//! 3. une issue radar → une **spec** exécutable + une décision auto/humain ;
//! 4. la boucle est **idempotente** (rejeu = 0 nouveau ticket) ;
//! 5. le cron ne produit pas de tempête de rattrapage.

use serde::{Deserialize, Serialize};

use crate::candidate::Watchlist;
use crate::cron::{CronJob, CronSweeper};
use crate::dispatcher::{Dispatcher, Tick};
use crate::intake::{Intake, IntakeError, Issue, Spec};
use crate::loop_watcher::{Decision, LoopWatcher};
use crate::rank::Ticket;
use crate::router::{Route, RouteReport, Router};
use crate::source::Sensor;
use crate::sweep::{Radar, RadarConfig, SweepReport};

/// Rapport d'un tour de boucle.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LoopReport {
    pub sweep: Option<SweepReport>,
    /// Jobs cron dus à ce tour.
    pub cron_due: Vec<CronJob>,
    /// Tickets émis pendant le tour.
    pub tickets: Vec<Ticket>,
    /// Routage de ces tickets.
    pub routes: RouteReport,
    /// Issues radar ingérées et décisions.
    pub loop_decisions: Vec<Decision>,
    /// Refus d'intake (issues inexploitables).
    pub intake_errors: Vec<IntakeError>,
}

impl LoopReport {
    /// Un tour sans ticket et sans erreur est « calme » (pas « en panne »).
    pub fn is_quiet(&self) -> bool {
        self.tickets.is_empty() && self.intake_errors.is_empty()
    }
}

/// Orchestrateur de la boucle.
pub struct RadarPipeline {
    pub radar: Radar,
    pub dispatcher: Dispatcher,
    pub cron: CronSweeper,
    pub router: Router,
    pub intake: Intake,
    pub watcher: LoopWatcher,
}

impl RadarPipeline {
    pub fn new(
        radar: Radar,
        dispatcher: Dispatcher,
        cron: CronSweeper,
        router: Router,
    ) -> Self {
        RadarPipeline {
            radar,
            dispatcher,
            cron,
            router,
            intake: Intake::new(),
            watcher: LoopWatcher::default(),
        }
    }

    /// Pipeline de démonstration : cadence rapide, 2 projets, guard par défaut.
    pub fn demo() -> Self {
        let mut config = RadarConfig::default();
        config.interval_secs = 1;
        config.promote_per_sweep = 4;
        let dispatcher = Dispatcher::new(config, Some(3)).expect("config demo valide");
        let router = Router::new(vec![
            crate::router::Project::new("radar").matches(&["radar"]),
            crate::router::Project::new("agentic-os").matches(&["agentic", "kernel", "axiom"]),
        ]);
        let mut cron = CronSweeper::with_intervals(&[
            (CronJob::News, 3),
            (CronJob::DropZones, 1),
            (CronJob::Github, 5),
        ]);
        cron.now_secs = 0;
        RadarPipeline::new(Radar::new(), dispatcher, cron, router)
    }

    /// Un **tour** : sweep si dû, cron si dû, puis ingestion des issues radar.
    ///
    /// `issues` = issues ouvertes sur le dépôt radar (loop-watcher). Elles sont
    /// normalisées par l'intake puis décidées par le garde.
    pub fn step(
        &mut self,
        sensors: &mut [Box<dyn Sensor>],
        issues: &[Issue],
        tick_secs: u64,
    ) -> LoopReport {
        let mut report = LoopReport::default();

        // 1. Le cron décide quels jobs sont dus (traçabilité avant exécution).
        report.cron_due = self.cron.collect_due().into_iter().map(|(j, _)| j).collect();
        for job in &report.cron_due {
            self.cron.mark_ran(*job, 0);
        }

        // 2. Le dispatcher déclenche le sweep (ou pas).
        if let Tick::Swept(sweep) = self.dispatcher.tick(&mut self.radar, sensors) {
            let ids = sweep.tickets.clone();
            report.tickets = self
                .radar
                .tickets
                .iter()
                .filter(|t| ids.contains(&t.id))
                .cloned()
                .collect();
            report.sweep = Some(*sweep);

            // On route **toute la file pendante**, pas seulement le tour :
            // le plafond de tickets par sweep reporte des tickets au sweep
            // suivant, et ceux-là doivent atteindre leur projet aussi.
            let pending: Vec<Ticket> = self.radar.pending().into_iter().cloned().collect();
            report.routes = self.router.route_all(&pending);
            let refs: Vec<&Ticket> = pending.iter().collect();
            self.radar.mark_routed(&refs);
        }

        // 3. Les issues sur le radar → intake → décision auto/humain.
        for issue in issues {
            match self.intake.ingest(issue) {
                Ok(spec) => {
                    let decision = self.watcher.observe(issue, Some(&spec));
                    report.loop_decisions.push(decision);
                }
                Err(err) => {
                    self.watcher.observe(issue, None);
                    report.intake_errors.push(err);
                }
            }
        }

        // 4. L'horloge avance **après** le travail (le tick dure `tick_secs`).
        self.dispatcher.advance(tick_secs);
        self.cron.advance(tick_secs);
        report
    }

    /// Contenu de la « vue radar » de la HMI (`spec §4`) : file d'attente,
    /// captures par source, tickets du tour.
    pub fn hmi_view(&self) -> HmiView {
        let mut queue: Vec<(String, String, f64, usize)> = self
            .radar
            .watchlist
            .open()
            .iter()
            .map(|c| (c.id.clone(), c.name.clone(), c.priority, c.source_count()))
            .collect();
        queue.sort_by(|a, b| b.2.partial_cmp(&a.2).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.0.cmp(&b.0)));
        let mut by_source: Vec<(String, usize)> = Vec::new();
        for job in CronJob::ALL {
            for kind in job.sensors() {
                let n = self
                    .radar
                    .watchlist
                    .candidates
                    .values()
                    .filter(|c| c.provenance.iter().any(|p| p.source == *kind))
                    .count();
                by_source.push((kind.as_str().to_string(), n));
            }
        }
        HmiView {
            queue,
            by_source,
            tickets_issued: self.radar.ticket_count(),
            sweeps: self.dispatcher.sweeps_done,
            cron: self.cron.table().into_iter().map(|(j, every, last, next)| CronRow {
                job: j.as_str().to_string(),
                every_secs: every,
                last_run_secs: last,
                next,
            }).collect(),
        }
    }

    /// Specs produites (utile aux tests et à l'API).
    pub fn specs(&self) -> &[Spec] {
        &self.intake.specs
    }

    /// Watchlist courante.
    pub fn watchlist(&self) -> &Watchlist {
        &self.radar.watchlist
    }

    /// Routes connues pour un ticket (raccourci de test).
    pub fn route_one(&self, ticket: &Ticket) -> Result<Route, crate::router::Refusal> {
        self.router.route(ticket)
    }
}

/// Ligne de la vue cron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CronRow {
    pub job: String,
    pub every_secs: u64,
    pub last_run_secs: Option<u64>,
    pub next: String,
}

/// Vue radar pour la HMI.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HmiView {
    /// File d'attente : (id, nom, priorité, nb sources), déjà triée.
    pub queue: Vec<(String, String, f64, usize)>,
    /// Captures par source.
    pub by_source: Vec<(String, usize)>,
    pub tickets_issued: usize,
    pub sweeps: u64,
    pub cron: Vec<CronRow>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{Signal, StaticSensor, SensorKind};

    fn signal(url: &str, text: &str, score: f64) -> Signal {
        let mut s = Signal::new(url, url.rsplit('/').next().unwrap(), SensorKind::Inbox);
        s.reference = format!("r:{url}");
        s.text = text.into();
        s.score = Some(score);
        s
    }

    /// Coercition explicite `&StaticSensor -> Box<dyn Sensor>` (les tableaux
    /// littéraux ne se coércent pas élément par élément).
    fn as_sensor(s: &StaticSensor) -> Box<dyn Sensor> {
        Box::new(s.clone())
    }

    #[test]
    fn boucle_complete_signal_vers_route() {
        let mut pipeline = RadarPipeline::demo();
        let mut sensor = StaticSensor::new(
            SensorKind::Inbox,
            vec![
                signal("https://github.com/acme/radar-ui", "l'interface radar crash", 900.0),
                signal("https://github.com/acme/other", "un dépôt quelconque", 2.0),
            ],
        );
        let report = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
        assert!(report.sweep.is_some());
        assert_eq!(report.tickets.len(), 2);
        // Le ticket « radar » est routé vers le projet radar.
        let routed: Vec<&str> = report.routes.routed.iter().map(|r| r.project.as_str()).collect();
        assert!(routed.contains(&"radar"));
        // Le ticket bug est bien classé.
        let bug = report.tickets.iter().find(|t| t.url.contains("radar-ui")).unwrap();
        assert_eq!(bug.kind, crate::rank::TicketKind::Bug);
        // `acme/other` ne correspond à aucun projet : refus explicite, pas silence.
        assert_eq!(report.routes.refused.len(), 1);
        assert_eq!(report.routes.refused[0].1, crate::router::Refusal::NoRoute);
    }

    #[test]
    fn rejeu_ne_produit_pas_de_nouveau_ticket() {
        let mut pipeline = RadarPipeline::demo();
        let make = || {
            StaticSensor::new(
                SensorKind::Inbox,
                vec![signal("https://github.com/acme/radar", "mise à jour de la doc", 10.0)],
            )
        };
        let a = make();
        let r1 = pipeline.step(&mut [as_sensor(&a)], &[], 1);
        assert_eq!(r1.tickets.len(), 1);
        let b = make();
        let r2 = pipeline.step(&mut [as_sensor(&b)], &[], 1);
        assert_eq!(r2.tickets.len(), 0, "rejeu : 0 ticket");
        assert_eq!(pipeline.radar.ticket_count(), 1);
        // Et l'issue identique ne produit pas une seconde spec.
    }

    #[test]
    fn issue_radar_produit_spec_puis_run_auto() {
        let mut pipeline = RadarPipeline::demo();
        let issue = Issue::new(
            7,
            "Le sweep perd des tickets",
            "/bug les tickets émis ne disparaissent plus\n\n## Critères\n- [ ] un rejeu n'émet rien\n",
        );
        let mut empty = StaticSensor::new(SensorKind::Rss, Vec::new());
        let report = pipeline.step(&mut [as_sensor(&empty)], &[issue], 1);
        assert_eq!(pipeline.specs().len(), 1);
        assert_eq!(pipeline.specs()[0].criteria.len(), 1);
        assert_eq!(report.loop_decisions.len(), 1);
        assert!(report.loop_decisions[0].is_auto_run());
    }

    #[test]
    fn issue_sans_critere_est_une_erreur_d_intake() {
        let mut pipeline = RadarPipeline::demo();
        let issue = Issue::new(8, "idée", "/feature ajouter des licornes\n\nplaceholder");
        let mut empty = StaticSensor::new(SensorKind::Rss, Vec::new());
        let report = pipeline.step(&mut [as_sensor(&empty)], &[issue], 1);
        assert_eq!(report.intake_errors.len(), 1);
        assert!(matches!(report.intake_errors[0], IntakeError::NoCriteria { .. }));
        assert!(pipeline.specs().is_empty());
    }

    #[test]
    fn cron_ne_cree_pas_de_tempete() {
        let mut pipeline = RadarPipeline::demo();
        let mut sensor = StaticSensor::new(SensorKind::Inbox, Vec::new());
        // Plusieurs tours rapides : le job drop-zones (toutes les 1 s) est dû
        // une fois par tour, pas cumulé.
        let mut due_counts = Vec::new();
        for _ in 0..5 {
            let r = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
            due_counts.push(r.cron_due.len());
        }
        assert!(due_counts.iter().all(|n| *n <= 3), "plus de jobs dus que de jobs: {due_counts:?}");
        assert!(due_counts[0] >= 1);
        assert!(pipeline.cron.invariant_ok());
    }

    #[test]
    fn vue_hmi_trie_la_file() {
        let mut pipeline = RadarPipeline::demo();
        // 6 candidats, seuls 4 sont promus : 2 restent dans la file d'attente.
        let mut signals = vec![
            signal("https://github.com/a/faible", "x", 1.0),
            signal("https://github.com/a/fort", "y", 1000.0),
        ];
        for i in 0..4 {
            signals.push(signal(&format!("https://github.com/a/mid-{i}"), "z", 100.0));
        }
        let mut sensor = StaticSensor::new(SensorKind::Inbox, signals);
        let _ = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
        let view = pipeline.hmi_view();
        assert_eq!(view.queue.len(), 2, "6 créés - 4 promus = 2 en attente");
        assert_eq!(view.tickets_issued, 4);
        // La file est triée par priorité décroissante.
        for pair in view.queue.windows(2) {
            assert!(pair[0].2 >= pair[1].2);
        }
        assert_eq!(view.cron.len(), 3);
        assert!(!view.by_source.is_empty());
    }

    #[test]
    fn reliquat_du_plafond_est_route_au_sweep_suivant() {
        // Config : 1 seul ticket par sweep, 25 candidats → le reste attend.
        let mut config = RadarConfig::default();
        config.interval_secs = 1;
        config.promote_per_sweep = 25;
        config.tickets_per_sweep = 1;
        let mut pipeline = RadarPipeline::demo();
        pipeline.dispatcher = Dispatcher::new(config, Some(5)).expect("config valide");
        let mut many = StaticSensor::new(
            SensorKind::Inbox,
            (0..5)
                .map(|i| signal(&format!("https://github.com/acme/radar-{i}"), "mise à jour mineure", 10.0))
                .collect(),
        );
        let r1 = pipeline.step(&mut [as_sensor(&many)], &[], 1);
        assert_eq!(r1.tickets.len(), 1);
        assert_eq!(r1.routes.routed.len(), 1);
        assert_eq!(pipeline.radar.pending().len(), 0, "le ticket du tour doit être routé");

        let mut none = StaticSensor::new(SensorKind::Inbox, Vec::new());
        let r2 = pipeline.step(&mut [as_sensor(&none)], &[], 1);
        assert_eq!(r2.tickets.len(), 1, "le sweep suivant écoule le reliquat");
        assert_eq!(r2.routes.routed.len(), 1);
        assert_eq!(pipeline.radar.ticket_count(), 2);
    }

    #[test]
    fn routage_partiel_rapporte_les_refus() {
        let mut pipeline = RadarPipeline::demo();
        let mut sensor = StaticSensor::new(
            SensorKind::Inbox,
            vec![
                signal("https://github.com/acme/radar-x", "l'export cassé", 50.0),
                signal("https://gitlab.com/zzz/bord", "aucun projet pour ça", 20.0),
            ],
        );
        let report = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
        assert_eq!(report.tickets.len(), 2);
        assert_eq!(report.routes.routed.len(), 1);
        assert_eq!(report.routes.refused.len(), 1);
        assert!(!report.is_quiet());
    }

    #[test]
    fn tour_calme_est_quiet() {
        let mut pipeline = RadarPipeline::demo();
        let sensor = StaticSensor::new(SensorKind::Rss, Vec::new());
        // Premier tour : le sweep a lieu (dû), mais rien à émettre.
        let r = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
        assert!(r.is_quiet());
        assert!(r.tickets.is_empty());
    }

    #[test]
    fn rapport_de_boucle_serialisable() {
        let mut pipeline = RadarPipeline::demo();
        let mut sensor = StaticSensor::new(
            SensorKind::Inbox,
            vec![signal("https://github.com/acme/radar-z", "cassé", 5.0)],
        );
        let report = pipeline.step(&mut [as_sensor(&sensor)], &[], 1);
        let json = serde_json::to_string(&report).unwrap();
        let back: LoopReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back.tickets.len(), report.tickets.len());
    }
}

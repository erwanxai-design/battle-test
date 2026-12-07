//! **Journal du RADAR** et boucle de sweep.
//!
//! Le RADAR est un organe de perception : il doit être **auditable**. Chaque
//! sweep produit un [`SweepReport`] sérialisé et des [`RadarEvent`]s. La
//! conversion vers le journal du kernel (`trace`) est faite par
//! [`crate::emit::RadarEmitter`] — kinds dédiés `radar.swept` / `ticket.filed`.
//!
//! Le sweep est **idempotent côté tickets** : un candidat déjà converti n'est
//! jamais re-filé (mémoire `filed`). Relancer la boucle 10 fois ne crée pas 10
//! tickets — propriété D5 transposée au RADAR.

use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

use crate::candidate::{CandidateStatus, IngestReport, Watchlist};
use crate::rank::{to_ticket, RankWeights, Ticket};
use crate::source::{Sensor, SensorKind};

/// Événements du RADAR (journal propre, en plus de `trace`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RadarEvent {
    /// Un capteur a rendu `n` signaux.
    SensorPolled { sensor: String, kind: SensorKind, signals: usize },
    /// Un capteur a échoué (récupérable ou non).
    SensorFailed { sensor: String, detail: String, recoverable: bool },
    /// Ingestion : compteurs du lot.
    Ingested(IngestReport),
    /// Candidats promus en `Ready` par le tri.
    Promoted { ids: Vec<String> },
    /// Ticket émis vers le kernel.
    TicketFiled { id: String, kind: String, candidate: String },
    /// Fin de sweep avec ses compteurs.
    SweepDone {
        sweep: u64,
        signals: usize,
        created: usize,
        merged: usize,
        filtered: usize,
        promoted: usize,
        tickets: usize,
        failures: usize,
    },
}

impl RadarEvent {
    /// Libellé compact pour les journaux (`radar.sensor_failed`…).
    pub fn code(&self) -> &'static str {
        match self {
            RadarEvent::SensorPolled { .. } => "radar.sensor_polled",
            RadarEvent::SensorFailed { .. } => "radar.sensor_failed",
            RadarEvent::Ingested(_) => "radar.ingested",
            RadarEvent::Promoted { .. } => "radar.promoted",
            RadarEvent::TicketFiled { .. } => "radar.ticket_filed",
            RadarEvent::SweepDone { .. } => "radar.sweep_done",
        }
    }
}

/// Rapport sérialisable d'un sweep — la sortie du `cron-sweeper`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SweepReport {
    pub sweep: u64,
    pub started_at: String,
    pub finished_at: String,
    pub sensors_ok: usize,
    pub sensors_failed: usize,
    pub signals: usize,
    pub created: usize,
    pub merged: usize,
    pub filtered: usize,
    pub promoted: usize,
    pub tickets_filed: usize,
    /// Détail par capteur (signaux vus / erreur).
    pub per_sensor: BTreeMap<String, SensorOutcome>,
    /// Tickets émis pendant ce sweep (ids).
    pub tickets: Vec<String>,
    /// Taux de déduplication ∈ [0,1] : merged / signals.
    pub dedup_rate: f64,
}

/// Résultat d'un capteur pour un sweep.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SensorOutcome {
    pub kind: SensorKind,
    pub signals: usize,
    pub error: Option<String>,
    pub recoverable: Option<bool>,
}

impl SweepReport {
    /// Santé du sweep : au moins un capteur OK et aucune dette critique.
    ///
    /// Un sweep où **tous** les capteurs échouent est un incident, pas un
    /// « rien à signaler » (le piège classique du silence).
    pub fn is_healthy(&self) -> bool {
        self.sensors_failed == 0 || self.sensors_ok > 0
    }

    /// Tous les capteurs ont-ils échoué ?
    pub fn total_blackout(&self) -> bool {
        self.sensors_ok == 0 && self.sensors_failed > 0
    }

    /// Ligne de log d'une `SweepDone`.
    pub fn summary(&self) -> String {
        format!(
            "sweep #{} : {} signaux → {} créés, {} fusionnés, {} filtrés, {} promus, {} tickets ({} capteurs KO)",
            self.sweep,
            self.signals,
            self.created,
            self.merged,
            self.filtered,
            self.promoted,
            self.tickets_filed,
            self.sensors_failed
        )
    }
}

/// Configuration de la boucle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct RadarConfig {
    /// Nombre maximum de candidats promus par sweep (le reste attend).
    pub promote_per_sweep: usize,
    /// Nombre maximum de tickets émis par sweep (frein anti-avalanche).
    pub tickets_per_sweep: usize,
    /// Poids du tri.
    pub weights: RankWeights,
    /// Intervalle nominal du dispatcher (20 s — `spec §2`). Sert à refuser
    /// une cadence plus rapide que ce que le corpus autorise.
    pub interval_secs: u64,
}

impl Default for RadarConfig {
    fn default() -> Self {
        RadarConfig {
            promote_per_sweep: 5,
            tickets_per_sweep: 10,
            weights: RankWeights::default(),
            interval_secs: 20,
        }
    }
}

impl RadarConfig {
    /// Valide la configuration (fail-closed) : on refuse zéro ticket par sweep
    /// et une cadence nulle — deux façons silencieuses de désactiver le RADAR.
    pub fn validate(&self) -> Result<(), String> {
        if self.interval_secs == 0 {
            return Err("interval_secs = 0 : boucle infinie".into());
        }
        if self.tickets_per_sweep == 0 {
            return Err("tickets_per_sweep = 0 : RADAR muet".into());
        }
        if self.promote_per_sweep == 0 {
            return Err("promote_per_sweep = 0 : aucun tri".into());
        }
        if self.weights.fresh_hours <= 0.0 {
            return Err("fresh_hours doit être > 0".into());
        }
        Ok(())
    }
}

/// Le RADAR : watchlist + mémoire des tickets émis.
#[derive(Debug, Clone, Default)]
pub struct Radar {
    pub watchlist: Watchlist,
    /// Candidats déjà convertis en ticket (idempotence).
    filed: BTreeSet<String>,
    /// Tickets émis, dans l'ordre.
    pub tickets: Vec<Ticket>,
    /// Tickets déjà routés vers un projet.
    routed: BTreeSet<String>,
    /// Numéro du dernier sweep.
    pub sweep_count: u64,
    /// Événements du dernier sweep (le binaire les imprime / trace).
    pub events: Vec<RadarEvent>,
}

impl Radar {
    pub fn new() -> Self {
        Radar::default()
    }

    /// Nombre de tickets émis.
    pub fn ticket_count(&self) -> usize {
        self.tickets.len()
    }

    /// Un candidat a-t-il déjà donné un ticket ?
    pub fn already_filed(&self, candidate_id: &str) -> bool {
        self.filed.contains(candidate_id)
    }

    /// Tickets en attente de router : émis mais jamais routés.
    ///
    /// Le plafond `tickets_per_sweep` fait grossir cette file : sans elle, le
    /// routage ne verrait que les tickets du dernier sweep et perdrait les
    /// autres en silence.
    pub fn pending(&self) -> Vec<&Ticket> {
        self.tickets
            .iter()
            .filter(|t| !self.routed.contains(&t.id))
            .collect()
    }

    /// Marque des tickets comme routés (idempotent).
    pub fn mark_routed(&mut self, tickets: &[&Ticket]) -> usize {
        let mut n = 0;
        for t in tickets {
            if self.routed.insert(t.id.clone()) {
                n += 1;
            }
        }
        n
    }

    /// **Un sweep** : interroge tous les capteurs, ingère, trie, émet.
    ///
    /// `sensors` est une liste hétérogène derrière `dyn Sensor` : les capteurs
    /// sont injectés, jamais construits ici (testabilité + pas d'I/O).
    pub fn sweep(&mut self, sensors: &mut [Box<dyn Sensor>], config: &RadarConfig) -> SweepReport {
        let started_at = trace::envelope::now_iso();
        self.sweep_count += 1;
        self.events.clear();
        let mut report = SweepReport {
            sweep: self.sweep_count,
            started_at: started_at,
            ..Default::default()
        };

        let mut batch = Vec::new();
        for sensor in sensors.iter_mut() {
            let name = sensor.name().to_string();
            let kind = sensor.kind();
            match sensor.poll() {
                Ok(signals) => {
                    report.sensors_ok += 1;
                    report.per_sensor.insert(
                        name.clone(),
                        SensorOutcome { kind, signals: signals.len(), error: None, recoverable: None },
                    );
                    self.events.push(RadarEvent::SensorPolled { sensor: name, kind, signals: signals.len() });
                    batch.extend(signals);
                }
                Err(err) => {
                    report.sensors_failed += 1;
                    report.per_sensor.insert(
                        name.clone(),
                        SensorOutcome {
                            kind,
                            signals: 0,
                            error: Some(err.detail.clone()),
                            recoverable: Some(err.recoverable),
                        },
                    );
                    self.events.push(RadarEvent::SensorFailed {
                        sensor: name,
                        detail: err.detail.clone(),
                        recoverable: err.recoverable,
                    });
                }
            }
        }

        let ingest = self.watchlist.ingest(&batch);
        report.signals = ingest.signals_seen;
        report.created = ingest.candidates_created;
        report.merged = ingest.candidates_merged;
        report.filtered = ingest.filtered;
        report.dedup_rate = if ingest.signals_seen == 0 {
            0.0
        } else {
            ingest.candidates_merged as f64 / ingest.signals_seen as f64
        };
        self.events.push(RadarEvent::Ingested(ingest));

        // Tri : une baisse de qualité de preuve (capteurs KO) pénalise le lot.
        // La priorité est écrite AUSSI sur les candidats restés ouverts, pour
        // que le tri du sweep suivant parte d'un état homogène.
        let weights = config.weights;
        let failures = report.sensors_failed;
        let rank = |c: &crate::candidate::Candidate| {
            crate::rank::priority(c, 0.0, failures, &weights)
        };
        let open_ids: Vec<String> = self.watchlist.open().iter().map(|c| c.id.clone()).collect();
        for id in open_ids {
            if let Some(c) = self.watchlist.candidates.get_mut(&id) {
                c.priority = rank(c);
            }
        }
        let promoted = self.watchlist.promote_top(config.promote_per_sweep, &rank);
        report.promoted = promoted.len();
        self.events.push(RadarEvent::Promoted { ids: promoted });

        // Émission : uniquement les `Ready` jamais filés, plafonnée.
        let mut ready: Vec<crate::candidate::Candidate> = self
            .watchlist
            .ready()
            .into_iter()
            .filter(|c| !self.filed.contains(&c.id))
            .cloned()
            .collect();
        ready.sort_by(|a, b| {
            b.priority
                .partial_cmp(&a.priority)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.id.cmp(&b.id))
        });
        ready.truncate(config.tickets_per_sweep);
        for candidate in ready {
            let ticket = to_ticket(&candidate);
            self.filed.insert(candidate.id.clone());
            self.events.push(RadarEvent::TicketFiled {
                id: ticket.id.clone(),
                kind: ticket.kind.as_str().into(),
                candidate: candidate.id.clone(),
            });
            report.tickets.push(ticket.id.clone());
            self.tickets.push(ticket);
            if let Some(c) = self.watchlist.candidates.get_mut(&candidate.id) {
                // Le candidat quitte la file ouverte une fois tracé.
                c.status = CandidateStatus::Ready;
            }
        }
        report.tickets_filed = report.tickets.len();

        report.finished_at = trace::envelope::now_iso();
        self.events.push(RadarEvent::SweepDone {
            sweep: report.sweep,
            signals: report.signals,
            created: report.created,
            merged: report.merged,
            filtered: report.filtered,
            promoted: report.promoted,
            tickets: report.tickets_filed,
            failures: report.sensors_failed,
        });
        report
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{SensorError, Signal, StaticSensor};


    fn sig(url: &str, score: f64, source: SensorKind) -> Signal {
        let mut s = Signal::new(url, "outil", source);
        s.reference = format!("ref-{url}");
        s.score = Some(score);
        s
    }

    /// Coercition explicite `&StaticSensor -> Box<dyn Sensor>` (les tableaux
    /// littéraux ne se coércent pas élément par élément).
    fn as_sensor(s: &StaticSensor) -> Box<dyn Sensor> {
        Box::new(s.clone())
    }

    #[test]
    fn sweep_complet_emet_des_tickets_tries() {
        let mut radar = Radar::new();
        let mut s1 = StaticSensor::new(
            SensorKind::GithubSearch,
            vec![
                sig("https://github.com/a/low", 3.0, SensorKind::GithubSearch),
                sig("https://github.com/a/high", 9000.0, SensorKind::GithubSearch),
            ],
        );
        let mut s2 = StaticSensor::new(
            SensorKind::HackerNews,
            vec![sig("https://github.com/a/high", 300.0, SensorKind::HackerNews)],
        );
        let config = RadarConfig::default();
        let report = radar.sweep(&mut [as_sensor(&s1), as_sensor(&s2)], &config);
        assert_eq!(report.sweep, 1);
        assert_eq!(report.sensors_ok, 2);
        assert_eq!(report.signals, 3);
        assert_eq!(report.created, 2);
        assert_eq!(report.merged, 1);
        assert_eq!(report.tickets_filed, 2);
        // Le mieux classé sort en premier.
        assert_eq!(radar.tickets[0].candidate_id, "gh:a/high");
        assert!(report.is_healthy());
        assert!(!report.total_blackout());
        assert!(report.summary().starts_with("sweep #1"));
    }

    #[test]
    fn sweep_idempotent_pas_de_double_ticket() {
        let mut radar = Radar::new();
        let config = RadarConfig::default();
        let make = || {
            let mut s = StaticSensor::new(
                SensorKind::Awesome,
                vec![sig("https://github.com/a/b", 50.0, SensorKind::Awesome)],
            );
            s.cursor = Some("x".into());
            s
        };
        let a = make();
        let r1 = radar.sweep(&mut [as_sensor(&a)], &config);
        assert_eq!(r1.tickets_filed, 1);
        let b = make();
        let r2 = radar.sweep(&mut [as_sensor(&b)], &config);
        assert_eq!(r2.tickets_filed, 0, "un sweep rejoué ne doit pas re-filer");
        assert_eq!(radar.ticket_count(), 1);
        assert!(radar.already_filed("gh:a/b"));
    }

    #[test]
    fn capteur_ko_pénalise_mais_ne_bloque_pas() {
        let mut radar = Radar::new();
        let mut ok = StaticSensor::new(
            SensorKind::Inbox,
            vec![sig("https://github.com/a/keep", 100.0, SensorKind::Inbox)],
        );
        let mut ko = StaticSensor::failing(
            SensorKind::Rss,
            SensorError::new("rss", "timeout 10s", true),
        );
        let config = RadarConfig::default();
        let report = radar.sweep(&mut [as_sensor(&ok), as_sensor(&ko)], &config);
        assert_eq!(report.sensors_failed, 1);
        assert_eq!(report.sensors_ok, 1);
        assert!(report.is_healthy(), "un capteur KO parmi d'autres n'est pas un blackout");
        assert_eq!(report.tickets_filed, 1);
        assert!(radar.events.iter().any(|e| e.code() == "radar.sensor_failed"));
        // La priorité est pénalisée par la panne mais reste ≥ 0.
        let p = radar.tickets[0].priority;
        assert!(p >= 0.0);
    }

    #[test]
    fn blackout_total_detecte() {
        let mut radar = Radar::new();
        let mut a = StaticSensor::failing(SensorKind::Rss, SensorError::new("rss", "503", true));
        let mut b = StaticSensor::failing(SensorKind::Issues, SensorError::new("issues", "403", false));
        let report = radar.sweep(&mut [as_sensor(&a), as_sensor(&b)], &RadarConfig::default());
        assert!(report.total_blackout());
        assert!(!report.is_healthy());
        assert_eq!(report.tickets_filed, 0);
    }

    #[test]
    fn plafond_de_tickets_par_sweep() {
        let mut radar = Radar::new();
        let signals: Vec<Signal> = (0..25)
            .map(|i| sig(&format!("https://github.com/a/r{i}"), i as f64, SensorKind::GithubSearch))
            .collect();
        let mut s = StaticSensor::new(SensorKind::GithubSearch, signals);
        let config = RadarConfig { tickets_per_sweep: 3, promote_per_sweep: 20, ..Default::default() };
        let report = radar.sweep(&mut [as_sensor(&s)], &config);
        assert_eq!(report.tickets_filed, 3);
        // Le sweep suivant écoule la suite sans doublon (les candidats promus
        // mais non filés restent `Ready` : ils constituent le reliquat).
        let mut s2 = StaticSensor::new(SensorKind::GithubSearch, Vec::new());
        let report2 = radar.sweep(
            &mut [as_sensor(&s2)],
            &RadarConfig { tickets_per_sweep: 3, promote_per_sweep: 20, ..Default::default() },
        );
        assert_eq!(report2.tickets_filed, 3);
        assert_eq!(radar.ticket_count(), 6);
        let ids: BTreeSet<&str> = radar.tickets.iter().map(|t| t.id.as_str()).collect();
        assert_eq!(ids.len(), 6, "tickets dupliqués");
    }

    #[test]
    fn pending_ne_contient_que_les_tickets_non_routes() {
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(
            SensorKind::Inbox,
            vec![
                sig("https://github.com/a/1", 10.0, SensorKind::Inbox),
                sig("https://github.com/a/2", 20.0, SensorKind::Inbox),
            ],
        );
        let report = radar.sweep(&mut [as_sensor(&s)], &RadarConfig::default());
        assert_eq!(report.tickets_filed, 2);
        assert_eq!(radar.pending().len(), 2);
        let pending: Vec<Ticket> = radar.pending().into_iter().cloned().collect();
        let refs: Vec<&Ticket> = pending.iter().collect();
        assert_eq!(radar.mark_routed(&refs), 2);
        assert_eq!(radar.pending().len(), 0);
        // Idempotent.
        let pending: Vec<Ticket> = radar.pending().into_iter().cloned().collect();
        let refs: Vec<&Ticket> = pending.iter().collect();
        assert_eq!(radar.mark_routed(&refs), 0);
    }

    #[test]
    fn sweep_vide_est_sain_et_rapporte_zero() {
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(SensorKind::Rss, Vec::new());
        let report = radar.sweep(&mut [as_sensor(&s)], &RadarConfig::default());
        assert_eq!(report.signals, 0);
        assert_eq!(report.dedup_rate, 0.0);
        assert!(report.is_healthy());
    }

    #[test]
    fn config_invalide_refusee() {
        assert!(RadarConfig::default().validate().is_ok());
        assert!(RadarConfig { interval_secs: 0, ..Default::default() }.validate().is_err());
        assert!(RadarConfig { tickets_per_sweep: 0, ..Default::default() }.validate().is_err());
        assert!(RadarConfig { promote_per_sweep: 0, ..Default::default() }.validate().is_err());
        assert!(RadarConfig {
            weights: RankWeights { fresh_hours: 0.0, ..Default::default() },
            ..Default::default()
        }
        .validate()
        .is_err());
    }

    #[test]
    fn rapport_serialisable_pour_le_journal() {
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(
            SensorKind::Inbox,
            vec![sig("https://github.com/a/b", 10.0, SensorKind::Inbox)],
        );
        let report = radar.sweep(&mut [as_sensor(&s)], &RadarConfig::default());
        let json = serde_json::to_string(&report).unwrap();
        assert!(json.contains("\"sweep\":1"));
        let back: SweepReport = serde_json::from_str(&json).unwrap();
        assert_eq!(back, report);
    }
}

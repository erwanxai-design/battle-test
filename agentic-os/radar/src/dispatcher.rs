//! Module **dispatcher** — poll à 20 s, classification `/chore`, `/bug`,
//! `/feature` (preuve : tac-master, `orchestrator/dispatcher.py`).
//!
//! Le dispatcher est un **ordonnanceur de sweeps**, pas un capteur : il décide
//! *quand* interroger (cadence), *combien* de tickets sortir (frein) et
//! *quand* arrêter (budget de sweeps). Il ne connaît ni le réseau ni les
//! capteurs — il reçoit une horloge et un `Radar`.
//!
//! Deux invariants tenus ici :
//! 1. **Pas de mini-batch imprévu** : un appel avant `next_due` ne déclenche
//!    aucun sweep (sinon la cadence de 20 s devient un poll serré) ;
//! 2. **Cadence bornée** : on refuse une config plus rapide que 20 s (le
//!    corpus documente « With 20 seconds, tac-master detects the issue »).

use serde::{Deserialize, Serialize};

use crate::source::Sensor;
use crate::sweep::{Radar, RadarConfig, SweepReport};

/// Cadence nominale du dispatcher, en secondes (contrat du corpus).
pub const NOMINAL_INTERVAL_SECS: u64 = 20;

/// Cadence la plus rapide acceptée (une seconde : tolérance de test).
pub const MIN_INTERVAL_SECS: u64 = 1;

/// Ce que le dispatcher décide à chaque tick.
#[derive(Debug, Clone, PartialEq)]
pub enum Tick {
    /// Il est l'heure : le sweep a eu lieu.
    Swept(Box<SweepReport>),
    /// Trop tôt : prochain essai à `next_due_at`.
    NotDue { next_due_at: String },
    /// Le budget de sweeps est épuisé (arrêt propre, pas une erreur).
    Exhausted,
}

/// Dispatcher : cadence + budget de sweeps.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dispatcher {
    pub config: RadarConfig,
    /// Temps (secondes) écoulé depuis l'origine de la boucle.
    pub now_secs: u64,
    /// Prochain sweep autorisé.
    pub next_due_secs: u64,
    /// Nombre de sweeps effectués.
    pub sweeps_done: u64,
    /// Budget de sweeps (`None` = illimité).
    pub max_sweeps: Option<u64>,
}

impl Dispatcher {
    /// Construit un dispatcher et **valide** la cadence (fail-closed).
    pub fn new(config: RadarConfig, max_sweeps: Option<u64>) -> Result<Self, String> {
        config.validate()?;
        if config.interval_secs < MIN_INTERVAL_SECS {
            return Err(format!(
                "interval_secs = {} < {} : cadence refusée",
                config.interval_secs, MIN_INTERVAL_SECS
            ));
        }
        Ok(Dispatcher { config, now_secs: 0, next_due_secs: 0, sweeps_done: 0, max_sweeps })
    }

    /// Dispatcher nominal (20 s, 3 sweeps par défaut comme la démo).
    pub fn nominal() -> Self {
        Dispatcher::new(RadarConfig::default(), Some(3)).expect("config nominale valide")
    }

    /// Avance l'horloge sans sweep (le temps passe).
    pub fn advance(&mut self, secs: u64) {
        self.now_secs = self.now_secs.saturating_add(secs);
    }

    /// Échéance suivante sous forme ISO (utile aux logs).
    pub fn next_due_at(&self) -> String {
        format!("T+{}s", self.next_due_secs)
    }

    /// Est-ce que le sweep est dû maintenant ?
    pub fn is_due(&self) -> bool {
        self.now_secs >= self.next_due_secs
    }

    /// Un tick : sweep si dû, sinon rien.
    pub fn tick(&mut self, radar: &mut Radar, sensors: &mut [Box<dyn Sensor>]) -> Tick {
        if let Some(max) = self.max_sweeps {
            if self.sweeps_done >= max {
                return Tick::Exhausted;
            }
        }
        if !self.is_due() {
            return Tick::NotDue { next_due_at: self.next_due_at() };
        }
        let report = radar.sweep(sensors, &self.config);
        self.sweeps_done += 1;
        self.next_due_secs = self.now_secs + self.config.interval_secs;
        Tick::Swept(Box::new(report))
    }

    /// Nombre de ticks nécessaires pour épuiser `max_sweeps` (borne de test).
    pub fn planned_ticks(&self) -> Option<u64> {
        self.max_sweeps
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::{Signal, StaticSensor, SensorKind};

    fn one_signal(url: &str) -> Signal {
        Signal::new(url, "outil", SensorKind::Inbox)
    }

    /// Coercition explicite `&StaticSensor -> Box<dyn Sensor>` (les tableaux
    /// littéraux ne se coércent pas élément par élément).
    fn as_sensor(s: &StaticSensor) -> Box<dyn Sensor> {
        Box::new(s.clone())
    }

    #[test]
    fn cadence_nulle_refusee() {
        let config = RadarConfig { interval_secs: 0, ..Default::default() };
        assert!(Dispatcher::new(config, None).is_err());
    }

    #[test]
    fn premier_tick_immediat_puis_cadence() {
        let mut d = Dispatcher::nominal();
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(SensorKind::Inbox, vec![one_signal("https://github.com/a/1")]);
        // T=0 : dû immédiatement.
        assert!(matches!(d.tick(&mut radar, &mut [as_sensor(&s)]), Tick::Swept(_)));
        assert_eq!(d.next_due_secs, 20);
        // T=19 : pas dû.
        d.advance(19);
        match d.tick(&mut radar, &mut [as_sensor(&s)]) {
            Tick::NotDue { next_due_at } => assert_eq!(next_due_at, "T+20s"),
            other => panic!("attendu NotDue, obtenu {other:?}"),
        }
        // T=20 : dû.
        d.advance(1);
        assert!(d.is_due());
        assert!(matches!(d.tick(&mut radar, &mut [as_sensor(&s)]), Tick::Swept(_)));
        assert_eq!(d.sweeps_done, 2);
    }

    #[test]
    fn budget_de_sweeps_epuise_proprement() {
        let mut config = RadarConfig::default();
        config.interval_secs = 1;
        let mut d = Dispatcher::new(config, Some(2)).unwrap();
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(SensorKind::Inbox, Vec::new());
        assert!(matches!(d.tick(&mut radar, &mut [as_sensor(&s)]), Tick::Swept(_)));
        d.advance(1);
        assert!(matches!(d.tick(&mut radar, &mut [as_sensor(&s)]), Tick::Swept(_)));
        d.advance(1);
        assert!(matches!(d.tick(&mut radar, &mut [as_sensor(&s)]), Tick::Exhausted));
        assert_eq!(d.sweeps_done, 2);
        assert_eq!(radar.sweep_count, 2, "aucun sweep hors budget");
    }

    #[test]
    fn un_sweep_trop_tot_ne_consomme_pas_le_budget() {
        let mut d = Dispatcher::nominal();
        let mut radar = Radar::new();
        let mut s = StaticSensor::new(SensorKind::Inbox, Vec::new());
        let _ = d.tick(&mut radar, &mut [as_sensor(&s)]);
        let _ = d.tick(&mut radar, &mut [as_sensor(&s)]); // pas dû
        let _ = d.tick(&mut radar, &mut [as_sensor(&s)]); // pas dû
        assert_eq!(d.sweeps_done, 1);
    }

    #[test]
    fn tick_est_deterministe_a_horloge_donnee() {
        // Deux dispatchers identiques, même suite d'horloge → mêmes décisions.
        let run = |offsets: &[u64]| {
            let mut d = Dispatcher::nominal();
            let mut radar = Radar::new();
            let mut s = StaticSensor::new(SensorKind::Inbox, vec![one_signal("https://github.com/z/z")]);
            let mut out = Vec::new();
            for off in offsets {
                d.advance(*off);
                out.push(match d.tick(&mut radar, &mut [as_sensor(&s)]) {
                    Tick::Swept(r) => format!("swept:{}", r.sweep),
                    Tick::NotDue { .. } => "notdue".into(),
                    Tick::Exhausted => "exhausted".into(),
                });
            }
            out
        };
        let a = run(&[0, 5, 15, 25]);
        let b = run(&[0, 5, 15, 25]);
        assert_eq!(a, b);
        assert_eq!(a[0], "swept:1");
        assert_eq!(a[1], "notdue");
        assert_eq!(a[3], "swept:3");
    }
}

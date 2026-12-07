//! Module **cron-sweeper** — veille planifiée (news, drop-zones), preuve :
//! `disler/pi-durable-news-agent`, « a **proactive** pi-durable news agent
//! that **sweeps on a cron tick** ».
//!
//! Différence avec le [`crate::dispatcher`] : le dispatcher cadence un sweep
//! *continu* ; le cron-sweeper gère des **jobs planifiés** de natures
//! différentes, avec des échéances indépendantes :
//!
//! | job         | cadence    | rôle                                        |
//! |-------------|------------|---------------------------------------------|
//! | `news`      | 6 h        | veille hors-GitHub (RSS, HN, blogs)         |
//! | `drop-zones`| 15 min     | dépôts locaux (`inbox.jsonl`, `inbox/`)     |
//! | `github`    | 24 h       | search + trending (quota d'API serré)       |
//!
//! Deux garanties :
//! - **échéance indépendante** : un job lent ne décale pas les autres ;
//! - **aucun raté silencieux** : un job en retard est *rattrapé* une fois (pas
//!   N fois — pas de tempête de rattrapage), et le retard est rapporté.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::source::SensorKind;

/// Nom logique d'un job du cron.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CronJob {
    /// Veille presse / blogs / HN.
    News,
    /// Dépôts locaux (inbox.jsonl, dossiers de drop).
    DropZones,
    /// Search + trending GitHub.
    Github,
}

impl CronJob {
    pub const ALL: [CronJob; 3] = [CronJob::News, CronJob::DropZones, CronJob::Github];

    pub fn as_str(self) -> &'static str {
        match self {
            CronJob::News => "news",
            CronJob::DropZones => "drop-zones",
            CronJob::Github => "github",
        }
    }

    /// Capteurs associés (le job agrège plusieurs sources).
    pub fn sensors(self) -> &'static [SensorKind] {
        match self {
            CronJob::News => &[SensorKind::Rss, SensorKind::HackerNews],
            CronJob::DropZones => &[SensorKind::Inbox],
            CronJob::Github => &[SensorKind::GithubSearch, SensorKind::GithubTrending, SensorKind::Awesome],
        }
    }

    /// Cadence par défaut, en secondes.
    pub fn default_every_secs(self) -> u64 {
        match self {
            CronJob::News => 6 * 3600,
            CronJob::DropZones => 15 * 60,
            CronJob::Github => 24 * 3600,
        }
    }
}

/// Planification d'un job.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Schedule {
    pub job: CronJob,
    pub every_secs: u64,
    /// Prochaine échéance (temps de la boucle, en secondes).
    pub next_due_secs: u64,
    /// Dernière exécution effective.
    pub last_run_secs: Option<u64>,
    /// Nombre de déclenchements.
    pub runs: u64,
}

impl Schedule {
    pub fn new(job: CronJob, every_secs: u64) -> Self {
        Schedule { job, every_secs, next_due_secs: 0, last_run_secs: None, runs: 0 }
    }
}

/// Événement de cron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum CronEvent {
    Due { job: CronJob, at_secs: u64, late_secs: u64 },
    Ran { job: CronJob, at_secs: u64, signals: usize },
}

/// Planificateur de jobs.
#[derive(Debug, Clone)]
pub struct CronSweeper {
    pub now_secs: u64,
    schedules: BTreeMap<CronJob, Schedule>,
    /// Événements du dernier tick.
    pub events: Vec<CronEvent>,
}

impl Default for CronSweeper {
    fn default() -> Self {
        let mut sweeper = CronSweeper { now_secs: 0, schedules: BTreeMap::new(), events: Vec::new() };
        for job in CronJob::ALL {
            sweeper.schedules.insert(job, Schedule::new(job, job.default_every_secs()));
        }
        sweeper
    }
}

impl CronSweeper {
    /// Planificateur avec des cadences personnalisées (tests, réglages).
    pub fn with_intervals(intervals: &[(CronJob, u64)]) -> Self {
        let mut sweeper = CronSweeper::default();
        for (job, every) in intervals {
            sweeper.schedules.insert(*job, Schedule::new(*job, (*every).max(1)));
        }
        sweeper
    }

    /// Les jobs dus à `now` (ordre canonique, déterministe).
    pub fn due(&self) -> Vec<(CronJob, u64)> {
        self.schedules
            .values()
            .filter(|s| self.now_secs >= s.next_due_secs)
            .map(|s| (s.job, self.now_secs.saturating_sub(s.next_due_secs)))
            .collect()
    }

    /// Avance l'horloge.
    pub fn advance(&mut self, secs: u64) {
        self.now_secs = self.now_secs.saturating_add(secs);
    }

    /// Marque un job comme exécuté à `now`.
    ///
    /// Si le job est exécuté à l'heure, le rendez-vous suivant reste **aligné
    /// sur la grille** (`next + every`). S'il est en retard, on repart de `now`
    /// (`now + every`) : une exécution rattrape tout le retard, et on ne
    /// re-déclenche pas immédiatement (`next > now` toujours).
    pub fn mark_ran(&mut self, job: CronJob, signals: usize) -> Option<u64> {
        let now = self.now_secs;
        let schedule = self.schedules.get_mut(&job)?;
        schedule.last_run_secs = Some(now);
        schedule.runs += 1;
        let late = now.saturating_sub(schedule.next_due_secs);
        let base = schedule.next_due_secs.max(now);
        schedule.next_due_secs = base.saturating_add(schedule.every_secs);
        self.events.push(CronEvent::Ran { job, at_secs: now, signals });
        Some(late)
    }

    /// Enregistre les échéances avant exécution (pour la trace).
    pub fn collect_due(&mut self) -> Vec<(CronJob, u64)> {
        let due = self.due();
        for (job, late) in &due {
            self.events.push(CronEvent::Due { job: *job, at_secs: self.now_secs, late_secs: *late });
        }
        due
    }

    /// Vue lisible de la grille (`cron-sweeper` pour la HMI).
    pub fn table(&self) -> Vec<(CronJob, u64, Option<u64>, String)> {
        self.schedules
            .values()
            .map(|s| {
                (
                    s.job,
                    s.every_secs,
                    s.last_run_secs,
                    format!("prochain: T+{}s", s.next_due_secs),
                )
            })
            .collect()
    }

    /// Les échéances sont-elles toutes cohérentes ? (garde d'invariant)
    ///
    /// Un job doit avoir une cadence non nulle, et un job exécuté doit avoir
    /// une date de dernière exécution.
    pub fn invariant_ok(&self) -> bool {
        self.schedules
            .values()
            .all(|s| s.every_secs > 0 && (s.runs == 0 || s.last_run_secs.is_some()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trois_jobs_et_cadences_du_corpus() {
        assert_eq!(CronJob::ALL.len(), 3);
        assert_eq!(CronJob::News.default_every_secs(), 6 * 3600);
        assert_eq!(CronJob::DropZones.default_every_secs(), 900);
        assert_eq!(CronJob::Github.default_every_secs(), 86400);
        assert_eq!(CronJob::News.sensors(), &[SensorKind::Rss, SensorKind::HackerNews]);
    }

    #[test]
    fn premier_tick_tout_est_du() {
        let sweeper = CronSweeper::default();
        assert_eq!(sweeper.due().len(), 3);
        // Ordre déterministe (BTreeMap sur l'enum).
        let jobs: Vec<CronJob> = sweeper.due().into_iter().map(|(j, _)| j).collect();
        assert_eq!(jobs, vec![CronJob::News, CronJob::DropZones, CronJob::Github]);
        assert!(sweeper.invariant_ok());
    }

    #[test]
    fn echeances_independantes() {
        let mut c = CronSweeper::default();
        c.mark_ran(CronJob::DropZones, 4);
        // Drop-zones reparti à 900 s ; les autres sont toujours dus.
        c.advance(60);
        let due: Vec<CronJob> = c.due().into_iter().map(|(j, _)| j).collect();
        assert_eq!(due, vec![CronJob::News, CronJob::Github]);
        c.advance(840);
        let due: Vec<CronJob> = c.due().into_iter().map(|(j, _)| j).collect();
        assert!(due.contains(&CronJob::DropZones));
    }

    #[test]
    fn pas_de_tempete_de_rattrapage() {
        let mut c = CronSweeper::with_intervals(&[(CronJob::DropZones, 60)]);
        c.mark_ran(CronJob::DropZones, 0); // prochain : T+60
        // 10 minutes de downtime : 10 échéances manquées (60, 120, …, 600).
        c.advance(600);
        assert_eq!(c.due().len(), 3, "les trois jobs doivent être dus");
        let late = c.mark_ran(CronJob::DropZones, 0).unwrap();
        assert_eq!(late, 540, "retard = 600 - 60");
        // Une seule exécution rattrape le retard, et on repart de maintenant :
        // le job n'est plus dû tant que la cadence n'est pas réécoulée.
        let due: Vec<CronJob> = c.due().into_iter().map(|(j, _)| j).collect();
        assert!(!due.contains(&CronJob::DropZones), "le cron a rattrapé 10 fois au lieu d'une");
        c.advance(59);
        let due: Vec<CronJob> = c.due().into_iter().map(|(j, _)| j).collect();
        assert!(!due.contains(&CronJob::DropZones));
        c.advance(1);
        let due: Vec<CronJob> = c.due().into_iter().map(|(j, _)| j).collect();
        assert!(due.contains(&CronJob::DropZones));
    }

    #[test]
    fn retard_rapporte_pour_la_trace() {
        let mut c = CronSweeper::with_intervals(&[(CronJob::News, 100)]);
        c.advance(250);
        let due = c.collect_due();
        let late = due.iter().find(|(j, _)| *j == CronJob::News).unwrap().1;
        assert_eq!(late, 250);
        let late_after = c.mark_ran(CronJob::News, 12).unwrap();
        assert_eq!(late_after, 250);
        assert!(c.events.iter().any(|e| matches!(e, CronEvent::Due { late_secs, .. } if *late_secs > 0)));
        assert!(c.events.iter().any(|e| matches!(e, CronEvent::Ran { signals: 12, .. })));
    }

    #[test]
    fn grille_lisible_pour_la_hmi() {
        let mut c = CronSweeper::default();
        c.mark_ran(CronJob::Github, 30);
        let table = c.table();
        assert_eq!(table.len(), 3);
        let github = table.iter().find(|(j, ..)| *j == CronJob::Github).unwrap();
        assert_eq!(github.2, Some(0));
        assert!(github.3.starts_with("prochain: T+"));
    }

    #[test]
    fn horloge_monotone_meme_en_depassement() {
        let mut c = CronSweeper::default();
        c.advance(u64::MAX / 2);
        c.advance(u64::MAX / 2);
        c.advance(10); // saturation, pas de panique
        assert_eq!(c.now_secs, u64::MAX);
        // Les trois jobs sont dus, très en retard.
        assert_eq!(c.due().len(), 3);
        let late = c.mark_ran(CronJob::News, 0).unwrap();
        assert!(late > 0);
        assert!(c.invariant_ok());
    }
}

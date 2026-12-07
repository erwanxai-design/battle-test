//! **Émission vers le journal du kernel** — la frontière I/O du RADAR.
//!
//! Le RADAR calcule ; l'émetteur écrit. Cette séparation permet de tester le
//! moteur sans disque, et de brancher plus tard un transport MCP/HTTP (Phase 4
//! du ROADMAP) sans toucher au moteur.
//!
//! Deux événements sortent d'un sweep :
//! - `ticket.filed` — **par ticket** (le kernel consomme des tickets typés ;
//!   `idempotencyKey = radar:<id du ticket>` ⇒ rejouer un sweep n'écrit rien) ;
//! - `radar.swept` — **un par sweep** (le tableau de bord HMI lit le rapport ;
//!   `idempotencyKey = radar:sweep:<n>`).
//!
//! Un échec d'écriture est **remonté**, jamais avalé : un RADAR qui n'arrive
//! pas à déposer ses tickets doit être visiblement en panne (fail-closed).

use std::io;

use serde_json::json;
use trace::envelope::{Actor, BudgetSnapshot};
use trace::{EventKind, TraceJournal};

use crate::rank::Ticket;
use crate::sweep::{Radar, RadarEvent, SweepReport};

/// Résultat d'une émission (compté pour la preuve d'idempotence).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EmitOutcome {
    pub tickets_filed: usize,
    pub tickets_skipped_duplicate: usize,
    pub sweep_recorded: bool,
}

/// Rôle de l'acteur dans le journal (`radar` = perception).
pub const RADAR_ROLE: &str = "radar";

/// Émetteur : encapsule le journal et l'identité de la machine.
pub struct RadarEmitter<'a> {
    pub journal: &'a mut TraceJournal,
    pub machine: String,
    pub level: String,
}

impl<'a> RadarEmitter<'a> {
    pub fn new(journal: &'a mut TraceJournal, machine: &str, level: &str) -> Self {
        RadarEmitter { journal, machine: machine.into(), level: level.into() }
    }

    fn actor(&self) -> Actor {
        Actor {
            session: "radar".into(),
            role: RADAR_ROLE.into(),
            level: self.level.clone(),
        }
    }

    /// Clé d'idempotence d'un ticket — **stable**, donc un rejeu n'écrit pas.
    pub fn ticket_key(ticket_id: &str) -> String {
        format!("radar:{ticket_id}")
    }

    /// Payload de `ticket.filed` (schéma minimal, contrat du kernel).
    pub fn ticket_payload(ticket: &Ticket) -> serde_json::Value {
        json!({
            "ticket_id": ticket.id,
            "candidate_id": ticket.candidate_id,
            "kind": ticket.kind.as_str(),
            "command": ticket.kind.command(),
            "title": ticket.title,
            "url": ticket.url,
            "summary": ticket.summary,
            "priority": ticket.priority,
            "sources": ticket.sources.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            "labels": ticket.labels,
            "phase": 4,
            "schema_version": crate::CONTRACT_VERSION,
        })
    }

    /// Écrit un ticket. Rend `Ok(true)` si écrit, `Ok(false)` si le journal
    /// l'avait déjà (idempotence native de `TraceJournal`).
    pub fn file_ticket(
        &mut self,
        ticket: &Ticket,
        budget: BudgetSnapshot,
    ) -> io::Result<bool> {
        let written = self.journal.record(
            &self.machine,
            &self.actor(),
            EventKind::TicketFiled.as_str(),
            Self::ticket_payload(ticket),
            &Self::ticket_key(&ticket.id),
            budget,
        )?;
        Ok(written.is_some())
    }

    /// Écrit le rapport de sweep (payload = rapport complet + compteurs).
    pub fn record_sweep(&mut self, report: &SweepReport, budget: BudgetSnapshot) -> io::Result<bool> {
        let payload = serde_json::to_value(report).map_err(io::Error::other)?;
        let key = format!("radar:sweep:{}", report.sweep);
        let written = self.journal.record(
            &self.machine,
            &self.actor(),
            EventKind::RadarSwept.as_str(),
            payload,
            &key,
            budget,
        )?;
        Ok(written.is_some())
    }

    /// Émet les tickets **du sweep** (référencés par `report.tickets`) puis le
    /// rapport de sweep.
    ///
    /// Prend `&Radar` entier : c'est la seule façon sûre de retrouver les
    /// tickets du tour sans que l'appelant détienne un emprunt concurrent sur
    /// le même moteur. Les doublons sont comptés (rejeu attendu), pas traités
    /// comme des erreurs.
    pub fn emit(
        &mut self,
        radar: &Radar,
        report: &SweepReport,
        budget: BudgetSnapshot,
    ) -> io::Result<EmitOutcome> {
        let mut outcome = EmitOutcome::default();
        for ticket in radar.tickets.iter().filter(|t| report.tickets.contains(&t.id)) {
            if self.file_ticket(ticket, budget.clone())? {
                outcome.tickets_filed += 1;
            } else {
                outcome.tickets_skipped_duplicate += 1;
            }
        }
        outcome.sweep_recorded = self.record_sweep(report, budget)?;
        Ok(outcome)
    }

    /// Compte les `ticket.filed` du journal (preuve d'idempotence côté test).
    pub fn filed_in_journal(&self) -> usize {
        self.journal
            .entries()
            .iter()
            .filter(|e| e.event == EventKind::TicketFiled.as_str())
            .count()
    }
}

/// Traduit les [`RadarEvent`]s d'un sweep en lignes lisibles pour les logs.
///
/// (Les événements structurés restent dans le `SweepReport` ; ceci est le
/// rendu humain, utilisé par le binaire `meta-radar` et les tests.)
pub fn render_event(event: &RadarEvent) -> String {
    match event {
        RadarEvent::SensorPolled { sensor, signals, .. } => {
            format!("  · capteur {sensor:<16} {signals:>3} signaux")
        }
        RadarEvent::SensorFailed { sensor, detail, recoverable } => {
            let tag = if *recoverable { "récupérable" } else { "définitif" };
            format!("  ! capteur {sensor:<16} ÉCHEC ({tag}) : {detail}")
        }
        RadarEvent::Ingested(r) => format!(
            "  · ingestion : {} signaux → {} créés, {} fusionnés, {} filtrés, {} doublons",
            r.signals_seen, r.candidates_created, r.candidates_merged, r.filtered, r.duplicates_within_batch
        ),
        RadarEvent::Promoted { ids } => format!("  · promus : {}", ids.len()),
        RadarEvent::TicketFiled { id, kind, candidate } => {
            format!("  → ticket {id} [{kind}] depuis {candidate}")
        }
        RadarEvent::SweepDone { sweep, tickets, failures, .. } => {
            format!("  = sweep #{sweep} terminé : {tickets} tickets, {failures} capteur(s) KO")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::Watchlist;
    use crate::rank::to_ticket;
    use crate::source::{Sensor, SensorKind, Signal, StaticSensor};
    use crate::sweep::{Radar, RadarConfig};


    fn tmp_path(name: &str) -> std::path::PathBuf {
        let mut p = std::env::temp_dir();
        p.push(format!("radar-emit-{}-{name}.jsonl", std::process::id()));
        let _ = std::fs::remove_file(&p);
        p
    }

    fn budget() -> BudgetSnapshot {
        BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 90 }
    }

    fn demo_ticket() -> Ticket {
        let mut wl = Watchlist::default();
        let mut s = Signal::new("https://github.com/acme/fixer", "acme/fixer", SensorKind::GithubSearch);
        s.reference = "r1".into();
        s.text = "l'outil crash en production".into();
        wl.ingest(&[s]);
        wl.mark_ready("gh:acme/fixer", 4.0);
        let c = wl.candidates["gh:acme/fixer"].clone();
        to_ticket(&c)
    }

    /// Coercition explicite `&StaticSensor -> Box<dyn Sensor>` (les tableaux
    /// littéraux ne se coércent pas élément par élément).
    fn as_sensor(s: &StaticSensor) -> Box<dyn Sensor> {
        Box::new(s.clone())
    }

    #[test]
    fn ticket_filed_puis_idempotent() {
        let path = tmp_path("ticket");
        let mut journal = TraceJournal::open(&path).unwrap();
        let ticket = demo_ticket();
        let mut emitter = RadarEmitter::new(&mut journal, "m1", "A1");

        assert!(emitter.file_ticket(&ticket, budget()).unwrap());
        // Rejeu : même clé → pas de seconde ligne.
        assert!(!emitter.file_ticket(&ticket, budget()).unwrap());
        assert_eq!(emitter.filed_in_journal(), 1);

        let entry = &emitter.journal.entries()[0];
        assert_eq!(entry.event, "ticket.filed");
        assert_eq!(entry.idempotency_key, format!("radar:{}", ticket.id));
        assert_eq!(entry.actor.role, "radar");
        assert_eq!(entry.payload["kind"], "bug");
        assert_eq!(entry.payload["command"], "/bug");
        assert_eq!(entry.payload["phase"], 4);
        assert_eq!(entry.payload["schema_version"], crate::CONTRACT_VERSION);
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn sweep_complet_emet_tickets_et_rapport() {
        let path = tmp_path("sweep");
        let mut journal = TraceJournal::open(&path).unwrap();
        let mut radar = Radar::new();
        let mut sensor = StaticSensor::new(
            SensorKind::Inbox,
            vec![
                Signal::new("https://github.com/a/one", "one", SensorKind::Inbox),
                Signal::new("https://github.com/a/two", "two", SensorKind::Inbox),
            ],
        );
        let report = radar.sweep(&mut [as_sensor(&sensor)], &RadarConfig::default());
        let mut emitter = RadarEmitter::new(&mut journal, "m1", "A1");
        let outcome = emitter.emit(&radar, &report, budget()).unwrap();
        assert_eq!(outcome.tickets_filed, 2);
        assert!(outcome.sweep_recorded);
        assert_eq!(emitter.filed_in_journal(), 2);

        let events: Vec<&str> = emitter.journal.entries().iter().map(|e| e.event.as_str()).collect();
        assert_eq!(events[events.len() - 1], "radar.swept");
        let swept = emitter.journal.entries().last().unwrap();
        assert_eq!(swept.payload["sweep"], 1);
        assert!(swept.payload["per_sensor"].is_object());

        // Chaîne intacte après émission.
        assert!(emitter.journal.verify_chain());
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn reprise_apres_crash_ne_duplique_pas() {
        let path = tmp_path("crash");
        let ticket = demo_ticket();
        {
            let mut journal = TraceJournal::open(&path).unwrap();
            let mut emitter = RadarEmitter::new(&mut journal, "m1", "A1");
            assert!(emitter.file_ticket(&ticket, budget()).unwrap());
        }
        // « Redémarrage » : journal rouvert depuis le disque.
        {
            let mut journal = TraceJournal::open(&path).unwrap();
            let mut emitter = RadarEmitter::new(&mut journal, "m1", "A1");
            assert!(!emitter.file_ticket(&ticket, budget()).unwrap());
            assert_eq!(emitter.filed_in_journal(), 1);
        }
        let _ = std::fs::remove_file(&path);
    }

    #[test]
    fn echec_d_ecriture_est_remonte() {
        // Le journal s'ouvre (il ne crée le fichier qu'à la première écriture),
        // puis le répertoire disparaît : l'émission doit échouer visiblement.
        let dir = std::env::temp_dir().join(format!("radar-emit-fail-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("journal.jsonl");
        let mut journal = TraceJournal::open(&path).unwrap();
        std::fs::remove_dir_all(&dir).unwrap();
        let mut emitter = RadarEmitter::new(&mut journal, "m1", "A1");
        assert!(
            emitter.file_ticket(&demo_ticket(), budget()).is_err(),
            "une écriture impossible doit remonter une erreur"
        );
    }

    #[test]
    fn rendu_humain_des_evenements() {
        let ev = RadarEvent::SensorFailed {
            sensor: "rss".into(),
            detail: "timeout".into(),
            recoverable: true,
        };
        let line = render_event(&ev);
        assert!(line.contains("rss"));
        assert!(line.contains("récupérable"));
    }
}

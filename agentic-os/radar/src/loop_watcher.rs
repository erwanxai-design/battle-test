//! Module **loop-watcher** — les issues ouvertes **sur le RADAR lui-même**
//! déclenchent des runs d'auto-amélioration (preuve : tac-master, « Issues
//! filed on **this** repo trigger self-improvement runs »).
//!
//! C'est la pièce qui ferme la boucle : le RADAR observe le monde, mais il
//! s'observe **aussi lui-même**. Toute issue sur le dépôt du radar devient un
//! run auto, à une condition : le **garde** doit passer.
//!
//! Le garde est le point de sécurité du module :
//! - une issue étiquetée `no-auto`, `question` ou `blocked` reste humaine ;
//! - une issue sans critère d'acceptation ne peut pas être auto-exécutée (on
//!   ne sait pas quand s'arrêter) ;
//! - un plafond de runs par fenêtre évite l'emballement (une boucle qui
//!   s'auto-améliore sans frein est un incident, pas une feature).
//!
//! Sans le garde, ce module est exactement le « runaway self-improvement » que
//! la doctrine interdit.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::intake::{Issue, Spec};
use crate::rank::TicketKind;

/// Étiquettes qui **ferment** l'auto-run (préséance humaine).
pub const BLOCKING_LABELS: &[&str] = &["question", "blocked", "wontfix", "no-auto", "discussion", "rfc"];

/// Étiquettes qui **ouvrent** l'auto-run même sans marqueur explicite.
pub const AUTO_LABELS: &[&str] = &["auto", "auto-run", "self-improve", "radar"];

/// Décision du watcher.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Decision {
    /// Run auto déclenché.
    AutoRun { issue: u64, spec_id: String, kind: TicketKind },
    /// Issue laissée à l'humain, avec motif.
    Human { issue: u64, reason: String },
    /// Déjà déclenchée (idempotence).
    AlreadyRan { issue: u64 },
}

impl Decision {
    pub fn is_auto_run(&self) -> bool {
        matches!(self, Decision::AutoRun { .. })
    }
}

/// Garde de l'auto-run.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LoopGuard {
    /// Runs auto autorisés par fenêtre.
    pub max_runs: usize,
    /// Natures auto-exécutables (un `research` n'a pas de test de fin).
    pub allowed_kinds: Vec<TicketKind>,
}

impl Default for LoopGuard {
    fn default() -> Self {
        LoopGuard {
            max_runs: 3,
            // Un research n'a pas de critère de terminaison exécutable : il
            // reste humain. Bug/chore/feature peuvent s'auto-exécuter.
            allowed_kinds: vec![TicketKind::Bug, TicketKind::Chore, TicketKind::Feature],
        }
    }
}

/// Le loop-watcher.
#[derive(Debug, Clone)]
pub struct LoopWatcher {
    pub guard: LoopGuard,
    /// Issues déjà traitées → décision (mémoire de fenêtre).
    seen: BTreeMap<u64, Decision>,
    /// Runs auto consommés dans la fenêtre courante.
    pub runs_in_window: usize,
}

impl Default for LoopWatcher {
    fn default() -> Self {
        LoopWatcher::new(LoopGuard::default())
    }
}

impl LoopWatcher {
    pub fn new(guard: LoopGuard) -> Self {
        LoopWatcher { guard, seen: BTreeMap::new(), runs_in_window: 0 }
    }

    /// Remet le compteur de fenêtre à zéro (nouvelle période).
    pub fn new_window(&mut self) {
        self.runs_in_window = 0;
    }

    /// Examine une issue et décide.
    ///
    /// `spec` = résultat de l'intake (None = l'intake a refusé : l'issue n'est
    /// pas exécutable telle quelle).
    pub fn observe(&mut self, issue: &Issue, spec: Option<&Spec>) -> Decision {
        if let Some(previous) = self.seen.get(&issue.number) {
            return match previous {
                Decision::AutoRun { .. } => Decision::AlreadyRan { issue: issue.number },
                other => other.clone(),
            };
        }

        let decision = self.decide(issue, spec);
        self.seen.insert(issue.number, decision.clone());
        if decision.is_auto_run() {
            self.runs_in_window += 1;
        }
        decision
    }

    fn decide(&self, issue: &Issue, spec: Option<&Spec>) -> Decision {
        let human = |reason: &str| Decision::Human { issue: issue.number, reason: reason.into() };

        // 1. Préséance humaine.
        for label in &issue.labels {
            let l = label.to_ascii_lowercase();
            if BLOCKING_LABELS.contains(&l.as_str()) {
                return human(&format!("étiquette bloquante `{}`", l));
            }
        }

        // 2. Le plafond de fenêtre.
        if self.runs_in_window >= self.guard.max_runs {
            return human("plafond de runs auto atteint pour la fenêtre");
        }

        // 3. Spec exécutable obligatoire.
        let Some(spec) = spec else {
            return human("l'intake a refusé l'issue : pas de spec exécutable");
        };
        if spec.criteria.is_empty() {
            return human("spec sans critère d'acceptation");
        }

        // 4. Nature autorisée.
        if !self.guard.allowed_kinds.contains(&spec.kind) {
            return human(&format!("nature `{}` non auto-exécutable", spec.kind.as_str()));
        }

        // 5. Marquage : par défaut, une issue sur le dépôt radar **est** une
        //    demande d'amélioration (contrat tac-master). Une étiquette
        //    `auto`/`self-improve` le confirme explicitement ; sans elle, le
        //    run reste autorisé mais la décision est la même — le blocage vient
        //    toujours des étiquettes de `BLOCKING_LABELS`.
        Decision::AutoRun {
            issue: issue.number,
            spec_id: spec.id.clone(),
            kind: spec.kind,
        }
    }

    /// L'issue est-elle explicitement marquée pour l'auto-run ?
    pub fn is_marked(issue: &Issue) -> bool {
        issue
            .labels
            .iter()
            .any(|l| AUTO_LABELS.contains(&l.to_ascii_lowercase().as_str()))
    }

    /// Décisions prises (pour la trace / la vue radar).
    pub fn decisions(&self) -> Vec<(u64, Decision)> {
        self.seen.iter().map(|(k, v)| (*k, v.clone())).collect()
    }

    /// Nombre de runs auto déclenchés.
    pub fn auto_runs(&self) -> usize {
        self.seen.values().filter(|d| d.is_auto_run()).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intake::Intake;

    fn spec_for(number: u64, command: &str, criteria: &str) -> (Issue, Spec) {
        let body = format!("{command} quelque chose\n\n- [ ] {criteria}");
        let issue = Issue::new(number, "améliorer", &body);
        let mut intake = Intake::new();
        let spec = intake.ingest(&issue).unwrap();
        (issue, spec)
    }

    #[test]
    fn issue_radar_avec_spec_declenche_un_run_auto() {
        let mut w = LoopWatcher::default();
        let (mut issue, spec) = spec_for(101, "/bug", "le sweep ne perd plus de tickets");
        assert!(!LoopWatcher::is_marked(&issue));
        issue.labels.push("self-improve".into());
        assert!(LoopWatcher::is_marked(&issue));
        let d = w.observe(&issue, Some(&spec));
        assert!(d.is_auto_run());
        assert_eq!(w.auto_runs(), 1);
    }

    #[test]
    fn etiquette_bloquante_reste_humaine() {
        let mut w = LoopWatcher::default();
        let (mut issue, spec) = spec_for(102, "/feature", "un truc");
        issue.labels.push("question".into());
        match w.observe(&issue, Some(&spec)) {
            Decision::Human { reason, .. } => assert!(reason.contains("question")),
            other => panic!("attendu Human, obtenu {other:?}"),
        }
        assert_eq!(w.auto_runs(), 0);
    }

    #[test]
    fn sans_spec_pas_de_run() {
        let mut w = LoopWatcher::default();
        let issue = Issue::new(103, "idée vague", "pas de commande ni critère");
        // L'intake refuse → spec None.
        let mut intake = Intake::new();
        assert!(intake.ingest(&issue).is_err());
        match w.observe(&issue, None) {
            Decision::Human { reason, .. } => assert!(reason.contains("intake")),
            other => panic!("attendu Human, obtenu {other:?}"),
        }
    }

    #[test]
    fn research_reste_humain() {
        let mut w = LoopWatcher::default();
        let (issue, spec) = spec_for(104, "/research", "une recommandation argumentée");
        assert_eq!(spec.kind, TicketKind::Research);
        assert!(matches!(w.observe(&issue, Some(&spec)), Decision::Human { .. }));
    }

    #[test]
    fn plafond_de_runs_par_fenetre() {
        let mut w = LoopWatcher::new(LoopGuard { max_runs: 2, ..Default::default() });
        for n in 200..205 {
            let (issue, spec) = spec_for(n, "/bug", "correction vérifiée");
            let _ = w.observe(&issue, Some(&spec));
        }
        assert_eq!(w.auto_runs(), 2);
        // Nouvelle fenêtre → le plafond se libère.
        w.new_window();
        let (issue, spec) = spec_for(210, "/bug", "autre correction");
        assert!(w.observe(&issue, Some(&spec)).is_auto_run());
    }

    #[test]
    fn idempotence_meme_issue_ne_part_pas_deux_fois() {
        let mut w = LoopWatcher::default();
        let (issue, spec) = spec_for(300, "/chore", "cargo fmt passe");
        assert!(w.observe(&issue, Some(&spec)).is_auto_run());
        assert_eq!(w.observe(&issue, Some(&spec)), Decision::AlreadyRan { issue: 300 });
        assert_eq!(w.auto_runs(), 1);
    }

    #[test]
    fn decision_humaine_est_memorisee_telle_quelle() {
        let mut w = LoopWatcher::default();
        let issue = Issue::new(400, "question", "/question est-ce utile ?");
        let first = w.observe(&issue, None);
        let second = w.observe(&issue, None);
        assert_eq!(first, second);
        assert_eq!(w.decisions().len(), 1);
    }

    #[test]
    fn decision_serialisable_pour_la_trace() {
        let d = Decision::AutoRun { issue: 1, spec_id: "spec:abcd1234".into(), kind: TicketKind::Bug };
        let json = serde_json::to_string(&d).unwrap();
        let back: Decision = serde_json::from_str(&json).unwrap();
        assert_eq!(back, d);
    }
}

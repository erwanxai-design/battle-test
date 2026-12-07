//! Module **router** — Jira/ticket → projet (preuve : `alexlayton/tinyfactory`,
//! « Poll Jira for labeled tickets, route to a project »).
//!
//! Le routeur transforme un ticket perçu en **destination exécutable** : quel
//! projet de l'OS doit le prendre, avec quelle priorité et sous quel label.
//!
//! Le point délicat — et ce que ce module apporte — est le **gate** : un ticket
//! ne doit pas partir vers un projet qui n'existe pas, qui est gelé, ou dont le
//! budget est épuisé. Le routeur refuse alors **explicitement** (avec un motif
//! lisible) au lieu de perdre le ticket silencieusement.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::rank::{Ticket, TicketKind};

/// État d'un projet cible.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectState {
    /// Actif : reçoit des tickets.
    Active,
    /// Gelé (incident, audit) : refuse tout.
    Frozen,
    /// En rodage : n'accepte que les `bug` (pas de nouvelles features).
    Stabilizing,
}

/// Un projet de l'OS (catalogue).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Project {
    pub name: String,
    pub state: ProjectState,
    /// Priorité résiduelle ∈ [0, 1] (budget C4) ; 0 = saturé.
    pub capacity_pct: u8,
    /// Natures de tickets acceptées (vide = toutes).
    pub accepts: Vec<TicketKind>,
    /// Préfixe d'URL ou nom de capteur qui signale ce projet (routage).
    pub match_on: Vec<String>,
}

impl Project {
    pub fn new(name: &str) -> Self {
        Project {
            name: name.into(),
            state: ProjectState::Active,
            capacity_pct: 100,
            accepts: Vec::new(),
            match_on: Vec::new(),
        }
    }

    pub fn frozen(mut self) -> Self {
        self.state = ProjectState::Frozen;
        self
    }

    pub fn stabilizing(mut self) -> Self {
        self.state = ProjectState::Stabilizing;
        self
    }

    pub fn accepts(mut self, kinds: &[TicketKind]) -> Self {
        self.accepts = kinds.to_vec();
        self
    }

    pub fn matches(mut self, needles: &[&str]) -> Self {
        self.match_on = needles.iter().map(|s| s.to_string()).collect();
        self
    }

    /// Ce projet peut-il prendre ce ticket **maintenant** ?
    pub fn gate(&self, ticket: &Ticket) -> Result<(), Refusal> {
        if self.state == ProjectState::Frozen {
            return Err(Refusal::Frozen { project: self.name.clone() });
        }
        if self.capacity_pct == 0 {
            return Err(Refusal::NoCapacity { project: self.name.clone() });
        }
        if self.state == ProjectState::Stabilizing && ticket.kind == TicketKind::Feature {
            return Err(Refusal::Stabilizing { project: self.name.clone() });
        }
        if !self.accepts.is_empty() && !self.accepts.contains(&ticket.kind) {
            return Err(Refusal::KindNotAccepted {
                project: self.name.clone(),
                kind: ticket.kind,
            });
        }
        Ok(())
    }
}

/// Motif de refus du routeur (jamais silencieux).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Refusal {
    Frozen { project: String },
    NoCapacity { project: String },
    Stabilizing { project: String },
    KindNotAccepted { project: String, kind: TicketKind },
    /// Aucun projet ne correspond au ticket.
    NoRoute,
}

impl std::fmt::Display for Refusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Refusal::Frozen { project } => write!(f, "projet {project} gelé"),
            Refusal::NoCapacity { project } => write!(f, "projet {project} sans capacité"),
            Refusal::Stabilizing { project } => {
                write!(f, "projet {project} en rodage : features refusées")
            }
            Refusal::KindNotAccepted { project, kind } => {
                write!(f, "projet {project} n'accepte pas les tickets {}", kind.as_str())
            }
            Refusal::NoRoute => write!(f, "aucun projet ne correspond"),
        }
    }
}

/// Destination d'un ticket.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub project: String,
    /// Clé de tâche kernel (`<projet>:<id ticket>`), stable entre rejeux.
    pub task_key: String,
}

impl Route {
    pub fn new(project: &str, ticket: &Ticket) -> Self {
        Route { project: project.into(), task_key: format!("{project}:{}", ticket.id) }
    }
}

/// Résultat d'un routage de lot.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct RouteReport {
    pub routed: Vec<Route>,
    pub refused: Vec<(String, Refusal)>,
}

impl RouteReport {
    pub fn is_clean(&self) -> bool {
        self.refused.is_empty()
    }
}

/// Le routeur : catalogue de projets + règles de correspondance.
#[derive(Debug, Clone, Default)]
pub struct Router {
    projects: Vec<Project>,
}

impl Router {
    pub fn new(projects: Vec<Project>) -> Self {
        Router { projects }
    }

    pub fn projects(&self) -> &[Project] {
        &self.projects
    }

    /// Trouve le **meilleur** projet pour un ticket : le premier qui matche un
    /// motif (`match_on` trouvé dans l'URL, le titre ou le nom d'une source) et
    /// qui passe le gate.
    ///
    /// On n'utilise **pas** les labels : ils contiennent `radar`/`phase-4` sur
    /// *tous* les tickets, ce qui ferait matcher n'importe quel projet dont un
    /// motif est « radar ».
    ///
    /// Si le projet qui matche refuse, on tente les suivants — mais un refus est
    /// rapporté si **aucun** n'accepte.
    pub fn route(&self, ticket: &Ticket) -> Result<Route, Refusal> {
        let mut first_refusal: Option<Refusal> = None;
        let sources: Vec<&str> = ticket.sources.iter().map(|s| s.as_str()).collect();
        let haystack = format!("{} {} {}", ticket.url, sources.join(" "), ticket.title)
            .to_ascii_lowercase();
        let mut matched_any = false;
        for project in &self.projects {
            let matches = project.match_on.is_empty()
                || project.match_on.iter().any(|needle| haystack.contains(&needle.to_ascii_lowercase()));
            if !matches {
                continue;
            }
            matched_any = true;
            match project.gate(ticket) {
                Ok(()) => return Ok(Route::new(&project.name, ticket)),
                Err(refusal) => {
                    if first_refusal.is_none() {
                        first_refusal = Some(refusal);
                    }
                }
            }
        }
        Err(if matched_any { first_refusal.unwrap_or(Refusal::NoRoute) } else { Refusal::NoRoute })
    }

    /// Route un lot en conservant l'ordre d'entrée ; les refus sont listés.
    pub fn route_all(&self, tickets: &[Ticket]) -> RouteReport {
        let mut report = RouteReport::default();
        for ticket in tickets {
            match self.route(ticket) {
                Ok(route) => report.routed.push(route),
                Err(refusal) => report.refused.push((ticket.id.clone(), refusal)),
            }
        }
        report
    }

    /// Occupation par projet (nombre de routes) — pour la vue radar (HMI).
    ///
    /// Tous les projets apparaissent, même à zéro : la HMI doit montrer un
    /// projet vide, pas le faire disparaître.
    pub fn load(&self, report: &RouteReport) -> BTreeMap<String, usize> {
        let mut load: BTreeMap<String, usize> =
            self.projects.iter().map(|p| (p.name.clone(), 0)).collect();
        for route in &report.routed {
            *load.entry(route.project.clone()).or_insert(0) += 1;
        }
        load
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::Watchlist;
    use crate::rank::to_ticket;
    use crate::source::{SensorKind, Signal};

    fn ticket(url: &str, text: &str) -> Ticket {
        let mut wl = Watchlist::default();
        let mut s = Signal::new(url, "outil", SensorKind::GithubSearch);
        s.reference = format!("r-{url}");
        s.text = text.into();
        wl.ingest(&[s]);
        let id = crate::candidate::canonical_key(url);
        wl.mark_ready(&id, 2.0);
        to_ticket(&wl.candidates[&id])
    }

    #[test]
    fn route_par_motif_url() {
        let router = Router::new(vec![
            Project::new("dashboard").matches(&["/dashboard"]),
            Project::new("radar-crate").matches(&["radar"]),
        ]);
        let t = ticket("https://github.com/acme/radar", "nouvel outil");
        let route = router.route(&t).unwrap();
        assert_eq!(route.project, "radar-crate");
        assert_eq!(route.task_key, format!("radar-crate:{}", t.id));
    }

    #[test]
    fn projet_gele_est_un_refus_explicite() {
        let router = Router::new(vec![Project::new("gèle").frozen().matches(&["acme"])]);
        let t = ticket("https://github.com/acme/tool", "x");
        match router.route(&t) {
            Err(Refusal::Frozen { project }) => assert_eq!(project, "gèle"),
            other => panic!("attendu Frozen, obtenu {other:?}"),
        }
    }

    #[test]
    fn capacite_nulle_refuse() {
        let mut p = Project::new("plein").matches(&["acme"]);
        p.capacity_pct = 0;
        let router = Router::new(vec![p]);
        assert!(matches!(
            router.route(&ticket("https://github.com/acme/x", "y")),
            Err(Refusal::NoCapacity { .. })
        ));
    }

    #[test]
    fn rodage_n_accepte_pas_les_features() {
        let router = Router::new(vec![Project::new("rodage").stabilizing().matches(&["acme"])]);
        let feature = ticket("https://github.com/acme/f", "nouvel outil à ajouter");
        assert_eq!(feature.kind, TicketKind::Feature);
        assert!(matches!(router.route(&feature), Err(Refusal::Stabilizing { .. })));
        let bug = ticket("https://github.com/acme/f", "crash au démarrage");
        assert_eq!(bug.kind, TicketKind::Bug);
        assert!(router.route(&bug).is_ok(), "un bug passe même en rodage");
    }

    #[test]
    fn types_acceptes_filtres() {
        let router = Router::new(vec![
            Project::new("doc").accepts(&[TicketKind::Chore]).matches(&["acme"]),
        ]);
        let bug = ticket("https://github.com/acme/x", "crash");
        match router.route(&bug) {
            Err(Refusal::KindNotAccepted { kind, .. }) => assert_eq!(kind, TicketKind::Bug),
            other => panic!("attendu KindNotAccepted, obtenu {other:?}"),
        }
    }

    #[test]
    fn second_projet_prend_le_relais_si_le_premier_refuse() {
        let router = Router::new(vec![
            Project::new("gele").frozen().matches(&["acme"]),
            Project::new("ouvert").matches(&["acme"]),
        ]);
        let route = router.route(&ticket("https://github.com/acme/x", "y")).unwrap();
        assert_eq!(route.project, "ouvert");
    }

    #[test]
    fn aucun_motif_egal_no_route_pas_de_mauvais_defaut() {
        let router = Router::new(vec![Project::new("autre").matches(&["zzz"])]);
        assert_eq!(
            router.route(&ticket("https://github.com/acme/x", "y")),
            Err(Refusal::NoRoute)
        );
    }

    #[test]
    fn route_all_conserve_l_ordre_et_liste_les_refus() {
        let router = Router::new(vec![Project::new("acme").matches(&["acme"])]);
        let tickets = vec![
            ticket("https://github.com/acme/a", "un"),
            ticket("https://github.com/other/b", "deux"),
            ticket("https://github.com/acme/c", "trois"),
        ];
        let report = router.route_all(&tickets);
        assert_eq!(report.routed.len(), 2);
        assert_eq!(report.refused.len(), 1);
        assert_eq!(report.routed[0].project, "acme");
        assert_eq!(report.refused[0].1, Refusal::NoRoute);
        assert!(!report.is_clean());
    }

    #[test]
    fn occupation_par_projet_inclut_les_vides() {
        let router = Router::new(vec![
            Project::new("acme").matches(&["acme"]),
            Project::new("vide").matches(&["vide"]),
        ]);
        let report = router.route_all(&[ticket("https://github.com/acme/a", "un")]);
        let load = router.load(&report);
        assert_eq!(load.get("acme"), Some(&1));
        assert_eq!(load.get("vide"), Some(&0));
    }

    #[test]
    fn refus_affiche_un_motif_lisible() {
        let r = Refusal::Frozen { project: "x".into() };
        assert!(r.to_string().contains("gelé"));
    }
}

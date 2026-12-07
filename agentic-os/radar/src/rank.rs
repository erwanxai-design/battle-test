//! **Triage** : transformer un candidat en priorité, puis en ticket typé.
//!
//! Deux responsabilités du corpus fusionnées ici :
//! - le **tri** (`sort_by` d'OpenDevIndex : étoiles, fraîcheur, provenance) ;
//! - la **classification** du `dispatcher` : `/chore`, `/bug`, `/feature`.
//!
//! La règle d'or : **la priorité est déterministe**. Pas d'aléa, pas d'horloge
//! murale dans le calcul — l'horodatage est passé en argument. Un même état
//! d'entrée donne toujours le même ordre, ce qui rend le RADAR rejouable.

use serde::{Deserialize, Serialize};

use crate::candidate::Candidate;
use crate::source::SensorKind;

/// Nature d'un ticket — les trois verbes du corpus (`/feature`, `/bug`,
/// `/chore`), plus `Research` pour les candidats à évaluer.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum TicketKind {
    /// Ajouter / produire quelque chose (nouvel outil, nouvelle spec).
    Feature,
    /// Réparer (issue de bug, lien cassé, outil mort).
    Bug,
    /// Hygiène (mise à jour, dédoublonnage, nettoyage de liste).
    Chore,
    /// Candidat à évaluer (pas encore décidé feature/bug).
    Research,
}

impl TicketKind {
    pub fn as_str(self) -> &'static str {
        match self {
            TicketKind::Feature => "feature",
            TicketKind::Bug => "bug",
            TicketKind::Chore => "chore",
            TicketKind::Research => "research",
        }
    }

    /// Commande du dispatcher (`/feature`, `/bug`, `/chore`, `/research`).
    pub fn command(self) -> String {
        format!("/{}", self.as_str())
    }

    /// Reconnaît une commande littérale (celle qu'un humain tape en issue).
    pub fn from_command(text: &str) -> Option<TicketKind> {
        let t = text.trim().to_ascii_lowercase();
        let first = t.split_whitespace().next()?;
        match first {
            "/feature" | "/feat" => Some(TicketKind::Feature),
            "/bug" | "/fix" => Some(TicketKind::Bug),
            "/chore" | "/cleanup" => Some(TicketKind::Chore),
            "/research" | "/spec" => Some(TicketKind::Research),
            _ => None,
        }
    }
}

/// Une règle de classification : (`motif` dans le texte normalisé → `kind`).
pub const KEYWORD_RULES: &[(&str, TicketKind)] = &[
    // Bug : le vocabulaire de la panne.
    ("crash", TicketKind::Bug),
    ("broken", TicketKind::Bug),
    ("cassé", TicketKind::Bug),
    ("casse", TicketKind::Bug),
    ("regression", TicketKind::Bug),
    ("régression", TicketKind::Bug),
    ("erreur", TicketKind::Bug),
    ("error", TicketKind::Bug),
    ("bug", TicketKind::Bug),
    ("fix", TicketKind::Bug),
    ("ne fonctionne plus", TicketKind::Bug),
    ("deprecated", TicketKind::Bug),
    ("mort", TicketKind::Bug),
    ("dead", TicketKind::Bug),
    // Hygiène.
    ("mise à jour", TicketKind::Chore),
    ("update", TicketKind::Chore),
    ("bump", TicketKind::Chore),
    ("cleanup", TicketKind::Chore),
    ("nettoyage", TicketKind::Chore),
    ("rename", TicketKind::Chore),
    ("refactor", TicketKind::Chore),
    ("doublon", TicketKind::Chore),
    // Feature.
    ("nouvel outil", TicketKind::Feature),
    ("new tool", TicketKind::Feature),
    ("ajouter", TicketKind::Feature),
    ("support", TicketKind::Feature),
    ("propose", TicketKind::Feature),
    ("besoin", TicketKind::Feature),
];

/// Paramètres du tri (poids explicites, pas de constantes cachées).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct RankWeights {
    /// Poids du score de source normalisé (log des étoiles / points).
    pub score: f64,
    /// Bonus par source supplémentaire (corroboration).
    pub corroboration: f64,
    /// Bonus pour un dépôt GitHub (exploitable par le Kernel).
    pub github: f64,
    /// Bonus de fraîcheur (décroît linéairement sur `fresh_hours`).
    pub freshness: f64,
    /// Fenêtre de fraîcheur, en heures.
    pub fresh_hours: f64,
    /// Malus par échec de capteur au même tour (qualité de preuve).
    pub sensor_failure: f64,
}

impl Default for RankWeights {
    fn default() -> Self {
        RankWeights {
            score: 3.0,
            corroboration: 1.5,
            github: 1.0,
            freshness: 2.0,
            fresh_hours: 48.0,
            sensor_failure: 1.0,
        }
    }
}

/// Priorité d'un candidat ∈ [0, 10] (bornée, donc comparable entre runs).
///
/// `age_hours` = âge du signal le plus récent ; `sensor_failures` = nombre de
/// capteurs en panne pendant ce sweep.
pub fn priority(c: &Candidate, age_hours: f64, sensor_failures: usize, w: &RankWeights) -> f64 {
    let score = c.best_score().max(0.0);
    // log10(1+x) : 0 étoile → 0, 10 → 1, 100 → 2, 1000 → 3, 10k → 4.
    let score_term = w.score * (score + 1.0).log10().min(4.0);

    let corroboration_term = w.corroboration * (c.source_count().saturating_sub(1)).min(4) as f64;

    let github_term = if c.url.contains("github.com") { w.github } else { 0.0 };

    // Un signal vu il y a 0 h vaut plein tarif, à `fresh_hours` il vaut 0.
    let freshness = if age_hours <= 0.0 {
        1.0
    } else {
        (1.0 - age_hours / w.fresh_hours).clamp(0.0, 1.0)
    };
    let freshness_term = w.freshness * freshness;

    let penalty = w.sensor_failure * sensor_failures as f64;

    let total = score_term + corroboration_term + github_term + freshness_term - penalty;
    // Bornée : une pénalité de panne ne doit pas rendre une priorité négative
    // (elle deviendrait ininterprétable dans la file d'attente).
    let bounded = total.clamp(0.0, 10.0);
    (bounded * 1000.0).round() / 1000.0
}

/// Classe un texte libre en nature de ticket.
///
/// Ordre de résolution :
/// 1. commande explicite (`/bug …`) — l'intention humaine gagne ;
/// 2. les étiquettes de la plateforme d'issues (`bug`, `enhancement`, `chore`,
///    `documentation`) ;
/// 3. les mots-clés (premier motif le plus long qui matche, pour que
///    « ne fonctionne plus » batte « fonctionne ») ;
/// 4. `Research` par défaut — un candidat non classé n'est pas un bug.
pub fn classify(text: &str, labels: &[String]) -> TicketKind {
    if let Some(kind) = TicketKind::from_command(text) {
        return kind;
    }
    for label in labels {
        let l = label.to_ascii_lowercase();
        match l.as_str() {
            "bug" | "regression" | "fix" => return TicketKind::Bug,
            "enhancement" | "feature" | "feature-request" | "nouvelle fonctionnalité" => {
                return TicketKind::Feature
            }
            "chore" | "maintenance" | "dependencies" | "documentation" | "docs" => {
                return TicketKind::Chore
            }
            _ => {}
        }
    }
    let haystack = text.to_ascii_lowercase();
    let mut best: Option<(usize, TicketKind)> = None;
    for (needle, kind) in KEYWORD_RULES {
        if haystack.contains(needle) {
            let len = needle.len();
            // Le motif le plus long gagne ; à longueur égale, l'ordre de la
            // table départage (bug avant chore avant feature).
            match best {
                Some((blen, _)) if blen >= len => {}
                _ => best = Some((len, *kind)),
            }
        }
    }
    best.map(|(_, k)| k).unwrap_or(TicketKind::Research)
}

/// Un ticket prêt pour le Kernel : la sortie utile du RADAR.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Ticket {
    /// Identifiant déterministe : `T-<préfixe de la clé canonique>`.
    pub id: String,
    /// Candidat d'origine.
    pub candidate_id: String,
    pub kind: TicketKind,
    pub title: String,
    pub url: String,
    /// Description nettoyée (celle du candidat, tronquée).
    pub summary: String,
    pub priority: f64,
    /// Sources ayant corroboré le candidat.
    pub sources: Vec<SensorKind>,
    /// Étiquettes construites pour la forge (`radar`, `phase-4`, `kind:bug`…).
    pub labels: Vec<String>,
}

/// Longueur maximale du résumé (une ligne de ticket, pas un roman).
pub const SUMMARY_MAX: usize = 280;

/// Convertit un candidat prêt en ticket typé.
pub fn to_ticket(c: &Candidate) -> Ticket {
    let kind = classify(&format!("{} {}", c.name, c.text), &[]);
    let mut sources: Vec<SensorKind> = c.provenance.iter().map(|p| p.source).collect();
    sources.sort_unstable();
    sources.dedup();
    let summary = truncate(&c.text, SUMMARY_MAX);
    Ticket {
        id: ticket_id(&c.id),
        candidate_id: c.id.clone(),
        kind,
        title: format!("[{}] {}", kind.as_str(), c.name),
        url: c.url.clone(),
        summary,
        priority: c.priority,
        sources,
        labels: vec![
            "radar".into(),
            "phase-4".into(),
            format!("kind:{}", kind.as_str()),
            format!("priority:{:.1}", c.priority),
        ],
    }
}

/// `T-` + 12 hex du SHA-256 de la clé canonique → id stable et court.
pub fn ticket_id(canonical: &str) -> String {
    use sha2::{Digest, Sha256};
    let mut h = Sha256::new();
    h.update(canonical.as_bytes());
    let digest = h.finalize();
    let hex: String = digest.iter().take(6).map(|b| format!("{b:02x}")).collect();
    format!("T-{hex}")
}

/// Tronque proprement (frontière de mot si possible, `…` ajouté).
pub fn truncate(s: &str, max: usize) -> String {
    if s.chars().count() <= max {
        return s.to_string();
    }
    let mut out: String = s.chars().take(max.saturating_sub(1)).collect();
    if let Some(pos) = out.rfind(' ') {
        out.truncate(pos);
    }
    out.push('…');
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::candidate::{CandidateStatus, Provenance, Watchlist};
    use crate::source::{SensorKind, Signal};

    fn candidate_with(sources: &[(SensorKind, f64)], url: &str) -> Candidate {
        let mut c = Candidate {
            id: crate::candidate::canonical_key(url),
            name: "outil".into(),
            text: String::new(),
            url: url.into(),
            status: CandidateStatus::Ready,
            provenance: Vec::new(),
            meta: Default::default(),
            priority: 0.0,
            reason: None,
        };
        for (i, (source, score)) in sources.iter().enumerate() {
            c.provenance.push(Provenance {
                source: *source,
                url: url.into(),
                reference: format!("r{i}"),
                seen_at: "2026-12-07T00:00:00Z".into(),
                score: Some(*score),
            });
        }
        c
    }

    #[test]
    fn priorite_croissante_avec_les_etoiles() {
        let w = RankWeights::default();
        let low = candidate_with(&[(SensorKind::GithubSearch, 5.0)], "https://github.com/a/low");
        let high = candidate_with(&[(SensorKind::GithubSearch, 5000.0)], "https://github.com/a/high");
        assert!(priority(&high, 1.0, 0, &w) > priority(&low, 1.0, 0, &w));
    }

    #[test]
    fn corroboration_et_fraicheur_comptent() {
        let w = RankWeights::default();
        let one = candidate_with(&[(SensorKind::GithubSearch, 100.0)], "https://github.com/a/x");
        let three = candidate_with(
            &[(SensorKind::GithubSearch, 100.0), (SensorKind::Awesome, 0.0), (SensorKind::Rss, 0.0)],
            "https://github.com/a/x",
        );
        assert!(priority(&three, 1.0, 0, &w) > priority(&one, 1.0, 0, &w));
        assert!(priority(&one, 1.0, 0, &w) > priority(&one, 40.0, 0, &w));
        assert!(priority(&one, 100.0, 0, &w) < priority(&one, 10.0, 0, &w));
    }

    #[test]
    fn priorite_bornee_meme_avec_pannes() {
        let w = RankWeights::default();
        let c = candidate_with(&[(SensorKind::Inbox, 0.0)], "https://example.com/a");
        let p = priority(&c, 999.0, 12, &w);
        assert_eq!(p, 0.0, "pénalité de panne : la priorité est plancher 0, {p}");
        // Au plafond : étoiles max + 4 sources + github + fraîcheur.
        let top = candidate_with(
            &[
                (SensorKind::GithubSearch, 1_000_000.0),
                (SensorKind::Awesome, 0.0),
                (SensorKind::Rss, 0.0),
                (SensorKind::HackerNews, 0.0),
                (SensorKind::Inbox, 0.0),
            ],
            "https://github.com/a/top",
        );
        let pt = priority(&top, 0.0, 0, &w);
        assert!(pt > 7.0 && pt <= 10.0, "priorité haute bornée: {pt}");
    }

    #[test]
    fn tri_deterministe_a_egalite() {
        let w = RankWeights::default();
        let a = candidate_with(&[(SensorKind::Awesome, 10.0)], "https://github.com/a/a");
        let b = candidate_with(&[(SensorKind::Awesome, 10.0)], "https://github.com/a/b");
        // Mêmes entrées, même âge, mêmes pannes → même valeur.
        assert_eq!(priority(&a, 2.0, 0, &w), priority(&b, 2.0, 0, &w));
    }

    #[test]
    fn classification_commande_explicite_gagne() {
        assert_eq!(classify("/chore bump serde", &["bug".into()]), TicketKind::Chore);
        assert_eq!(classify("/bug le build casse", &[]), TicketKind::Bug);
        assert_eq!(classify("/feature ajouter un capteur rss", &[]), TicketKind::Feature);
        assert_eq!(classify("/research évaluer ce repo", &[]), TicketKind::Research);
        assert_eq!(TicketKind::Bug.command(), "/bug");
    }

    #[test]
    fn classification_par_etiquettes_puis_mots_cles() {
        assert_eq!(classify("quelque chose", &["enhancement".into()]), TicketKind::Feature);
        assert_eq!(classify("quelque chose", &["dependencies".into()]), TicketKind::Chore);
        assert_eq!(classify("l'outil crash au démarrage", &[]), TicketKind::Bug);
        assert_eq!(classify("mise à jour de la doc", &[]), TicketKind::Chore);
        assert_eq!(classify("nouvel outil pour les agents", &[]), TicketKind::Feature);
        // Rien de reconnaissable : recherche, pas bug.
        assert_eq!(classify("un dépôt intéressant à évaluer", &[]), TicketKind::Research);
    }

    #[test]
    fn motif_le_plus_long_departage() {
        // « ne fonctionne plus » (bug) contre « fonctionne » (absent) :
        // ici on vérifie juste que le bug l'emporte sur un mot-clé plus court.
        assert_eq!(classify("l'export ne fonctionne plus", &[]), TicketKind::Bug);
    }

    #[test]
    fn ticket_deterministe_et_lisible() {
        let a = ticket_id("gh:acme/tool");
        assert_eq!(a, ticket_id("gh:acme/tool"));
        assert_ne!(a, ticket_id("gh:acme/other"));
        assert!(a.starts_with("T-"));
        assert_eq!(a.len(), 14);
    }

    #[test]
    fn ticket_depuis_candidat() {
        let mut wl = Watchlist::default();
        let mut s = Signal::new("https://github.com/acme/tool", "acme/tool", SensorKind::GithubSearch);
        s.reference = "q1".into();
        s.score = Some(800.0);
        s.text = "un outil qui crash souvent".into();
        wl.ingest(&[s]);
        // Ingestion met le statut New ; promotion via l'API publique.
        assert!(wl.mark_ready("gh:acme/tool", 3.5));
        let c = wl.ready().into_iter().next().unwrap();
        let t = to_ticket(c);
        assert_eq!(t.kind, TicketKind::Bug);
        assert_eq!(t.candidate_id, "gh:acme/tool");
        assert!(t.title.starts_with("[bug] "));
        assert!(t.labels.contains(&"radar".to_string()));
        assert!(t.labels.contains(&"kind:bug".to_string()));
        assert_eq!(t.sources, vec![SensorKind::GithubSearch]);
    }

    #[test]
    fn troncature_propre() {
        assert_eq!(truncate("court", 20), "court");
        let long = "mot ".repeat(200);
        let t = truncate(&long, 30);
        assert!(t.chars().count() <= 30);
        assert!(t.ends_with('…'));
        assert!(!t.contains("motmot"));
    }
}

//! Capteurs du RADAR — **la seule partie qui parle au monde extérieur**.
//!
//! Le design (`spec_meta_systeme_plan.md` §2) liste les modules du moteur :
//! `dispatcher` (poll 20 s, classification), `cron-sweeper` (news, drop-zones),
//! `router` (Jira → projet), `intake` (issue → spec) et `loop-watcher`.
//!
//! Le point clé de conception : **les capteurs sont derrière un trait**
//! ([`Sensor`]). Le cœur du RADAR ne fait aucun I/O ; il consomme des
//! [`Signal`]s. Cela permet :
//! - de tester la boucle complète **sans réseau** (capteur de test) ;
//! - de brancher plus tard les vraies sources d'OpenDevIndex (`github_search`,
//!   `github_trending`, `awesome`, `hackernews`, `rss`, `issues`, `inbox`)
//!   sans toucher au noyau ;
//! - de garder le RADAR **fail-closed** : un capteur en panne est un
//!   `sys.incident` tracé, pas une exception qui tue la boucle.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Type de capteur (repris des sources d'OpenDevIndex, `PIPELINE.md` §3).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SensorKind {
    /// API de recherche GitHub (dépôts récents par topic, seuil d'étoiles).
    GithubSearch,
    /// page github.com/trending.
    GithubTrending,
    /// nouveautés des listes `awesome-*` (diff avec la lecture précédente).
    Awesome,
    /// « Show HN » filtrés par points.
    HackerNews,
    /// flux RSS / Atom.
    Rss,
    /// issues du dépôt du site (suggest-new-tool / tool-fix).
    Issues,
    /// `inbox.jsonl` : dépôt des agents de recherche et ajouts manuels.
    Inbox,
    /// Jira / board externe (routeur ⑧ du corpus).
    Board,
    /// Issues ouvertes **sur le RADAR lui-même** (loop-watcher).
    SelfIssues,
}

impl SensorKind {
    pub const ALL: [SensorKind; 9] = [
        SensorKind::GithubSearch,
        SensorKind::GithubTrending,
        SensorKind::Awesome,
        SensorKind::HackerNews,
        SensorKind::Rss,
        SensorKind::Issues,
        SensorKind::Inbox,
        SensorKind::Board,
        SensorKind::SelfIssues,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            SensorKind::GithubSearch => "github-search",
            SensorKind::GithubTrending => "github-trending",
            SensorKind::Awesome => "awesome",
            SensorKind::HackerNews => "hackernews",
            SensorKind::Rss => "rss",
            SensorKind::Issues => "issues",
            SensorKind::Inbox => "inbox",
            SensorKind::Board => "board",
            SensorKind::SelfIssues => "self-issues",
        }
    }

    /// Un capteur incremental ne re-signale pas ce qu'il a déjà vu
    /// (`state.json` : curseurs awesome/RSS — `PIPELINE.md` §3).
    pub fn is_incremental(self) -> bool {
        matches!(self, SensorKind::Awesome | SensorKind::Rss | SensorKind::SelfIssues | SensorKind::Board)
    }

    /// Coût réseau estimé (le RADAR doit rester dans un budget — C4).
    /// 0 = hors quota / local.
    pub fn estimated_calls(self) -> u32 {
        match self {
            SensorKind::GithubSearch => 14,     // 14 requêtes de topics
            SensorKind::GithubTrending => 10,   // 10 pages HTML
            SensorKind::Awesome => 8,           // 8 listes
            SensorKind::HackerNews => 10,
            SensorKind::Rss => 4,
            SensorKind::Issues => 1,
            SensorKind::Inbox => 0,             // local
            SensorKind::Board => 1,
            SensorKind::SelfIssues => 1,
        }
    }

    #[allow(clippy::should_implement_trait)]
    pub fn parse(s: &str) -> Option<SensorKind> {
        SensorKind::ALL.iter().copied().find(|k| k.as_str() == s)
    }
}

/// Un **signal brut** remonté par un capteur.
///
/// C'est la forme uniforme d'OpenDevIndex (`sources.py` : « chaque source
/// renvoie des signaux (hits) uniformes »), réduite à ce dont le RADAR a
/// besoin pour décider.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Signal {
    /// URL canonique de l'objet observé.
    pub url: String,
    /// Nom lisible (repo, outil, article).
    pub name: String,
    /// Texte brut (description, titre, extrait).
    pub text: String,
    /// Capteur d'origine.
    pub source: SensorKind,
    /// Référence interne au capteur (guid RSS, id d'issue, ligne inbox…).
    /// Sert de curseur incrémental.
    pub reference: String,
    /// Métadonnées normalisées (`stars`, `points`, `created_at`, `labels`…).
    #[serde(default)]
    pub meta: BTreeMap<String, String>,
    /// Signaux numériques pour la priorisation (`stars`, `points`, `hn_points`).
    #[serde(default)]
    pub score: Option<f64>,
    /// Horodatage ISO-8601 UTC.
    pub seen_at: String,
}

impl Signal {
    /// Construit un signal minimal (horodaté maintenant).
    pub fn new(url: &str, name: &str, source: SensorKind) -> Self {
        Signal {
            url: url.into(),
            name: name.into(),
            text: String::new(),
            source,
            reference: String::new(),
            meta: BTreeMap::new(),
            score: None,
            seen_at: trace::envelope::now_iso(),
        }
    }

    /// Ce signal vient-il d'un domaine qui n'est **jamais** un outil ?
    ///
    /// Repris de `store.py` d'OpenDevIndex : YouTube, X, Reddit, medium,
    /// arxiv, sites de presse… ne sont pas des outils en eux-mêmes.
    pub fn is_non_tool_domain(&self) -> bool {
        let host = host_of(&self.url);
        const NON_TOOL: &[&str] = &[
            "youtube.com", "youtu.be", "x.com", "twitter.com", "linkedin.com", "reddit.com",
            "news.ycombinator.com", "wikipedia.org", "en.wikipedia.org", "medium.com",
            "substack.com", "arxiv.org", "docs.google.com", "facebook.com", "instagram.com",
            "tiktok.com", "bsky.app", "mastodon.social", "threads.net", "nytimes.com",
            "theverge.com", "techcrunch.com", "bloomberg.com", "wsj.com", "ft.com",
            "reuters.com", "gist.github.com", "discord.gg", "discord.com", "t.me",
            "producthunt.com", "apps.apple.com", "play.google.com", "simonwillison.net",
            "hnrss.org", "github.blog", "openai.com", "anthropic.com", "blog.google",
        ];
        NON_TOOL.iter().any(|d| host == *d || host.ends_with(&format!(".{d}")))
    }

    /// Est-ce une URL de dépôt GitHub exploitable ?
    pub fn is_github_repo(&self) -> bool {
        github_repo_of(&self.url).is_some()
    }
}

/// Hôte normalisé (sans `www.`, en minuscules).
pub fn host_of(url: &str) -> String {
    let rest = url.split("://").nth(1).unwrap_or(url);
    let host = rest.split('/').next().unwrap_or("").split(':').next().unwrap_or("");
    host.trim_start_matches("www.").to_ascii_lowercase()
}

/// `owner/repo` si l'URL est un dépôt GitHub (et pas une page annexe).
pub fn github_repo_of(url: &str) -> Option<String> {
    if host_of(url) != "github.com" {
        return None;
    }
    let path = url.split("github.com/").nth(1)?.split(['?', '#']).next()?;
    let parts: Vec<&str> = path.split('/').filter(|s| !s.is_empty()).collect();
    if parts.len() != 2 {
        return None;
    }
    const NON_REPO: &[&str] = &[
        "features", "topics", "trending", "sponsors", "orgs", "settings", "marketplace",
        "about", "collections", "login", "join", "apps", "enterprise", "pricing", "readme",
        "site", "search", "explore", "notifications", "new", "organizations",
    ];
    if NON_REPO.contains(&parts[0]) {
        return None;
    }
    Some(format!("{}/{}", parts[0], parts[1]))
}

/// Contrat d'un capteur.
///
/// Un capteur peut échouer (réseau, quota, JSON invalide) : l'erreur est
/// **donnée**, jamais paniquée. Le [`crate::radar::Radar`] la transforme en
/// `sys.incident` et continue avec les autres capteurs.
pub trait Sensor {
    /// Nom lisible du capteur (pour la trace).
    fn name(&self) -> &str;

    /// Type de capteur.
    fn kind(&self) -> SensorKind;

    /// Curseur incrémental courant (optionnel).
    fn cursor(&self) -> Option<String> {
        None
    }

    /// Relève les signaux.
    fn poll(&mut self) -> Result<Vec<Signal>, SensorError>;
}

/// Erreur d'un capteur.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SensorError {
    pub sensor: String,
    pub detail: String,
    /// Récupérable ? (un 429 est récupérable, un repo privé ne l'est pas).
    pub recoverable: bool,
}

impl SensorError {
    pub fn new(sensor: &str, detail: &str, recoverable: bool) -> Self {
        SensorError { sensor: sensor.into(), detail: detail.into(), recoverable }
    }
}

impl std::fmt::Display for SensorError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "SENSOR_{}: {} (recoverable={})", self.sensor, self.detail, self.recoverable)
    }
}

impl std::error::Error for SensorError {}

/// Capteur de test / dépôt manuel : rend des signaux déjà en mémoire.
///
/// C'est aussi le mécanisme de l'`inbox` (dépôt d'agents de recherche) :
/// les signaux entrent par un fichier, pas par le réseau.
///
/// Pas de `Default` : un capteur doit annoncer sa nature ([`SensorKind`]), sinon
/// la provenance d'un signal serait mensongère.
#[derive(Debug, Clone)]
pub struct StaticSensor {
    pub name: String,
    pub kind: SensorKind,
    pub signals: Vec<Signal>,
    pub cursor: Option<String>,
    /// Erreur à simuler au prochain `poll` (tests de résilience).
    pub fail_with: Option<SensorError>,
}

impl StaticSensor {
    pub fn new(kind: SensorKind, signals: Vec<Signal>) -> Self {
        StaticSensor {
            name: kind.as_str().into(),
            kind,
            signals,
            cursor: None,
            fail_with: None,
        }
    }

    pub fn failing(kind: SensorKind, error: SensorError) -> Self {
        StaticSensor {
            name: kind.as_str().into(),
            kind,
            signals: Vec::new(),
            cursor: None,
            fail_with: Some(error),
        }
    }

    /// Lit un fichier `inbox.jsonl` (1 objet JSON par ligne).
    ///
    /// Format du corpus (`PIPELINE.md` interface 2) :
    /// `url`, `name`, `description`, `category`, `subcategory`, `evidence`,
    /// `note`, `source`. Les lignes invalides sont **ignorées** et comptées,
    /// comme le lecteur tolérant du journal (D5).
    pub fn from_inbox_jsonl(content: &str) -> (Self, Vec<usize>) {
        let mut signals = Vec::new();
        let mut skipped = Vec::new();
        for (i, raw) in content.lines().enumerate() {
            let line = raw.trim();
            if line.is_empty() {
                continue;
            }
            let value: serde_json::Value = match serde_json::from_str(line) {
                Ok(v) => v,
                Err(_) => {
                    skipped.push(i + 1);
                    continue;
                }
            };
            let url = match value.get("url").and_then(|v| v.as_str()) {
                Some(u) if !u.is_empty() => u,
                _ => {
                    skipped.push(i + 1);
                    continue;
                }
            };
            let name = value
                .get("name")
                .and_then(|v| v.as_str())
                .unwrap_or_else(|| url.rsplit('/').next().unwrap_or(url));
            let mut meta = BTreeMap::new();
            for key in ["category", "subcategory", "evidence", "note", "source"] {
                if let Some(v) = value.get(key).and_then(|v| v.as_str()) {
                    meta.insert(key.into(), v.into());
                }
            }
            let mut signal = Signal::new(url, name, SensorKind::Inbox);
            signal.text = value
                .get("description")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            signal.reference = format!("inbox:{}", i + 1);
            signal.meta = meta;
            signals.push(signal);
        }
        let sensor = StaticSensor::new(SensorKind::Inbox, signals);
        (sensor, skipped)
    }
}

impl Sensor for StaticSensor {
    fn name(&self) -> &str {
        &self.name
    }

    fn kind(&self) -> SensorKind {
        self.kind
    }

    fn cursor(&self) -> Option<String> {
        self.cursor.clone()
    }

    fn poll(&mut self) -> Result<Vec<Signal>, SensorError> {
        if let Some(err) = self.fail_with.take() {
            return Err(err);
        }
        Ok(std::mem::take(&mut self.signals))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neuf_capteurs_du_corpus() {
        assert_eq!(SensorKind::ALL.len(), 9);
        assert!(SensorKind::Awesome.is_incremental());
        assert!(!SensorKind::GithubSearch.is_incremental());
        assert_eq!(SensorKind::Inbox.estimated_calls(), 0);
    }

    #[test]
    fn domaines_non_outils_filtres() {
        let s = Signal::new("https://www.youtube.com/watch?v=x", "video", SensorKind::Rss);
        assert!(s.is_non_tool_domain());
        let s2 = Signal::new("https://github.com/acme/tool", "tool", SensorKind::GithubSearch);
        assert!(!s2.is_non_tool_domain());
        assert!(s2.is_github_repo());
    }

    #[test]
    fn github_repo_rejette_les_pages_annexes() {
        assert_eq!(github_repo_of("https://github.com/acme/tool"), Some("acme/tool".into()));
        assert_eq!(github_repo_of("https://github.com/topics/ai"), None);
        assert_eq!(github_repo_of("https://github.com/acme"), None);
        assert_eq!(github_repo_of("https://gitlab.com/acme/tool"), None);
        // Query / fragment tolérés.
        assert_eq!(github_repo_of("https://github.com/acme/tool?tab=readme"), Some("acme/tool".into()));
    }

    #[test]
    fn inbox_jsonl_ignore_les_lignes_invalides() {
        let content = r#"
{"url":"https://github.com/a/b","name":"B","description":"desc","category":"ai"}
{"name":"sans url"}
pas du json
{"url":"https://github.com/c/d"}
"#;
        let (sensor, skipped) = StaticSensor::from_inbox_jsonl(content);
        assert_eq!(sensor.signals.len(), 2);
        assert_eq!(skipped, vec![3, 4]);
        assert_eq!(sensor.signals[0].name, "B");
        assert_eq!(sensor.signals[0].meta.get("category").map(String::as_str), Some("ai"));
        // Le nom par défaut est le dernier segment de l'URL.
        assert_eq!(sensor.signals[1].name, "d");
    }

    #[test]
    fn capteur_en_panne_rend_une_erreur_pas_une_panique() {
        let mut s = StaticSensor::failing(
            SensorKind::GithubSearch,
            SensorError::new("github-search", "HTTP 429 rate limited", true),
        );
        let err = s.poll().unwrap_err();
        assert!(err.recoverable);
        // Après l'erreur, le capteur redevient fonctionnel.
        assert!(s.poll().is_ok());
    }
}

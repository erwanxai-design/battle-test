//! **Candidats** : de plusieurs signaux vers une fiche unique, dédupliquée.
//!
//! Repris du modèle d'OpenDevIndex (`engine/odi/watch/store.py`) : un candidat
//! porte un **id stable**, ses **sources** (provenance multiple), un statut,
//! une priorité et un historique. La différence : ici la fiche est pure, sans
//! I/O, et la déduplication est une fonction de l'URL canonique.
//!
//! ```text
//! 7 signaux ──► canonical_key ──► 3 candidats
//!                                  ├─ sources: [github-search, awesome]
//!                                  ├─ provenance conservée par source
//!                                  └─ priorité = f(scores, corroboration)
//! ```

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::source::{github_repo_of, host_of, SensorKind, Signal};

/// Clé canonique d'un signal — **c'est elle qui déduplique**.
///
/// Règles (dans l'ordre) :
/// 1. dépôt GitHub → `gh:owner/repo` (insensible à la casse) ;
/// 2. hôte + chemin sans `www.`, sans query ni fragment, sans slash final →
///    `web:host/path` ;
/// 3. URL brute en dernier recours.
pub fn canonical_key(url: &str) -> String {
    if let Some(repo) = github_repo_of(url) {
        return format!("gh:{}", repo.to_ascii_lowercase());
    }
    let host = host_of(url);
    let rest = url.split("://").nth(1).unwrap_or(url);
    let path = rest.splitn(2, '/').nth(1).unwrap_or("");
    let path = path.split(['?', '#']).next().unwrap_or("");
    let path = path.trim_end_matches('/');
    if path.is_empty() {
        format!("web:{host}")
    } else {
        format!("web:{host}/{path}")
    }
}

/// Statut d'un candidat (repris de `STATUSES` d'OpenDevIndex, réduit au RADAR).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum CandidateStatus {
    /// Nouveau, pas encore trié.
    New,
    /// Hors périmètre (domaine non-outil, doublon…).
    Filtered,
    /// Retenu pour le Kernel.
    Ready,
    /// Archivé après décision humaine.
    Rejected,
}

impl CandidateStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            CandidateStatus::New => "new",
            CandidateStatus::Filtered => "filtered",
            CandidateStatus::Ready => "ready",
            CandidateStatus::Rejected => "rejected",
        }
    }

    /// Un statut ouvert peut encore recevoir des signaux et être promu.
    pub fn is_open(self) -> bool {
        matches!(self, CandidateStatus::New)
    }
}

/// Provenance d'un signal conservée sur le candidat.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Provenance {
    pub source: SensorKind,
    pub url: String,
    pub reference: String,
    pub seen_at: String,
    /// Score du signal à sa source (étoiles, points HN…).
    pub score: Option<f64>,
}

/// Un candidat : la fiche dédupliquée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Candidate {
    /// Clé canonique (identifiant stable).
    pub id: String,
    pub name: String,
    /// Meilleure description disponible (le texte le plus long).
    pub text: String,
    pub url: String,
    pub status: CandidateStatus,
    /// Toutes les sources qui ont vu ce candidat (corroboration).
    pub provenance: Vec<Provenance>,
    /// Métadonnées fusionnées (première valeur non vide gagne).
    pub meta: BTreeMap<String, String>,
    /// Priorité calculée ([`crate::rank`]).
    pub priority: f64,
    /// Rejet motivé (uniquement si `Filtered`).
    pub reason: Option<String>,
}

impl Candidate {
    /// Construit un candidat depuis un signal.
    pub fn from_signal(signal: &Signal) -> Self {
        let id = canonical_key(&signal.url);
        Candidate {
            id: id.clone(),
            name: signal.name.clone(),
            text: signal.text.clone(),
            url: signal.url.clone(),
            status: CandidateStatus::New,
            provenance: vec![provenance_of(signal)],
            meta: signal.meta.clone(),
            priority: 0.0,
            reason: None,
        }
    }

    /// Nombre de sources distinctes (corroboration).
    pub fn source_count(&self) -> usize {
        let mut kinds: Vec<SensorKind> = self.provenance.iter().map(|p| p.source).collect();
        kinds.sort_unstable();
        kinds.dedup();
        kinds.len()
    }

    /// Meilleur score observé toutes sources confondues.
    pub fn best_score(&self) -> f64 {
        self.provenance
            .iter()
            .filter_map(|p| p.score)
            .fold(0.0_f64, f64::max)
    }

    /// Ajoute un signal à la fiche (déduplication) :
    /// - la provenance est toujours conservée ;
    /// - le texte le plus long gagne (une description > un titre) ;
    /// - les métadonnées ne sont jamais écrasées par du vide.
    pub fn merge_signal(&mut self, signal: &Signal) -> bool {
        let already = self
            .provenance
            .iter()
            .any(|p| p.source == signal.source && p.reference == signal.reference && !signal.reference.is_empty());
        if already {
            return false;
        }
        if signal.text.len() > self.text.len() {
            self.text = signal.text.clone();
        }
        if self.name.trim().is_empty() && !signal.name.trim().is_empty() {
            self.name = signal.name.clone();
        }
        for (k, v) in &signal.meta {
            if !v.is_empty() {
                self.meta.entry(k.clone()).or_insert_with(|| v.clone());
            }
        }
        self.provenance.push(provenance_of(signal));
        true
    }

    /// Filtre : est-ce un hors-sujet manifeste ?
    ///
    /// Un candidat est filtré s'il ne pointe pas vers un outil plausible :
    /// domaine non-outil **et** pas de dépôt GitHub. Un article de presse qui
    /// *cite* un repo n'est pas filtré (le repo est extrait en amont).
    pub fn disqualify(&self, signal: &Signal) -> Option<String> {
        if signal.is_non_tool_domain() && github_repo_of(&self.url).is_none() {
            return Some(format!("domaine non-outil: {}", host_of(&self.url)));
        }
        if self.url.trim().is_empty() {
            return Some("url vide".into());
        }
        let host = host_of(&self.url);
        if host.is_empty() {
            return Some("hôte invalide".into());
        }
        None
    }
}

fn provenance_of(signal: &Signal) -> Provenance {
    Provenance {
        source: signal.source,
        url: signal.url.clone(),
        reference: signal.reference.clone(),
        seen_at: signal.seen_at.clone(),
        score: signal.score,
    }
}

/// Accumulateur de candidats : la **watchlist** du RADAR.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Watchlist {
    pub candidates: BTreeMap<String, Candidate>,
}

/// Rapport d'ingestion (versés au journal et au retour du binaire).
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct IngestReport {
    pub signals_seen: usize,
    pub candidates_created: usize,
    pub candidates_merged: usize,
    pub filtered: usize,
    pub duplicates_within_batch: usize,
}

impl Watchlist {
    /// Ingère des signaux : déduplique, filtre, fusionne.
    ///
    /// Le tri est **stable** : un même lot dans un autre ordre donne le même
    /// état final (propriété testée).
    pub fn ingest(&mut self, signals: &[Signal]) -> IngestReport {
        let mut report = IngestReport::default();
        for signal in signals {
            report.signals_seen += 1;
            let id = canonical_key(&signal.url);

            // Doublon dans le lot ou déjà connu : on fusionne la provenance.
            if let Some(existing) = self.candidates.get_mut(&id) {
                if existing
                    .provenance
                    .iter()
                    .any(|p| p.source == signal.source && p.reference == signal.reference && !signal.reference.is_empty())
                {
                    report.duplicates_within_batch += 1;
                    continue;
                }
                existing.merge_signal(signal);
                report.candidates_merged += 1;
                continue;
            }

            let mut candidate = Candidate::from_signal(signal);
            if let Some(reason) = candidate.disqualify(signal) {
                candidate.status = CandidateStatus::Filtered;
                candidate.reason = Some(reason);
                report.filtered += 1;
            } else {
                report.candidates_created += 1;
            }
            self.candidates.insert(id, candidate);
        }
        report
    }

    /// Candidats ouverts (à trier puis router).
    pub fn open(&self) -> Vec<&Candidate> {
        self.candidates.values().filter(|c| c.status.is_open()).collect()
    }

    /// Candidats prêts (à convertir en tickets).
    pub fn ready(&self) -> Vec<&Candidate> {
        self.candidates
            .values()
            .filter(|c| c.status == CandidateStatus::Ready)
            .collect()
    }

    /// Promeut les `n` meilleurs candidats ouverts en `Ready`.
    ///
    /// C'est le `sort_by` du corpus : la priorité décide, pas l'ordre d'arrivée.
    pub fn promote_top(&mut self, n: usize, ranker: &dyn Fn(&Candidate) -> f64) -> Vec<String> {
        let mut open: Vec<String> = self.open().into_iter().map(|c| c.id.clone()).collect();
        open.sort_by(|a, b| {
            let pa = ranker(&self.candidates[a]);
            let pb = ranker(&self.candidates[b]);
            pb.partial_cmp(&pa).unwrap_or(std::cmp::Ordering::Equal).then_with(|| a.cmp(b))
        });
        let promoted: Vec<String> = open.into_iter().take(n).collect();
        for id in &promoted {
            if let Some(c) = self.candidates.get_mut(id) {
                c.status = CandidateStatus::Ready;
                c.priority = ranker(c);
            }
        }
        promoted
    }

    /// Marque un candidat comme prêt (priorité fournie par l'appelant).
    ///
    /// Utile hors sweep : promotion manuelle depuis la HMI, ou test.
    pub fn mark_ready(&mut self, id: &str, priority: f64) -> bool {
        match self.candidates.get_mut(id) {
            Some(c) if c.status == CandidateStatus::New => {
                c.status = CandidateStatus::Ready;
                c.priority = priority;
                true
            }
            _ => false,
        }
    }

    /// Marque un candidat comme rejeté (décision humaine ou règle).
    pub fn reject(&mut self, id: &str, reason: &str) -> bool {
        match self.candidates.get_mut(id) {
            Some(c) if c.status.is_open() => {
                c.status = CandidateStatus::Rejected;
                c.reason = Some(reason.into());
                true
            }
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::source::Signal;

    fn sig(url: &str, source: SensorKind, refid: &str) -> Signal {
        let mut s = Signal::new(url, "n", source);
        s.reference = refid.into();
        s
    }

    #[test]
    fn cle_canonique_github() {
        assert_eq!(canonical_key("https://github.com/Acme/Tool"), "gh:acme/tool");
        assert_eq!(canonical_key("https://github.com/acme/tool/"), "gh:acme/tool");
        assert_eq!(canonical_key("https://github.com/acme/tool?x=1#y"), "gh:acme/tool");
        assert_ne!(canonical_key("https://github.com/acme/tool"), canonical_key("https://github.com/acme/other"));
    }

    #[test]
    fn cle_canonique_web() {
        assert_eq!(canonical_key("https://www.example.com/a/b?q=1"), "web:example.com/a/b");
        assert_eq!(canonical_key("https://example.com"), "web:example.com");
        assert_eq!(canonical_key("https://example.com/"), "web:example.com");
    }

    #[test]
    fn dedup_entre_sources_et_corroboration() {
        let mut wl = Watchlist::default();
        let report = wl.ingest(&[
            sig("https://github.com/acme/tool", SensorKind::GithubSearch, "q1"),
            sig("https://github.com/Acme/Tool", SensorKind::Awesome, "l1"),
            sig("https://github.com/acme/tool", SensorKind::HackerNews, "hn1"),
        ]);
        assert_eq!(report.candidates_created, 1);
        assert_eq!(report.candidates_merged, 2);
        let c = wl.candidates.get("gh:acme/tool").unwrap();
        assert_eq!(c.source_count(), 3);
    }

    #[test]
    fn meme_source_meme_reference_ne_compte_qu_une_fois() {
        let mut wl = Watchlist::default();
        let first = wl.ingest(&[sig("https://github.com/a/b", SensorKind::Rss, "guid-1")]);
        assert_eq!(first.candidates_created, 1);
        let second = wl.ingest(&[sig("https://github.com/a/b", SensorKind::Rss, "guid-1")]);
        assert_eq!(second.duplicates_within_batch, 1);
        assert_eq!(wl.candidates["gh:a/b"].provenance.len(), 1);
    }

    #[test]
    fn ordre_independant_dans_le_lot() {
        let batch = vec![
            sig("https://github.com/x/1", SensorKind::Awesome, "a"),
            sig("https://github.com/x/2", SensorKind::Inbox, "b"),
            sig("https://github.com/x/1", SensorKind::Rss, "c"),
        ];
        let mut a = Watchlist::default();
        let mut b = Watchlist::default();
        a.ingest(&batch);
        let mut rev = batch.clone();
        rev.reverse();
        b.ingest(&rev);
        assert_eq!(a.candidates.len(), b.candidates.len());
        for (id, ca) in &a.candidates {
            let cb = &b.candidates[id];
            assert_eq!(ca.source_count(), cb.source_count());
            assert_eq!(ca.status, cb.status);
        }
    }

    #[test]
    fn domaine_non_outil_filtre() {
        let mut wl = Watchlist::default();
        let report = wl.ingest(&[sig("https://www.youtube.com/watch?v=abc", SensorKind::Rss, "r1")]);
        assert_eq!(report.filtered, 1);
        let c = wl.candidates.values().next().unwrap();
        assert_eq!(c.status, CandidateStatus::Filtered);
        assert!(c.reason.as_deref().unwrap().contains("non-outil"));
    }

    #[test]
    fn texte_le_plus_long_gagne_et_meta_preservee() {
        let mut wl = Watchlist::default();
        let mut s1 = sig("https://github.com/a/b", SensorKind::GithubSearch, "1");
        s1.text = "court".into();
        s1.meta.insert("stars".into(), "1200".into());
        let mut s2 = sig("https://github.com/a/b", SensorKind::HackerNews, "2");
        s2.text = "une description beaucoup plus longue et utile".into();
        wl.ingest(&[s1, s2]);
        let c = &wl.candidates["gh:a/b"];
        assert!(c.text.contains("beaucoup plus longue"));
        assert_eq!(c.meta.get("stars").map(String::as_str), Some("1200"));
    }

    #[test]
    fn promotion_par_priorite_pas_par_ordre_d_arrivee() {
        let mut wl = Watchlist::default();
        let mut low = sig("https://github.com/a/low", SensorKind::Awesome, "1");
        low.score = Some(10.0);
        let mut high = sig("https://github.com/a/high", SensorKind::GithubSearch, "2");
        high.score = Some(900.0);
        wl.ingest(&[low, high]);
        let promoted = wl.promote_top(1, &|c| c.best_score());
        assert_eq!(promoted, vec!["gh:a/high".to_string()]);
        assert_eq!(wl.candidates["gh:a/low"].status, CandidateStatus::New);
    }

    #[test]
    fn rejet_impossible_sur_un_candidat_deja_promu() {
        let mut wl = Watchlist::default();
        wl.ingest(&[sig("https://github.com/a/b", SensorKind::Awesome, "1")]);
        wl.promote_top(1, &|c| c.best_score());
        assert!(!wl.reject("gh:a/b", "trop tard"));
        assert!(!wl.reject("inconnu", "x"));
    }
}

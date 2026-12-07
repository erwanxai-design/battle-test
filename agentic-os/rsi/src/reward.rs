//! Élément **② RSI** — Fonction de récompense / critère de réussite.
//!
//! C'est *« le différentiel »* du flywheel : la mesure de l'écart entre le
//! résultat observé (dans `trace/`, élément ①) et l'objectif. Ce module
//! comble le trou `book/reward/` de la mission §4 : un **registre de
//! fonctions de récompense**, chacune avec un nom, une portée et un poids,
//! dont le composite pondéré donne le score global de la boucle.
//!
//! Règle de fer (§4) : *une récompense sans test déterministe = TODO*. Chaque
//! fonction ici est pure et déterministe : elle ne dépend que des métriques
//! mesurées (succès/échecs/coût/leçons), jamais de l'auto-évaluation de
//! l'agent.
//!
//! ```text
//! RewardScore = Σ (poidsᵢ × scoreᵢ) / Σ (poidsᵢ)      →  0.0 .. 1.0
//! ```

use std::collections::BTreeMap;

/// Portée d'une fonction de récompense (ticket / usine / système).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum RewardScope {
    /// Un ticket isolé (une tâche, un run).
    Ticket,
    /// Une usine de construction (un lot de runs).
    Factory,
    /// Le système global (le flywheel entier).
    System,
}

impl RewardScope {
    pub fn as_str(self) -> &'static str {
        match self {
            RewardScope::Ticket => "ticket",
            RewardScope::Factory => "factory",
            RewardScope::System => "system",
        }
    }
}

/// Métriques brutes nourrissant les fonctions de récompense.
///
/// Dérivée d'un [`trace::scorer::TraceScore`] (élément ①) enrichie du nombre
/// de leçons écrites (élément ③) : c'est la matière première de la récompense.
#[derive(Debug, Clone, PartialEq)]
pub struct RewardMetrics {
    /// Succès déterministes (`task.done`).
    pub successes: usize,
    /// Échecs déterministes (`task.failed`).
    pub failures: usize,
    /// Coût total en USD (somme des snapshots `budget.line`).
    pub cost_usd: f64,
    /// Nombre de leçons écrites (`lesson.written`).
    pub lessons: usize,
}

impl RewardMetrics {
    /// Construit des métriques vides.
    pub fn empty() -> Self {
        RewardMetrics { successes: 0, failures: 0, cost_usd: 0.0, lessons: 0 }
    }

    /// Taux de succès déterministe (0.0 .. 1.0 ; 0.0 si aucune tentative).
    pub fn success_rate(&self) -> f64 {
        let total = self.successes + self.failures;
        if total == 0 {
            0.0
        } else {
            self.successes as f64 / total as f64
        }
    }

    /// Coût par succès (+inf si aucun succès → pénalise l'échec).
    pub fn cost_per_success(&self) -> f64 {
        if self.successes == 0 {
            f64::INFINITY
        } else {
            self.cost_usd / self.successes as f64
        }
    }
}

/// Une fonction de récompense : un nom, une portée, un poids et un score.
///
/// Le score est **pur et déterministe** : `0.0 .. 1.0`, plus élevé = mieux
/// le système satisfait l'objectif associé à cette fonction.
#[derive(Debug, Clone)]
pub struct RewardFunction {
    pub name: String,
    pub scope: RewardScope,
    /// Poids relatif (≥ 0). 0 = fonction désactivée.
    pub weight: f64,
    /// Calcul pur du score à partir des métriques.
    pub f: fn(&RewardMetrics) -> f64,
}

impl RewardFunction {
    /// Crée une fonction de récompense.
    pub fn new(
        name: &str,
        scope: RewardScope,
        weight: f64,
        f: fn(&RewardMetrics) -> f64,
    ) -> Self {
        RewardFunction {
            name: name.to_string(),
            scope,
            weight: weight.max(0.0),
            f,
        }
    }

    /// Évalue la fonction (retourne `0.0` si le poids est nul).
    pub fn evaluate(&self, m: &RewardMetrics) -> f64 {
        if self.weight == 0.0 {
            return 0.0;
        }
        (self.f)(m).clamp(0.0, 1.0)
    }
}

/// Pondération canonique par défaut (déterministe, testable).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RewardWeights {
    /// Poids de la réussite déterministe (succès vs échecs).
    pub success: f64,
    /// Poids de l'efficience (coût par succès bas = bon).
    pub efficiency: f64,
    /// Poids de l'apprentissage (taux de leçons).
    pub learning: f64,
}

impl Default for RewardWeights {
    fn default() -> Self {
        RewardWeights { success: 0.5, efficiency: 0.3, learning: 0.2 }
    }
}

/// Registre de fonctions de récompense — le cœur de l'élément ②.
///
/// Enregistre des fonctions par nom (unicité) et calcule le **score composite
/// pondéré** : moyenne des scores des fonctions actives, normalize par le
/// total des poids.
#[derive(Debug, Clone, Default)]
pub struct RewardRegistry {
    functions: BTreeMap<String, RewardFunction>,
}

impl RewardRegistry {
    /// Registry vide.
    pub fn new() -> Self {
        RewardRegistry { functions: BTreeMap::new() }
    }

    /// Enregistre (ou remplace) une fonction par son nom.
    pub fn register(&mut self, f: RewardFunction) {
        self.functions.insert(f.name.clone(), f);
    }

    /// Construit le registre canonique (réussite / efficience / apprentissage).
    pub fn canonical(weights: RewardWeights) -> Self {
        let mut r = RewardRegistry::new();
        r.register(RewardFunction::new(
            "success_rate",
            RewardScope::System,
            weights.success,
            |m| m.success_rate(),
        ));
        r.register(RewardFunction::new(
            "efficiency",
            RewardScope::System,
            weights.efficiency,
            |m| {
                // coût 0 → 1.0 ; coût >= 1.0 → 0.0 (linéaire, déterministe).
                if m.cost_per_success().is_finite() {
                    (1.0 - (m.cost_per_success() / 1.0).min(1.0)).clamp(0.0, 1.0)
                } else {
                    0.0
                }
            },
        ));
        r.register(RewardFunction::new(
            "learning",
            RewardScope::System,
            weights.learning,
            |m| {
                // taux de leçon : leçons / (succès + échecs + 1) → 0..1.
                let base = (m.successes + m.failures) as f64 + 1.0;
                m.lessons as f64 / base
            },
        ));
        r
    }

    /// Nombre de fonctions enregistrées.
    pub fn len(&self) -> usize {
        self.functions.len()
    }

    pub fn is_empty(&self) -> bool {
        self.functions.is_empty()
    }

    /// Consulte une fonction par nom.
    pub fn get(&self, name: &str) -> Option<&RewardFunction> {
        self.functions.get(name)
    }

    /// Toutes les fonctions (ordre canonique par nom).
    pub fn functions(&self) -> impl Iterator<Item = &RewardFunction> {
        self.functions.values()
    }

    /// Score composite pondéré (0.0 .. 1.0).
    ///
    /// Si aucune fonction active (poids > 0), retourne `0.0`.
    pub fn composite(&self, m: &RewardMetrics) -> f64 {
        let mut num = 0.0;
        let mut den = 0.0;
        for f in self.functions.values() {
            if f.weight <= 0.0 {
                continue;
            }
            num += f.weight * f.evaluate(m);
            den += f.weight;
        }
        if den <= 0.0 {
            0.0
        } else {
            (num / den).clamp(0.0, 1.0)
        }
    }

    /// Détail du score (par fonction) pour le diagnostic.
    pub fn breakdown(&self, m: &RewardMetrics) -> Vec<(String, f64, f64)> {
        let mut out = Vec::new();
        for f in self.functions.values() {
            out.push((f.name.clone(), f.weight, f.evaluate(m)));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_canonique_trois_fonctions() {
        let r = RewardRegistry::canonical(RewardWeights::default());
        assert_eq!(r.len(), 3);
        assert!(r.get("success_rate").is_some());
        assert!(r.get("efficiency").is_some());
        assert!(r.get("learning").is_some());
    }

    #[test]
    fn composite_succeurs_eleve() {
        let r = RewardRegistry::canonical(RewardWeights::default());
        let m = RewardMetrics { successes: 10, failures: 0, cost_usd: 0.5, lessons: 5 };
        // succès = 1.0, efficience = 0.5, learning = 5/11 ≈ 0.45
        // composite = (0.5*1 + 0.3*0.5 + 0.2*0.45) = 0.5+0.15+0.09 = 0.74
        let s = r.composite(&m);
        assert!(s > 0.70 && s < 0.80, "composite = {s}");
    }

    #[test]
    fn composite_echecs_presque_zero() {
        let r = RewardRegistry::canonical(RewardWeights::default());
        let m = RewardMetrics { successes: 0, failures: 10, cost_usd: 0.0, lessons: 0 };
        let s = r.composite(&m);
        assert!(s < 0.20, "échecs → composite faible = {s}");
    }

    #[test]
    fn fonction_poids_nul_ignoree() {
        let mut r = RewardRegistry::new();
        r.register(RewardFunction::new("deja", RewardScope::Ticket, 0.0, |_| 1.0));
        let m = RewardMetrics::empty();
        assert_eq!(r.composite(&m), 0.0);
    }

    #[test]
    fn metrics_complementaires() {
        let m = RewardMetrics { successes: 2, failures: 2, cost_usd: 1.0, lessons: 3 };
        assert_eq!(m.success_rate(), 0.5);
        assert_eq!(m.cost_per_success(), 0.5);
    }

    #[test]
    fn breakdown_detail_complet() {
        let r = RewardRegistry::canonical(RewardWeights::default());
        let b = r.breakdown(&RewardMetrics { successes: 1, failures: 0, cost_usd: 0.0, lessons: 0 });
        assert_eq!(b.len(), 3);
        for (name, _w, score) in &b {
            assert!(*score >= 0.0 && *score <= 1.0, "{name} score hors [0,1]");
        }
    }
}

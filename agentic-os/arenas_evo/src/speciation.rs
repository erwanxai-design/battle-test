//! Moteur de Spéciation — les trois issues d'une mutation.
//!
//! Chaque hypothèse est testée en **isolement reproductif** (branche Git
//! isolée, cage Landlock dédiée). À la fin de l'époque d'évaluation, le
//! moteur applique l'une des trois règles :
//!
//! | Règle    | Condition                                          | Action                                |
//! |----------|----------------------------------------------------|---------------------------------------|
//! | PROMOTE  | `fitness_mutant > fitness_parent × 1.10` (+10 %)   | La mutation devient le cerveau actif  |
//! | NICHE    | `niche_score > 0.90` (spécialiste d'une tâche)     | Gardée en réserve (branche vivante)   |
//! | EXTINCT  | sinon                                              | La branche meurt, archivée            |
//!
//! La **pénalité de complexité** est soustraite de la fitness du mutant :
//! un mutant qui ajoute des nœuds sans gain net est pénalisé, ce qui
//! empêche la dérive génétique (bloat).

use crate::genome::CognitiveGraph;
use crate::hypothesis::Hypothesis;
use serde::{Deserialize, Serialize};

/// Décision de spéciation pour une mutation donnée.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum SpeciationDecision {
    /// La mutation est promue : elle devient le cerveau actif.
    Promote,
    /// La mutation est un spécialiste de niche : gardée en réserve.
    Niche,
    /// La mutation est éteinte : branche archivée.
    Extinct,
}

/// Résultat complet d'une tentative de spéciation.
#[derive(Debug, Clone)]
pub struct SpeciationOutcome {
    /// Branche Git de la tentative (`spec-gen{N}-{slug}`).
    pub git_branch: String,
    /// L'hypothèse testée.
    pub hypothesis: Hypothesis,
    /// Décision finale.
    pub decision: SpeciationDecision,
    /// Fitness du parent (cerveau actif avant mutation).
    pub parent_fitness: f64,
    /// Fitness du mutant (après mutation + pénalité de complexité).
    pub mutant_fitness: f64,
    /// Score de niche (0.0 à 1.0) : spécialisation sur une tâche ciblée.
    pub niche_score: f64,
    /// Pénalité de complexité appliquée au mutant.
    pub complexity_penalty: f64,
    /// Raison lisible de la décision.
    pub reason: String,
}

/// Le moteur de spéciation.
pub struct SpeciationEngine {
    /// Seuil de promotion : le mutant doit être X % meilleur que le parent.
    pub promote_threshold: f64,
    /// Seuil de niche : score de spécialisation minimum pour survivre.
    pub niche_threshold: f64,
    /// Pénalité par nœud ajouté au-dessus du parent (anti-bloat).
    pub complexity_penalty_per_node: f64,
}

impl Default for SpeciationEngine {
    fn default() -> Self {
        Self {
            promote_threshold: 0.10, // +10 %
            niche_threshold: 0.90,
            complexity_penalty_per_node: 5.0,
        }
    }
}

impl SpeciationEngine {
    /// Évalue une tentative de spéciation.
    ///
    /// - `parent_graph` : le cerveau actif (avant mutation).
    /// - `mutant_graph` : le cerveau muté (branche isolée).
    /// - `parent_fitness` : fitness Pareto du parent sur l'époque.
    /// - `mutant_fitness` : fitness Pareto du mutant (avant pénalité).
    /// - `niche_fitness` : fitness du mutant sur la niche ciblée (0 si non mesuré).
    /// - `niche_target_fitness` : fitness du parent sur la même niche.
    pub fn evaluate(
        &self,
        generation: u32,
        hypothesis: &Hypothesis,
        parent_graph: &CognitiveGraph,
        mutant_graph: &CognitiveGraph,
        parent_fitness: f64,
        mutant_fitness: f64,
        niche_fitness: f64,
        niche_target_fitness: f64,
    ) -> SpeciationOutcome {
        // Branche Git déterministe
        let git_branch = format!("spec-gen{}-{}", generation, hypothesis.slug());

        // Pénalité de complexité : chaque nœud ajouté coûte
        let node_delta = mutant_graph.complexity() as i64 - parent_graph.complexity() as i64;
        let complexity_penalty = (node_delta.max(0) as f64) * self.complexity_penalty_per_node;
        let adjusted_mutant = mutant_fitness - complexity_penalty;

        // Score de niche : ratio mutant/parent sur la niche ciblée
        let niche_score = if niche_target_fitness > 0.0 {
            (niche_fitness / niche_target_fitness).min(2.0)
        } else if niche_fitness > 0.0 {
            1.0
        } else {
            0.0
        };

        // Règle 1 : PROMOTE si +10 % meilleur que le parent
        let promote_cutoff = parent_fitness * (1.0 + self.promote_threshold);
        if parent_fitness > 0.0 && adjusted_mutant > promote_cutoff {
            return SpeciationOutcome {
                git_branch,
                hypothesis: hypothesis.clone(),
                decision: SpeciationDecision::Promote,
                parent_fitness,
                mutant_fitness: adjusted_mutant,
                niche_score,
                complexity_penalty,
                reason: format!(
                    "Mutant {:.1} % meilleur que le parent ({:.3} > {:.3})",
                    self.promote_threshold * 100.0,
                    adjusted_mutant,
                    promote_cutoff
                ),
            };
        }

        // Règle 2 : NICHE si spécialiste de niche (> 0.90)
        if niche_score > self.niche_threshold {
            return SpeciationOutcome {
                git_branch,
                hypothesis: hypothesis.clone(),
                decision: SpeciationDecision::Niche,
                parent_fitness,
                mutant_fitness: adjusted_mutant,
                niche_score,
                complexity_penalty,
                reason: format!(
                    "Spécialiste de niche (score {:.3} > {:.2}) — conservé en réserve",
                    niche_score, self.niche_threshold
                ),
            };
        }

        // Règle 3 : EXTINCT sinon
        SpeciationOutcome {
            git_branch,
            hypothesis: hypothesis.clone(),
            decision: SpeciationDecision::Extinct,
            parent_fitness,
            mutant_fitness: adjusted_mutant,
            niche_score,
            complexity_penalty,
            reason: format!(
                "Pas assez meilleur ({:.3} ≤ {:.3}) ni spécialiste ({:.3} ≤ {:.2})",
                adjusted_mutant, promote_cutoff, niche_score, self.niche_threshold
            ),
        }
    }

    /// Applique une décision au cerveau actif :
    /// - PROMOTE → le mutant remplace le parent (copie du topology.json).
    /// - NICHE / EXTINCT → le cerveau actif ne change pas.
    ///
    /// Retourne `true` si le cerveau actif a été remplacé.
    pub fn apply_decision(
        &self,
        outcome: &SpeciationOutcome,
        active: &mut CognitiveGraph,
        mutant: &CognitiveGraph,
    ) -> bool {
        if outcome.decision == SpeciationDecision::Promote {
            *active = mutant.clone();
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::CognitiveGraph;

    fn graph_with_nodes(n: usize) -> CognitiveGraph {
        let mut nodes = vec![
            r#"{"id": "entry", "type": "entry", "budget_tokens": 0}"#.to_string(),
            r#"{"id": "exit", "type": "exit", "budget_tokens": 0}"#.to_string(),
        ];
        for i in 0..n {
            nodes.push(format!(
                r#"{{"id": "w{}", "type": "skill_worker", "budget_tokens": 500}}"#,
                i
            ));
        }
        let nodes_json = nodes.join(",");
        CognitiveGraph::from_json(&format!(
            r#"{{"name": "t", "version": 1, "nodes": [{}], "edges": [], "global_budget_tokens": 5000, "max_concurrent_workers": 1}}"#,
            nodes_json
        ))
        .unwrap()
    }

    fn engine() -> SpeciationEngine {
        SpeciationEngine::default()
    }

    #[test]
    fn promotes_when_mutant_is_10_percent_better() {
        let parent = graph_with_nodes(3);
        let mutant = graph_with_nodes(3); // même complexité
        let h = Hypothesis::IncreaseBudget { node: "w0".into(), delta: 100 };
        let out = engine().evaluate(1, &h, &parent, &mutant, 100.0, 115.0, 0.0, 0.0);
        assert_eq!(out.decision, SpeciationDecision::Promote);
    }

    #[test]
    fn does_not_promote_below_threshold() {
        let parent = graph_with_nodes(3);
        let mutant = graph_with_nodes(3);
        let h = Hypothesis::IncreaseBudget { node: "w0".into(), delta: 100 };
        // 105 < 110 (100 × 1.10)
        let out = engine().evaluate(1, &h, &parent, &mutant, 100.0, 105.0, 0.0, 0.0);
        assert_eq!(out.decision, SpeciationDecision::Extinct);
    }

    #[test]
    fn keeps_niche_specialist_even_if_not_globally_better() {
        let parent = graph_with_nodes(3);
        let mutant = graph_with_nodes(3);
        let h = Hypothesis::SplitWorker {
            node: "w0".into(),
            left: "w0a".into(),
            right: "w0b".into(),
        };
        // Globalement moins bon (90 < 110) mais spécialiste (0.95 > 0.90)
        let out = engine().evaluate(1, &h, &parent, &mutant, 100.0, 90.0, 95.0, 100.0);
        assert_eq!(out.decision, SpeciationDecision::Niche);
    }

    #[test]
    fn complexity_penalty_blocks_bloated_mutant() {
        let parent = graph_with_nodes(3); // complexité 3
        let mutant = graph_with_nodes(6); // complexité 6 → +3 nœuds → pénalité 15
        let h = Hypothesis::AddCache { before: "w0".into() };
        let out = engine().evaluate(1, &h, &parent, &mutant, 100.0, 120.0, 0.0, 0.0);
        // 120 − 15 = 105 < 110 → pas promu
        assert_eq!(out.decision, SpeciationDecision::Extinct);
        assert_eq!(out.complexity_penalty, 15.0);
    }

    #[test]
    fn apply_decision_replaces_active_only_on_promote() {
        let mut active = graph_with_nodes(3);
        let mutant = graph_with_nodes(4);
        let h = Hypothesis::AddCache { before: "w0".into() };

        // Extinct → pas de changement
        let extinct_out = engine().evaluate(1, &h, &active, &mutant, 100.0, 50.0, 0.0, 0.0);
        assert!(!engine().apply_decision(&extinct_out, &mut active, &mutant));
        assert_eq!(active.complexity(), 3);

        // Promote → le mutant remplace le cerveau actif
        let promote_out = engine().evaluate(1, &h, &active, &mutant, 100.0, 200.0, 0.0, 0.0);
        assert!(engine().apply_decision(&promote_out, &mut active, &mutant));
        assert_eq!(active.complexity(), 4);
    }

    #[test]
    fn branch_name_is_deterministic() {
        let parent = graph_with_nodes(2);
        let mutant = graph_with_nodes(2);
        let h = Hypothesis::AddMemory;
        let out1 = engine().evaluate(3, &h, &parent, &mutant, 10.0, 10.0, 0.0, 0.0);
        let out2 = engine().evaluate(3, &h, &parent, &mutant, 10.0, 10.0, 0.0, 0.0);
        assert_eq!(out1.git_branch, out2.git_branch);
        assert_eq!(out1.git_branch, "spec-gen3-add-memory");
    }
}

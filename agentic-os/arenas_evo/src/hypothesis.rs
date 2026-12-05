//! Hypothèses de mutation — les "gènes" de la Spéciation.
//!
//! Chaque hypothèse est une mutation guidée et testable du `topology.json`.
//! Contrairement à une mutation aléatoire, elle porte une **prédiction
//! explicite** (ex: "ajouter un cache réduira les tokens de 20 %").
//! La branche Git `spec-gen{N}-{hypothèse}` documente l'intention.

use crate::genome::{CognitiveGraph, Node, NodeType};
use serde::{Deserialize, Serialize};

/// Une hypothèse de mutation sur le graphe cognitif.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum Hypothesis {
    /// Ajoute un nœud de cache avant un worker donné.
    AddCache { before: String },
    /// Ajoute un nœud de mémoire à long terme.
    AddMemory,
    /// Augmente le budget d'un nœud (ex: plus de contexte pour le codeur).
    IncreaseBudget { node: String, delta: u64 },
    /// Réduit le budget d'un nœud (ex: le juge gaspille des tokens).
    DecreaseBudget { node: String, delta: u64 },
    /// Ajoute une arête directe (raccourci dans le graphe).
    Shortcut { from: String, to: String },
    /// Supprime un nœud jugé inutile (simplification).
    RemoveNode { id: String },
    /// Divise un worker surchargé en deux spécialistes.
    SplitWorker { node: String, left: String, right: String },
}

impl Hypothesis {
    /// Nom court pour la branche Git (`spec-gen{N}-{slug}`).
    pub fn slug(&self) -> String {
        match self {
            Hypothesis::AddCache { before } => format!("cache-before-{}", before),
            Hypothesis::AddMemory => "add-memory".to_string(),
            Hypothesis::IncreaseBudget { node, delta } => {
                format!("budget-up-{}-{}", node, delta)
            }
            Hypothesis::DecreaseBudget { node, delta } => {
                format!("budget-down-{}-{}", node, delta)
            }
            Hypothesis::Shortcut { from, to } => format!("shortcut-{}-{}", from, to),
            Hypothesis::RemoveNode { id } => format!("remove-{}", id),
            Hypothesis::SplitWorker { node, left, right } => {
                format!("split-{}-{}-{}", node, left, right)
            }
        }
    }

    /// Description lisible de l'hypothèse (pour le journal d'évolution).
    pub fn describe(&self) -> String {
        match self {
            Hypothesis::AddCache { before } => {
                format!("Ajouter un cache avant '{}'", before)
            }
            Hypothesis::AddMemory => "Ajouter une mémoire à long terme".to_string(),
            Hypothesis::IncreaseBudget { node, delta } => {
                format!("Augmenter le budget de '{}' de {} tokens", node, delta)
            }
            Hypothesis::DecreaseBudget { node, delta } => {
                format!("Réduire le budget de '{}' de {} tokens", node, delta)
            }
            Hypothesis::Shortcut { from, to } => {
                format!("Raccourci direct '{}' → '{}'", from, to)
            }
            Hypothesis::RemoveNode { id } => {
                format!("Supprimer le nœud '{}'", id)
            }
            Hypothesis::SplitWorker { node, left, right } => {
                format!("Diviser '{}' en '{}' + '{}'", node, left, right)
            }
        }
    }

    /// Applique la mutation au graphe. Retourne `Err` si la mutation
    /// est invalide (nœud absent, cycle introduit, etc.).
    pub fn apply(&self, graph: &mut CognitiveGraph) -> Result<(), String> {
        match self {
            Hypothesis::AddCache { before } => {
                if graph.node(before).is_none() {
                    return Err(format!("Nœud absent: {}", before));
                }
                let cache_id = format!("cache_{}", before);
                let cache = Node {
                    id: cache_id.clone(),
                    node_type: NodeType::Cache,
                    budget_tokens: 50,
                    desc: format!("Cache des résultats de {}", before),
                };
                if !graph.add_node(cache) {
                    return Err(format!("Cache déjà présent: {}", cache_id));
                }
                // Rediriger les entrées de `before` vers le cache
                let preds: Vec<String> = graph.predecessors(before).iter().map(|s| s.to_string()).collect();
                for p in preds {
                    graph.remove_edge(&p, before);
                    graph.add_edge(&p, &cache_id);
                }
                graph.add_edge(&cache_id, before);
                Ok(())
            }

            Hypothesis::AddMemory => {
                let mem = Node {
                    id: "memory".into(),
                    node_type: NodeType::Memory,
                    budget_tokens: 200,
                    desc: "Mémoire à long terme entre les sessions".into(),
                };
                if !graph.add_node(mem) {
                    return Err("Nœud 'memory' déjà présent".into());
                }
                // Branche la mémoire entre entry et le premier nœud utile
                if let Some(first) = graph.nodes.iter().find(|n| {
                    matches!(n.node_type, NodeType::Classifier | NodeType::FanOut)
                }) {
                    let first_id = first.id.clone();
                    graph.add_edge("memory", &first_id);
                    // Rediriger entry → memory au lieu de entry → first
                    graph.remove_edge("entry", &first_id);
                    graph.add_edge("entry", "memory");
                }
                Ok(())
            }

            Hypothesis::IncreaseBudget { node, delta } => {
                let n = graph
                    .node_mut(node)
                    .ok_or_else(|| format!("Nœud absent: {}", node))?;
                n.budget_tokens += delta;
                Ok(())
            }

            Hypothesis::DecreaseBudget { node, delta } => {
                let n = graph
                    .node_mut(node)
                    .ok_or_else(|| format!("Nœud absent: {}", node))?;
                n.budget_tokens = n.budget_tokens.saturating_sub(*delta);
                Ok(())
            }

            Hypothesis::Shortcut { from, to } => {
                if graph.node(from).is_none() || graph.node(to).is_none() {
                    return Err(format!("Nœud absent: {} ou {}", from, to));
                }
                if !graph.add_edge(from, to) {
                    return Err(format!("Arête déjà présente: {} → {}", from, to));
                }
                if graph.has_cycle() {
                    graph.remove_edge(from, to);
                    return Err("La mutation introduit un cycle".into());
                }
                Ok(())
            }

            Hypothesis::RemoveNode { id } => {
                if matches!(
                    graph.node(id).map(|n| &n.node_type),
                    Some(NodeType::Entry) | Some(NodeType::Exit)
                ) {
                    return Err("Impossible de supprimer entry/exit".into());
                }
                if !graph.remove_node(id) {
                    return Err(format!("Nœud absent: {}", id));
                }
                Ok(())
            }

            Hypothesis::SplitWorker { node, left, right } => {
                let orig_budget = graph
                    .node(node)
                    .ok_or_else(|| format!("Nœud absent: {}", node))?
                    .budget_tokens;
                if graph.node(left).is_some() || graph.node(right).is_some() {
                    return Err("Un des nœuds cibles existe déjà".into());
                }
                // On supprime l'original et on branche deux spécialistes
                let preds: Vec<String> = graph.predecessors(node).iter().map(|s| s.to_string()).collect();
                let succs: Vec<String> = graph.successors(node).iter().map(|s| s.to_string()).collect();
                graph.remove_node(node);

                let half = orig_budget / 2;
                graph.add_node(Node {
                    id: left.clone(),
                    node_type: NodeType::SkillWorker,
                    budget_tokens: half,
                    desc: format!("Spécialiste gauche (ex-{})", node),
                });
                graph.add_node(Node {
                    id: right.clone(),
                    node_type: NodeType::SkillWorker,
                    budget_tokens: orig_budget - half,
                    desc: format!("Spécialiste droite (ex-{})", node),
                });

                for p in &preds {
                    graph.add_edge(p, left);
                    graph.add_edge(p, right);
                }
                for s in &succs {
                    graph.add_edge(left, s);
                    graph.add_edge(right, s);
                }
                Ok(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::genome::CognitiveGraph;

    fn graph() -> CognitiveGraph {
        CognitiveGraph::from_json(
            r#"{
            "name": "test",
            "version": 1,
            "nodes": [
                {"id": "entry", "type": "entry", "budget_tokens": 0},
                {"id": "classifier", "type": "classifier", "budget_tokens": 400},
                {"id": "worker", "type": "skill_worker", "budget_tokens": 1000},
                {"id": "exit", "type": "exit", "budget_tokens": 0}
            ],
            "edges": [
                {"from": "entry", "to": "classifier"},
                {"from": "classifier", "to": "worker"},
                {"from": "worker", "to": "exit"}
            ],
            "global_budget_tokens": 5000,
            "max_concurrent_workers": 1
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn add_cache_inserts_node_and_rewires() {
        let mut g = graph();
        let h = Hypothesis::AddCache { before: "worker".into() };
        h.apply(&mut g).unwrap();
        assert!(g.node("cache_worker").is_some());
        // classifier → cache_worker → worker
        assert!(g.edges.iter().any(|e| e.from == "classifier" && e.to == "cache_worker"));
        assert!(g.edges.iter().any(|e| e.from == "cache_worker" && e.to == "worker"));
        assert!(!g.has_cycle());
    }

    #[test]
    fn increase_budget_works() {
        let mut g = graph();
        Hypothesis::IncreaseBudget { node: "worker".into(), delta: 500 }
            .apply(&mut g)
            .unwrap();
        assert_eq!(g.node("worker").unwrap().budget_tokens, 1500);
    }

    #[test]
    fn decrease_budget_saturates_at_zero() {
        let mut g = graph();
        Hypothesis::DecreaseBudget { node: "worker".into(), delta: 99999 }
            .apply(&mut g)
            .unwrap();
        assert_eq!(g.node("worker").unwrap().budget_tokens, 0);
    }

    #[test]
    fn shortcut_rejects_cycles() {
        let mut g = graph();
        // worker → entry créerait un cycle
        let h = Hypothesis::Shortcut { from: "worker".into(), to: "entry".into() };
        assert!(h.apply(&mut g).is_err());
        // la tentative ne doit pas laisser d'arête derrière
        assert!(!g.edges.iter().any(|e| e.from == "worker" && e.to == "entry"));
    }

    #[test]
    fn cannot_remove_entry_or_exit() {
        let mut g = graph();
        assert!(Hypothesis::RemoveNode { id: "entry".into() }.apply(&mut g).is_err());
        assert!(Hypothesis::RemoveNode { id: "exit".into() }.apply(&mut g).is_err());
    }

    #[test]
    fn split_worker_creates_two_specialists() {
        let mut g = graph();
        let h = Hypothesis::SplitWorker {
            node: "worker".into(),
            left: "worker_a".into(),
            right: "worker_b".into(),
        };
        h.apply(&mut g).unwrap();
        assert!(g.node("worker_a").is_some());
        assert!(g.node("worker_b").is_some());
        assert!(g.node("worker").is_none());
        // Les budgets sont divisés
        assert_eq!(g.node("worker_a").unwrap().budget_tokens, 500);
        assert_eq!(g.node("worker_b").unwrap().budget_tokens, 500);
        assert!(!g.has_cycle());
    }

    #[test]
    fn slug_is_git_safe() {
        let h = Hypothesis::AddCache { before: "code_worker".into() };
        assert_eq!(h.slug(), "cache-before-code_worker");
        let h2 = Hypothesis::IncreaseBudget { node: "llm_judge".into(), delta: 200 };
        assert_eq!(h2.slug(), "budget-up-llm_judge-200");
    }
}

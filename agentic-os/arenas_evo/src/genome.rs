//! Graphe cognitif mutable — le "genome" du Harness (Bloc 3).
//!
//! Charge, sauvegarde et mute `genome/topologies/active_brain.json`.
//! Le graphe est un DAG : nœuds typés + arêtes directionnelles + budgets.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Type d'un nœud du graphe cognitif.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeType {
    /// Point d'entrée (aucun budget).
    Entry,
    /// Routeur de tâches (classifier).
    Classifier,
    /// Distributeur parallèle (fan_out).
    FanOut,
    /// Travailleur spécialisé (skill_worker).
    SkillWorker,
    /// Juge de qualité interne (llm_judge).
    LlmJudge,
    /// Fusionne les sorties parallèles.
    Merge,
    /// Sortie finale (aucun budget).
    Exit,
    /// Nœud de cache (peut être ajouté par mutation).
    Cache,
    /// Nœud de mémoire à long terme.
    Memory,
}

/// Un nœud du graphe cognitif.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Node {
    pub id: String,
    #[serde(rename = "type")]
    pub node_type: NodeType,
    #[serde(default)]
    pub budget_tokens: u64,
    #[serde(default)]
    pub desc: String,
}

/// Une arête directionnelle entre deux nœuds.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Edge {
    pub from: String,
    pub to: String,
}

/// Le graphe cognitif complet (équivalent de `topology.json`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CognitiveGraph {
    pub name: String,
    pub version: u32,
    #[serde(default)]
    pub description: String,
    pub nodes: Vec<Node>,
    pub edges: Vec<Edge>,
    pub global_budget_tokens: u64,
    pub max_concurrent_workers: u32,
}

impl CognitiveGraph {
    /// Charge un graphe depuis une chaîne JSON.
    pub fn from_json(json: &str) -> Result<Self, String> {
        serde_json::from_str(json).map_err(|e| format!("JSON invalide: {}", e))
    }

    /// Sérialise le graphe en JSON (format identique à `active_brain.json`).
    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self).unwrap_or_default()
    }

    /// Retourne le nœud avec l'id donné.
    pub fn node(&self, id: &str) -> Option<&Node> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Retourne le nœud mutable avec l'id donné.
    pub fn node_mut(&mut self, id: &str) -> Option<&mut Node> {
        self.nodes.iter_mut().find(|n| n.id == id)
    }

    /// Ajoute un nœud. Retourne `false` si l'id existe déjà.
    pub fn add_node(&mut self, node: Node) -> bool {
        if self.node(&node.id).is_some() {
            return false;
        }
        self.nodes.push(node);
        true
    }

    /// Supprime un nœud et toutes ses arêtes. Retourne `false` si absent.
    pub fn remove_node(&mut self, id: &str) -> bool {
        let before = self.nodes.len();
        self.nodes.retain(|n| n.id != id);
        if self.nodes.len() == before {
            return false;
        }
        self.edges.retain(|e| e.from != id && e.to != id);
        true
    }

    /// Ajoute une arête. Retourne `false` si elle existe déjà ou si
    /// l'un des nœuds est absent (sécurité du DAG).
    pub fn add_edge(&mut self, from: &str, to: &str) -> bool {
        if self.node(from).is_none() || self.node(to).is_none() {
            return false;
        }
        if self.edges.iter().any(|e| e.from == from && e.to == to) {
            return false;
        }
        self.edges.push(Edge {
            from: from.to_string(),
            to: to.to_string(),
        });
        true
    }

    /// Supprime une arête. Retourne `false` si absente.
    pub fn remove_edge(&mut self, from: &str, to: &str) -> bool {
        let before = self.edges.len();
        self.edges
            .retain(|e| !(e.from == from && e.to == to));
        self.edges.len() != before
    }

    /// Nombre de nœuds (hors entry/exit) — métrique de complexité.
    pub fn complexity(&self) -> usize {
        self.nodes
            .iter()
            .filter(|n| !matches!(n.node_type, NodeType::Entry | NodeType::Exit))
            .count()
    }

    /// Somme des budgets des nœuds — métrique de coût.
    pub fn total_budget(&self) -> u64 {
        self.nodes.iter().map(|n| n.budget_tokens).sum()
    }

    /// Retourne les voisins sortants d'un nœud.
    pub fn successors(&self, id: &str) -> Vec<&str> {
        self.edges
            .iter()
            .filter(|e| e.from == id)
            .map(|e| e.to.as_str())
            .collect()
    }

    /// Retourne les voisins entrants d'un nœud.
    pub fn predecessors(&self, id: &str) -> Vec<&str> {
        self.edges
            .iter()
            .filter(|e| e.to == id)
            .map(|e| e.from.as_str())
            .collect()
    }

    /// Détecte les cycles (le graphe doit rester un DAG).
    pub fn has_cycle(&self) -> bool {
        let mut adj: HashMap<&str, Vec<&str>> = HashMap::new();
        for e in &self.edges {
            adj.entry(&e.from).or_default().push(&e.to);
        }
        let mut visited = std::collections::HashSet::new();
        let mut stack = std::collections::HashSet::new();

        fn dfs<'a>(
            node: &'a str,
            adj: &HashMap<&'a str, Vec<&'a str>>,
            visited: &mut std::collections::HashSet<&'a str>,
            stack: &mut std::collections::HashSet<&'a str>,
        ) -> bool {
            if stack.contains(node) {
                return true; // cycle détecté
            }
            if visited.contains(node) {
                return false;
            }
            visited.insert(node);
            stack.insert(node);
            if let Some(next) = adj.get(node) {
                for &n in next {
                    if dfs(n, adj, visited, stack) {
                        return true;
                    }
                }
            }
            stack.remove(node);
            false
        }

        for e in &self.edges {
            if dfs(&e.from, &adj, &mut visited, &mut stack) {
                return true;
            }
        }
        false
    }

    /// Compare deux graphes et retourne le nombre de différences
    /// (nœuds ajoutés/supprimés + arêtes ajoutées/supprimées).
    pub fn diff_count(&self, other: &CognitiveGraph) -> usize {
        let self_nodes: std::collections::HashSet<&str> =
            self.nodes.iter().map(|n| n.id.as_str()).collect();
        let other_nodes: std::collections::HashSet<&str> =
            other.nodes.iter().map(|n| n.id.as_str()).collect();
        let self_edges: std::collections::HashSet<(&str, &str)> =
            self.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect();
        let other_edges: std::collections::HashSet<(&str, &str)> =
            other.edges.iter().map(|e| (e.from.as_str(), e.to.as_str())).collect();

        let node_diff = self_nodes.symmetric_difference(&other_nodes).count();
        let edge_diff = self_edges.symmetric_difference(&other_edges).count();
        node_diff + edge_diff
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_graph() -> CognitiveGraph {
        CognitiveGraph::from_json(
            r#"{
            "name": "test",
            "version": 1,
            "nodes": [
                {"id": "entry", "type": "entry", "budget_tokens": 0},
                {"id": "worker", "type": "skill_worker", "budget_tokens": 1000},
                {"id": "exit", "type": "exit", "budget_tokens": 0}
            ],
            "edges": [
                {"from": "entry", "to": "worker"},
                {"from": "worker", "to": "exit"}
            ],
            "global_budget_tokens": 5000,
            "max_concurrent_workers": 1
        }"#,
        )
        .unwrap()
    }

    #[test]
    fn loads_and_serializes_roundtrip() {
        let g = sample_graph();
        let json = g.to_json();
        let g2 = CognitiveGraph::from_json(&json).unwrap();
        assert_eq!(g.nodes.len(), g2.nodes.len());
        assert_eq!(g.edges.len(), g2.edges.len());
        assert_eq!(g.diff_count(&g2), 0);
    }

    #[test]
    fn add_and_remove_node() {
        let mut g = sample_graph();
        let cache = Node {
            id: "cache".into(),
            node_type: NodeType::Cache,
            budget_tokens: 100,
            desc: "Cache de résultats".into(),
        };
        assert!(g.add_node(cache.clone()));
        assert!(!g.add_node(cache)); // id dupliqué
        assert_eq!(g.nodes.len(), 4);
        assert!(g.remove_node("cache"));
        assert!(!g.remove_node("cache")); // déjà supprimé
        assert_eq!(g.nodes.len(), 3);
    }

    #[test]
    fn remove_node_removes_edges() {
        let mut g = sample_graph();
        assert!(g.remove_node("worker"));
        assert!(g.edges.is_empty());
    }

    #[test]
    fn edge_requires_existing_nodes() {
        let mut g = sample_graph();
        // Nœud fantôme → refusé
        assert!(!g.add_edge("entry", "ghost"));
        // Arête déjà présente dans le graphe → refusée (doublon)
        assert!(!g.add_edge("entry", "worker"));
        // Nouvelle arête valide → acceptée
        assert!(g.add_edge("worker", "entry"));
        // Dupliquée → refusée
        assert!(!g.add_edge("worker", "entry"));
    }

    #[test]
    fn detects_cycle() {
        let mut g = sample_graph();
        assert!(!g.has_cycle());
        // On crée un cycle worker → entry
        g.add_edge("worker", "entry");
        assert!(g.has_cycle());
    }

    #[test]
    fn complexity_excludes_entry_exit() {
        let g = sample_graph();
        assert_eq!(g.complexity(), 1); // seul "worker" compte
    }
}

//! Espèces candidates — les topologies cognitives en compétition.
//!
//! Chaque espèce est une architecture d'agent distincte (Bloc 3) avec son
//! propre langage, sa propre boucle de raisonnement et ses propres skills
//! (Bloc 4). Le Tournoi les confronte sur le même flux de tâches.

use serde::{Deserialize, Serialize};

/// Les topologies cognitives candidates du Tournoi.
///
/// Chaque variante représente une "espèce" avec sa propre philosophie :
/// - `ReactPy` : agent monolithique Python, boucle ReAct classique.
/// - `SwarmTs` : essaim de micro-agents TypeScript spécialisés.
/// - `ActorElixir` : architecture asynchrone pilotée par événements (BEAM).
/// - `GraphTs` : graphe de calcul déclaratif (topology.json) en TypeScript.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TopologyKind {
    /// Agent monolithique Python (ReAct) — simple, fenêtre de contexte large.
    ReactPy,
    /// Essaim de micro-agents TypeScript (Planificateur, Codeur, Critique…).
    SwarmTs,
    /// Acteurs Elixir asynchrones (BEAM) — tolérance aux pannes native.
    ActorElixir,
    /// Graphe déclaratif TypeScript (topology.json) — RSI topologique.
    GraphTs,
}

impl TopologyKind {
    /// Nom court pour l'affichage et les branches Git.
    pub fn name(&self) -> &'static str {
        match self {
            TopologyKind::ReactPy => "react_py",
            TopologyKind::SwarmTs => "swarm_ts",
            TopologyKind::ActorElixir => "actor_elixir",
            TopologyKind::GraphTs => "graph_ts",
        }
    }

    /// Langage principal de l'espèce (Bloc 3).
    pub fn language(&self) -> &'static str {
        match self {
            TopologyKind::ReactPy => "Python",
            TopologyKind::SwarmTs => "TypeScript",
            TopologyKind::ActorElixir => "Elixir",
            TopologyKind::GraphTs => "TypeScript",
        }
    }

    /// Description de la philosophie de l'espèce.
    pub fn philosophy(&self) -> &'static str {
        match self {
            TopologyKind::ReactPy => "Monolithe ReAct, contexte large",
            TopologyKind::SwarmTs => "Essaim de micro-agents spécialisés",
            TopologyKind::ActorElixir => "Acteurs asynchrones, let-it-crash",
            TopologyKind::GraphTs => "Graphe déclaratif mutable (topology.json)",
        }
    }
}

/// Une espèce candidate dans le Tournoi.
///
/// Son "ADN" est une branche Git (les Blocs 3 et 4). Son score est calculé
/// par le Juge (Axiome) à chaque époque.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SpeciesCandidate {
    /// Identifiant unique de l'espèce.
    pub id: String,
    /// Branche Git contenant l'ADN (Blocs 3 et 4).
    pub git_branch: String,
    /// Topologie cognitive de l'espèce.
    pub topology: TopologyKind,
    /// Score de fitness cumulé (Pareto).
    pub total_score: f64,
    /// Tokens totaux consommés (via Proxy FD).
    pub total_tokens: u64,
    /// Nombre de tâches réussies.
    pub tasks_succeeded: u32,
    /// Nombre total de tâches tentées.
    pub tasks_attempted: u32,
    /// Génération évolutive (0 = espèce initiale).
    pub generation: u32,
}

impl SpeciesCandidate {
    /// Crée une nouvelle espèce candidate.
    pub fn new(id: String, topology: TopologyKind) -> Self {
        let branch = format!("species/{}", topology.name());
        Self {
            id,
            git_branch: branch,
            topology,
            total_score: 0.0,
            total_tokens: 0,
            tasks_succeeded: 0,
            tasks_attempted: 0,
            generation: 0,
        }
    }

    /// Taux de réussite de l'espèce (0.0 à 1.0).
    pub fn success_rate(&self) -> f64 {
        if self.tasks_attempted == 0 {
            0.0
        } else {
            self.tasks_succeeded as f64 / self.tasks_attempted as f64
        }
    }

    /// Crée un clone muté de cette espèce (pour la génération suivante).
    pub fn mutated_clone(&self, index: usize) -> Self {
        let mutant_branch = format!("{}-mut-gen{}-{}", self.git_branch, self.generation + 1, index);
        Self {
            id: format!("{}_clone_{}", self.id, index),
            git_branch: mutant_branch,
            topology: self.topology.clone(),
            total_score: 0.0,
            total_tokens: 0,
            tasks_succeeded: 0,
            tasks_attempted: 0,
            generation: self.generation + 1,
        }
    }
}

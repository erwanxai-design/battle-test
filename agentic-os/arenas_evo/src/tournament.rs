//! Moteur du Tournoi — le cycle d'époque évolutionniste.
//!
//! Une "Époque" dure par exemple 100 tâches ou 6 heures de calcul nocturne.
//! Elle se déroule en 4 phases :
//!   1. **Évaluation** : chaque espèce traite le même flux de tâches.
//!   2. **Classement** : tri par score de fitness Pareto.
//!   3. **Sélection (Élitisme)** : on garde la moitié supérieure.
//!   4. **Mutation** : les champions sont clonés (branches Git) pour
//!      repeupler l'arène à la génération suivante.
//!
//! Le **Cross-Pollination** permet de greffer les meilleurs skills (Bloc 4)
//! d'une espèce vers une autre, grâce au contrat WIT standardisé.

use crate::fitness::{compute_fitness, FitnessInputs};
use crate::species::SpeciesCandidate;

/// Résultat d'une époque du Tournoi.
#[derive(Debug)]
pub struct TournamentResult {
    /// Classement complet (du meilleur au pire).
    pub ranking: Vec<SpeciesCandidate>,
    /// Espèces survivantes (élite).
    pub survivors: Vec<SpeciesCandidate>,
    /// Prochaine génération (survivants + clones mutés).
    pub next_generation: Vec<SpeciesCandidate>,
    /// Identifiant de l'espèce championne.
    pub champion_id: String,
}

/// Évalue une époque complète du Tournoi.
///
/// `results` contient les mesures de l'Axiome pour chaque espèce sur le
/// flux de tâches de l'époque (succès, tokens, latence, crash).
pub fn evaluate_epoch(
    mut cohort: Vec<SpeciesCandidate>,
    results: &[(String, FitnessInputs)],
) -> TournamentResult {
    // 1. Applique les mesures de l'Axiome à chaque espèce
    for (species_id, inputs) in results {
        if let Some(sp) = cohort.iter_mut().find(|s| &s.id == species_id) {
            let score = compute_fitness(inputs);
            sp.total_score += score;
            sp.total_tokens += inputs.tokens_used;
            sp.tasks_attempted += 1;
            if inputs.success {
                sp.tasks_succeeded += 1;
            }
        }
    }

    // 2. Tri décroissant selon le score de fitness Pareto
    cohort.sort_by(|a, b| {
        b.total_score
            .partial_cmp(&a.total_score)
            .unwrap_or(std::cmp::Ordering::Equal)
    });

    let champion_id = cohort
        .first()
        .map(|s| s.id.clone())
        .unwrap_or_default();

    // 3. Élitisme : on garde uniquement la moitié supérieure
    let survivors_count = (cohort.len() / 2).max(1);
    let survivors: Vec<SpeciesCandidate> =
        cohort.iter().take(survivors_count).cloned().collect();

    // 4. Clonage & Mutation des gagnants pour repeupler l'arène
    let mut next_generation = survivors.clone();
    for (idx, champ) in survivors.iter().enumerate() {
        // Création d'une nouvelle branche Git isolée à partir du champion
        // (En production : appel déterministe à git2 / std::process::Command)
        let mutant = champ.mutated_clone(idx);
        next_generation.push(mutant);
    }

    TournamentResult {
        ranking: cohort,
        survivors,
        next_generation,
        champion_id,
    }
}

/// Cross-Pollination : greffe les meilleurs skills d'une espèce vers une autre.
///
/// Grâce au contrat WIT standardisé (Bloc 4), un outil inventé et optimisé
/// par l'espèce A peut être greffé directement dans l'espèce B à l'époque
/// suivante. Retourne la liste des skills greffés.
pub fn cross_pollinate(
    source: &SpeciesCandidate,
    target: &mut SpeciesCandidate,
    skill_names: &[String],
) -> Vec<String> {
    // En production : copie des fichiers skills/ de la branche source
    // vers la branche cible, puis commit Git sur la branche cible.
    // Ici on simule en retournant les noms des skills greffés.
    eprintln!(
        "[CROSS-POLLINATION] Greffe de {} skill(s) de '{}' → '{}'",
        skill_names.len(),
        source.id,
        target.id
    );
    skill_names.to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::species::TopologyKind;

    fn make_species(id: &str, topo: TopologyKind) -> SpeciesCandidate {
        SpeciesCandidate::new(id.to_string(), topo)
    }

    #[test]
    fn best_species_becomes_champion() {
        let cohort = vec![
            make_species("a", TopologyKind::ReactPy),
            make_species("b", TopologyKind::SwarmTs),
            make_species("c", TopologyKind::ActorElixir),
            make_species("d", TopologyKind::GraphTs),
        ];
        // "b" est la plus efficace (peu de tokens, rapide)
        let results = vec![
            ("a".to_string(), FitnessInputs { success: true, tokens_used: 50000, latency_ms: 5000, crash_penalty: 0.0, complexity_penalty: 0.0 }),
            ("b".to_string(), FitnessInputs { success: true, tokens_used: 500, latency_ms: 100, crash_penalty: 0.0, complexity_penalty: 0.0 }),
            ("c".to_string(), FitnessInputs { success: true, tokens_used: 10000, latency_ms: 1000, crash_penalty: 0.0, complexity_penalty: 0.0 }),
            ("d".to_string(), FitnessInputs { success: false, tokens_used: 2000, latency_ms: 300, crash_penalty: 0.0, complexity_penalty: 0.0 }),
        ];
        let result = evaluate_epoch(cohort, &results);
        assert_eq!(result.champion_id, "b");
        // Élitisme : 4 espèces → 2 survivantes
        assert_eq!(result.survivors.len(), 2);
        // Prochaine génération : 2 survivants + 2 clones = 4
        assert_eq!(result.next_generation.len(), 4);
    }

    #[test]
    fn failed_species_ranked_last() {
        let cohort = vec![
            make_species("x", TopologyKind::ReactPy),
            make_species("y", TopologyKind::SwarmTs),
        ];
        let results = vec![
            ("x".to_string(), FitnessInputs { success: false, tokens_used: 100, latency_ms: 50, crash_penalty: 0.0, complexity_penalty: 0.0 }),
            ("y".to_string(), FitnessInputs { success: true, tokens_used: 1000, latency_ms: 200, crash_penalty: 0.0, complexity_penalty: 0.0 }),
        ];
        let result = evaluate_epoch(cohort, &results);
        assert_eq!(result.champion_id, "y");
        assert_eq!(result.ranking.last().unwrap().id, "x");
    }
}

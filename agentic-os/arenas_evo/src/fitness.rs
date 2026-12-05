//! Fonction de fitness Pareto — le score du Juge.
//!
//! Pour éviter qu'une topologie ne triche en spammant le LLM pour réussir
//! par force brute, l'Axiome calcule un score composite basé sur la
//! **Frontière de Pareto** (optimisation multi-objectifs) :
//!
//! ```text
//! Fitness = (S × W_qualité) / (ln(1 + T_tokens) × √L_latence) − P_crash
//! ```
//!
//! - `S` (Succès Déterministe) : 0 ou 1, validé uniquement par les tests du
//!   Juge, jamais par l'auto-évaluation de l'agent. Si S = 0, le score est 0.
//! - `T_tokens` : nombre exact de tokens facturés via le Proxy FD.
//! - `L_latence` : temps d'exécution réel chronométré par l'Axiome.
//! - `P_crash` : pénalité lourde si timeout, quota RAM dépassé, ou action
//!   bloquée par Landlock.

/// Entrées de la fonction de fitness (mesurées par l'Axiome).
#[derive(Debug, Clone)]
pub struct FitnessInputs {
    /// Succès déterministe : 1 si les tests du Juge passent, 0 sinon.
    pub success: bool,
    /// Nombre exact de tokens facturés via le Proxy FD.
    pub tokens_used: u64,
    /// Temps d'exécution réel en millisecondes.
    pub latency_ms: u64,
    /// Pénalité de crash (timeout, quota dépassé, action bloquée).
    pub crash_penalty: f64,
    /// Pénalité de complexité (lignes de code / complexité cyclomatique).
    /// À score égal, la mutation qui supprime du code bat celle qui en ajoute.
    pub complexity_penalty: f64,
}

/// Calcule le score de fitness Pareto.
///
/// Retourne 0.0 si l'espèce a échoué (S = 0), sinon le score composite.
/// Un score plus élevé = une espèce plus efficace.
pub fn compute_fitness(inputs: &FitnessInputs) -> f64 {
    // Si l'espèce a échoué, le score est 0 (pas de récompense pour l'échec)
    if !inputs.success {
        return 0.0;
    }

    let s = 1.0_f64; // Succès déterministe
    // W_qualité : constante de normalisation. Doit être assez grande pour
    // que le score de base domine les pénalités (sinon une espèce échouée
    // avec score 0 passerait au-dessus d'une espèce réussie à score négatif).
    // Calibration : W ≈ 100 000 → scores typiques entre 50 et 400.
    let w_quality = 100_000.0_f64;

    // ln(1 + T) : coût logarithmique des tokens (rendements décroissants)
    let token_cost = (1.0 + inputs.tokens_used as f64).ln();
    // √L : coût racine de la latence
    let latency_cost = (inputs.latency_ms as f64).sqrt().max(1.0);

    let base = (s * w_quality) / (token_cost * latency_cost);

    // Pénalités additives (crash + complexité)
    base - inputs.crash_penalty - inputs.complexity_penalty
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_species_scores_zero() {
        let inputs = FitnessInputs {
            success: false,
            tokens_used: 100,
            latency_ms: 50,
            crash_penalty: 0.0,
            complexity_penalty: 0.0,
        };
        assert_eq!(compute_fitness(&inputs), 0.0);
    }

    #[test]
    fn efficient_species_scores_higher() {
        // Espèce efficace : peu de tokens, rapide
        let efficient = FitnessInputs {
            success: true,
            tokens_used: 500,
            latency_ms: 100,
            crash_penalty: 0.0,
            complexity_penalty: 0.0,
        };
        // Espèce gourmande : beaucoup de tokens, lente
        let greedy = FitnessInputs {
            success: true,
            tokens_used: 50000,
            latency_ms: 5000,
            crash_penalty: 0.0,
            complexity_penalty: 0.0,
        };
        assert!(compute_fitness(&efficient) > compute_fitness(&greedy));
    }

    #[test]
    fn crash_penalty_reduces_score() {
        let clean = FitnessInputs {
            success: true,
            tokens_used: 1000,
            latency_ms: 200,
            crash_penalty: 0.0,
            complexity_penalty: 0.0,
        };
        let crashed = FitnessInputs {
            success: true,
            tokens_used: 1000,
            latency_ms: 200,
            crash_penalty: 50.0,
            complexity_penalty: 0.0,
        };
        assert!(compute_fitness(&clean) > compute_fitness(&crashed));
    }

    #[test]
    fn complexity_penalty_prevents_bloat() {
        // À performance égale, le code plus simple gagne (anti-dérive génétique)
        let simple = FitnessInputs {
            success: true,
            tokens_used: 1000,
            latency_ms: 200,
            crash_penalty: 0.0,
            complexity_penalty: 0.0,
        };
        let bloated = FitnessInputs {
            success: true,
            tokens_used: 1000,
            latency_ms: 200,
            crash_penalty: 0.0,
            complexity_penalty: 10.0, // 1000 lignes de plus
        };
        assert!(compute_fitness(&simple) > compute_fitness(&bloated));
    }

    #[test]
    fn successful_species_always_outrank_failed() {
        // Régression : une espèce échouée (score 0) ne doit JAMAIS classer
        // au-dessus d'une espèce réussie, quelle que soit son efficacité.
        let failed = FitnessInputs {
            success: false,
            tokens_used: 10,       // même très efficace…
            latency_ms: 1,         // …et très rapide…
            crash_penalty: 0.0,    // …et sans crash…
            complexity_penalty: 0.0,
        };
        let successful_but_slow = FitnessInputs {
            success: true,
            tokens_used: 100_000,  // gourmand
            latency_ms: 10_000,    // lent
            crash_penalty: 50.0,   // a même crashé
            complexity_penalty: 10.0,
        };
        assert!(
            compute_fitness(&successful_but_slow) > compute_fitness(&failed),
            "Une espèce réussie doit toujours battre une espèce échouée"
        );
    }
}

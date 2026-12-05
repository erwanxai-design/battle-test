//! Démo du Tournoi (Jalon 3) — Sélection évolutionniste de topologies.
//!
//! 4 espèces d'architectures différentes s'affrontent sur le même flux
//! de tâches. Le Juge (Axiome) mesure qualité/coût via la fitness Pareto.
//! L'espèce gagnante est promue, les autres sont archivées.
//!
//! Usage : cargo run --bin tournament_demo

use arenas_evo::fitness::FitnessInputs;
use arenas_evo::species::{SpeciesCandidate, TopologyKind};
use arenas_evo::tournament::{cross_pollinate, evaluate_epoch};

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  DÉMO TOURNOI — Jalon 3 (Niveau 2A)                      ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();

    // ── Les 4 espèces candidates ─────────────────────────────────────────
    println!("── Les espèces candidates ──");
    let cohort = vec![
        SpeciesCandidate::new("react_py_v1".into(), TopologyKind::ReactPy),
        SpeciesCandidate::new("swarm_ts_v1".into(), TopologyKind::SwarmTs),
        SpeciesCandidate::new("actor_elixir_v1".into(), TopologyKind::ActorElixir),
        SpeciesCandidate::new("graph_ts_v1".into(), TopologyKind::GraphTs),
    ];
    for sp in &cohort {
        println!(
            "  • {:<18} [{}] {} — {}",
            sp.id,
            sp.topology.language(),
            sp.topology.name(),
            sp.topology.philosophy()
        );
    }
    println!();

    // ── Époque 1 : flux de 100 tâches de développement ───────────────────
    println!("── Époque 1 : 100 tâches de développement ──");
    // Mesures simulées de l'Axiome (succès, tokens, latence, crash)
    let epoch1_results = vec![
        // ReAct Python : réussit mais gourmand en tokens (contexte large)
        ("react_py_v1".to_string(), FitnessInputs { success: true, tokens_used: 48000, latency_ms: 4200, crash_penalty: 0.0, complexity_penalty: 2.0 }),
        // Swarm TS : efficace, parallélisme des micro-agents
        ("swarm_ts_v1".to_string(), FitnessInputs { success: true, tokens_used: 12000, latency_ms: 1800, crash_penalty: 0.0, complexity_penalty: 5.0 }),
        // Acteurs Elixir : rapide mais 1 crash (timeout) → pénalité lourde
        ("actor_elixir_v1".to_string(), FitnessInputs { success: true, tokens_used: 8000, latency_ms: 900, crash_penalty: 150.0, complexity_penalty: 3.0 }),
        // Graphe TS : échoue (topologie pathologique, boucle) → score 0
        ("graph_ts_v1".to_string(), FitnessInputs { success: false, tokens_used: 25000, latency_ms: 6000, crash_penalty: 300.0, complexity_penalty: 8.0 }),
    ];

    let result1 = evaluate_epoch(cohort.clone(), &epoch1_results);

    println!("  Classement (fitness Pareto) :");
    for (i, sp) in result1.ranking.iter().enumerate() {
        println!(
            "    {}. {:<18} score={:>8.3} | tokens={:>6} | succès={}/{}",
            i + 1,
            sp.id,
            sp.total_score,
            sp.total_tokens,
            sp.tasks_succeeded,
            sp.tasks_attempted
        );
    }
    println!("  🏆 Championne : {}", result1.champion_id);
    println!(
        "  Survivantes (élite) : {}",
        result1
            .survivors
            .iter()
            .map(|s| s.id.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!(
        "  Prochaine génération : {} espèces ({} survivantes + {} clones mutés)",
        result1.next_generation.len(),
        result1.survivors.len(),
        result1.next_generation.len() - result1.survivors.len()
    );
    println!();

    // ── Cross-Pollination : greffe des skills ────────────────────────────
    println!("── Cross-Pollination ──");
    let champion = result1
        .survivors
        .iter()
        .find(|s| s.id == result1.champion_id)
        .unwrap();
    let mut runner_up = result1
        .survivors
        .iter()
        .find(|s| s.id != result1.champion_id)
        .unwrap()
        .clone();

    // Le champion (Swarm TS) greffe son skill "parallel_test_runner"
    // dans le dauphin (Acteurs Elixir)
    let grafted = cross_pollinate(
        champion,
        &mut runner_up,
        &["parallel_test_runner".to_string(), "smart_cache".to_string()],
    );
    println!(
        "  → {} greffé(s) de '{}' vers '{}' : {:?}",
        grafted.len(),
        champion.id,
        runner_up.id,
        grafted
    );
    println!();

    // ── Époque 2 : les clones mutés repartent ────────────────────────────
    println!("── Époque 2 : génération suivante ──");
    let gen2 = result1.next_generation.clone();
    println!("  Espèces en arène :");
    for sp in &gen2 {
        println!(
            "    • {:<28} (gén {}) — branche {}",
            sp.id, sp.generation, sp.git_branch
        );
    }
    println!();

    // Les clones mutés ont appris des skills greffés → meilleurs scores
    let epoch2_results: Vec<(String, FitnessInputs)> = gen2
        .iter()
        .map(|sp| {
            // Les clones du champion héritent de sa performance
            let is_champion_lineage = sp.id.contains(&result1.champion_id)
                || sp.git_branch.contains("swarm_ts");
            let inputs = if is_champion_lineage {
                FitnessInputs { success: true, tokens_used: 9000, latency_ms: 1200, crash_penalty: 0.0, complexity_penalty: 4.0 }
            } else {
                FitnessInputs { success: true, tokens_used: 15000, latency_ms: 2000, crash_penalty: 40.0, complexity_penalty: 3.0 }
            };
            (sp.id.clone(), inputs)
        })
        .collect();

    let result2 = evaluate_epoch(gen2, &epoch2_results);
    println!("  🏆 Nouvelle championne : {}", result2.champion_id);
    println!(
        "  Score : {:.3}",
        result2
            .ranking
            .first()
            .map(|s| s.total_score)
            .unwrap_or(0.0)
    );
    println!();

    println!("✅ Démo terminée : le Tournoi sélectionne et fait évoluer les topologies.");
    println!("   La fitness Pareto récompense l'efficacité, pas la force brute.");
}

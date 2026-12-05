//! Démo de Spéciation (Jalon 4) — Évolution guidée du cerveau actif.
//!
//! Charge `genome/topologies/active_brain.json`, teste plusieurs hypothèses
//! de mutation en isolement reproductif, applique les 3 règles
//! (PROMOTE / NICHE / EXTINCT) et met à jour le cerveau actif si besoin.
//!
//! Usage : cargo run --bin speciation_demo

use arenas_evo::{genome::CognitiveGraph, hypothesis::Hypothesis, speciation::{SpeciationDecision, SpeciationEngine}};

/// Fitness simulée du parent (cerveau actif) sur l'époque.
const PARENT_FITNESS: f64 = 200.0;

/// Charge le cerveau actif depuis le fichier réel du projet.
fn load_active_brain() -> CognitiveGraph {
    let path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../genome/topologies/active_brain.json"
    );
    let json = std::fs::read_to_string(path)
        .expect("Impossible de lire genome/topologies/active_brain.json");
    CognitiveGraph::from_json(&json).expect("JSON invalide")
}

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  DÉMO SPÉCIATION — Jalon 4 (Niveau 2B)                   ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();

    let mut active = load_active_brain();
    let engine = SpeciationEngine::default();

    println!("── Cerveau actif chargé ──");
    println!(
        "  '{}', v{} — {} nœuds, {} arêtes, complexité {}, budget total {}",
        active.name,
        active.version,
        active.nodes.len(),
        active.edges.len(),
        active.complexity(),
        active.total_budget()
    );
    println!("  Nœuds :");
    for n in &active.nodes {
        println!(
            "    • {:<18} [{:?}] budget={} tok",
            n.id, n.node_type, n.budget_tokens
        );
    }
    println!();

    // ── Les hypothèses testées cette époque ──────────────────────────────
    println!("── Époque de spéciation : 4 hypothèses en isolement reproductif ──");
    println!();

    let hypotheses = vec![
        // 1. PROMOTE : le cache devrait réduire les tokens de 15 %
        (
            Hypothesis::AddCache {
                before: "code_worker".into(),
            },
            245.0, // fitness du mutant (globalement meilleur)
            0.0,   // pas de mesure de niche
            0.0,
        ),
        // 2. NICHE : diviser le worker de recherche en deux spécialistes
        //    (moins bon globalement mais excellent sur une niche)
        (
            Hypothesis::SplitWorker {
                node: "research_worker".into(),
                left: "web_searcher".into(),
                right: "doc_summarizer".into(),
            },
            180.0, // moins bon que le parent (200)
            96.0,  // mais excellent sur la niche "recherche documentaire"
            100.0,
        ),
        // 3. EXTINCT : augmenter le budget du juge sans gain mesurable
        (
            Hypothesis::IncreaseBudget {
                node: "llm_judge".into(),
                delta: 800,
            },
            205.0, // à peine meilleur, pas au-dessus du seuil +10 %
            0.0,
            0.0,
        ),
        // 4. EXTINCT : ajouter de la mémoire (coûteux, pas de gain net)
        (
            Hypothesis::AddMemory,
            190.0, // moins bon (pénalité de complexité en plus)
            0.0,
            0.0,
        ),
    ];

    let mut generation: u32 = 1;
    let mut promoted_count = 0;
    let mut niche_count = 0;
    let mut extinct_count = 0;

    for (hypothesis, mutant_fitness, niche_fit, niche_target) in hypotheses {
        // Clonage du cerveau actif = création de la branche isolée
        let mut mutant = active.clone();

        // Application de la mutation dans l'isolement reproductif
        if let Err(e) = hypothesis.apply(&mut mutant) {
            println!(
                "  ✗ [{}] {} → MUTATION INVALIDE : {}",
                hypothesis.slug(),
                hypothesis.describe(),
                e
            );
            println!();
            continue;
        }

        // Vérification de sécurité : le mutant doit rester un DAG
        if mutant.has_cycle() {
            println!(
                "  ✗ [{}] → REJETÉ : le mutant introduit un cycle",
                hypothesis.slug()
            );
            println!();
            continue;
        }

        // Évaluation par le moteur de spéciation
        let outcome = engine.evaluate(
            generation,
            &hypothesis,
            &active,
            &mutant,
            PARENT_FITNESS,
            mutant_fitness,
            niche_fit,
            niche_target,
        );

        // Affichage du résultat
        let icon = match outcome.decision {
            SpeciationDecision::Promote => "🚀",
            SpeciationDecision::Niche => "🔬",
            SpeciationDecision::Extinct => "💀",
        };
        let label = match outcome.decision {
            SpeciationDecision::Promote => "PROMOTE",
            SpeciationDecision::Niche => "NICHE",
            SpeciationDecision::Extinct => "EXTINCT",
        };

        println!(
            "  {} [{}] {}",
            icon,
            outcome.git_branch,
            hypothesis.describe()
        );
        println!(
            "     → {} : fitness parent={:.1}, mutant={:.1} (pénalité complexité={:.1}), niche={:.3}",
            label,
            outcome.parent_fitness,
            outcome.mutant_fitness,
            outcome.complexity_penalty,
            outcome.niche_score
        );
        println!("     Raison : {}", outcome.reason);

        // Application de la décision
        if engine.apply_decision(&outcome, &mut active, &mutant) {
            promoted_count += 1;
            active.version += 1;
            println!(
                "     ✅ Cerveau actif mis à jour → v{} ({} nœuds)",
                active.version,
                active.nodes.len()
            );
        } else if outcome.decision == SpeciationDecision::Niche {
            niche_count += 1;
            println!("     🔬 Branche conservée en réserve (spécialiste)");
        } else {
            extinct_count += 1;
            println!("     💀 Branche archivée");
        }
        println!();
        generation += 1;
    }

    // ── Bilan ────────────────────────────────────────────────────────────
    println!("── Bilan de l'époque ──");
    println!("  🚀 Promotions : {}", promoted_count);
    println!("  🔬 Niches conservées : {}", niche_count);
    println!("  💀 Extinctions : {}", extinct_count);
    println!();
    println!("── Cerveau actif final ──");
    println!(
        "  '{}', v{} — {} nœuds, complexité {}",
        active.name,
        active.version,
        active.nodes.len(),
        active.complexity()
    );
    for n in &active.nodes {
        println!(
            "    • {:<18} [{:?}] budget={} tok",
            n.id, n.node_type, n.budget_tokens
        );
    }
    println!();

    // Persistance du cerveau mis à jour
    let out_path = concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../genome/topologies/active_brain.json"
    );
    std::fs::write(out_path, active.to_json()).expect("Écriture impossible");
    println!("💾 Cerveau actif sauvegardé dans genome/topologies/active_brain.json");
    println!();
    println!("✅ Démo terminée : la Spéciation fait évoluer le Harness cognitif.");
}

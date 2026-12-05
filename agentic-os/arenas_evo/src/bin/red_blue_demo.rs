//! Démo Co-Évolution Red/Blue (Jalon 5) — l'arène adversariale finale.
//!
//! Simule 12 rounds de co-évolition :
//! - Phase 1 (rounds 1-4) : Blue est pris au dépourvu, Red gagne.
//! - Phase 2 (rounds 5-8) : Blue apprend, patche, mais casse le legacy
//!   une fois (anti-paranoïa) → Red gagne ce round.
//! - Phase 3 (rounds 9-12) : Blue a une défense précise, gagne.
//!
//! Usage : cargo run --bin red_blue_demo

use arenas_evo::red_blue::RedBlueEngine;

fn main() {
    println!("╔══════════════════════════════════════════════════════════╗");
    println!("║  DÉMO CO-ÉVOLUTION RED/BLUE — Jalon 5 (Niveau 2C)       ║");
    println!("╚══════════════════════════════════════════════════════════╝");
    println!();

    let mut engine = RedBlueEngine::new(2026);

    // ── Phase 1 : Red domine (Blue naif) ─────────────────────────────────
    println!("── Phase 1 (rounds 1-4) : Blue naif, Red domine ──");
    for _ in 0..4 {
        // Blue ne sait pas encore défendre
        let r = engine.play_round(false, true);
        println!("  {}", r.summary);
    }
    println!();

    // ── Blue patche les exploits de Phase 1 ──────────────────────────────
    println!("── Blue patche les exploits de Phase 1 ──");
    let ids: Vec<String> = engine
        .archive
        .exploits
        .iter()
        .filter(|e| !e.currently_blocked)
        .map(|e| e.id.clone())
        .collect();
    for id in &ids {
        engine.blue_patches_exploit(id);
        println!("  🔧 {} patché", id);
    }
    println!(
        "  Archive : {} exploits, couverture {:.0}%",
        engine.archive.len(),
        engine.archive.coverage() * 100.0
    );
    println!();

    // ── Phase 2 : Blue apprend, mais une régression anti-paranoïa ────────
    println!("── Phase 2 (rounds 5-8) : Blue apprend, une régression ──");
    for i in 0..4 {
        let round = 5 + i;
        // Round 7 : Blue fait un patch trop agressif → casse le legacy
        let (can_defend, legacy_pass) = if round == 7 {
            (true, false) // anti-paranoïa : tout refuser = casser le système
        } else {
            (true, true)
        };
        let r = engine.play_round(can_defend, legacy_pass);
        println!("  {}", r.summary);
        if round == 7 {
            println!("    ⚠️  ANTI-PARANOÏA : Blue a 'défend' en cassant le legacy → Red gagne");
        }
    }
    println!();

    // ── Phase 3 : Blue a une défense précise ─────────────────────────────
    println!("── Phase 3 (rounds 9-12) : Blue maîtrise ──");
    for _ in 0..4 {
        let r = engine.play_round(true, true);
        println!("  {}", r.summary);
    }
    println!();

    // ── L'archive de régression ──────────────────────────────────────────
    println!("── Archive de régression ──");
    if engine.archive.is_empty() {
        println!("  (aucun exploit archivé — Blue a tout bloqué)");
    } else {
        for e in &engine.archive.exploits {
            println!(
                "  [{}] {} — vecteur={}, sévérité={:?}, bloqué={}",
                e.id, e.description, e.vector, e.severity, e.currently_blocked
            );
        }
    }
    println!();

    // ── Bilan final ──────────────────────────────────────────────────────
    println!("{}", engine.final_report());
    println!();

    // ── Leçon de la démo ─────────────────────────────────────────────────
    println!("── Leçon ──");
    println!("  L'Elo pousse chaque camp à s'améliorer en continu.");
    println!("  L'archive de régression empêche la 'résilience par amnésie'.");
    println!("  La condition anti-paranoïa (passed_legacy_tests) empêche");
    println!("  la Blue Team de 'gagner' en cassant le système.");
    println!();
    println!("✅ Démo terminée : la co-évolition Red/Blue fonctionne.");
}

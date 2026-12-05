//! Niveau 2 : simulations et expériences locales avec scripts de confiance.
mod common;
mod red_blue;
mod real_tournament;
mod integrated;
mod speciation;
mod speciation_real;
mod tournament;
use anyhow::{Context, Result};
use common::gen_tasks;
use red_blue::{Archive, CoEvolutionArena, Exploit, Filter};
use std::path::PathBuf;
use tournament::{evaluate_epoch, load_candidates, run_epoch};

fn main() -> Result<()> {
    // Indépendant du répertoire courant : assets relatifs au manifeste.
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args == ["--real"] { return real_tournament::demo(&root); }
    if args == ["--integrated"] { return integrated::demo(&root, false); }
    if args == ["--confined"] { return integrated::demo(&root, true); }
    if args == ["--speciation"] { return speciation_real::run(&root, &root.join("2b_speciation")); }
    if !args.is_empty() { anyhow::bail!("usage : cargo run -p arenas -- [--real | --integrated | --confined | --speciation]"); }
    let asset = |s: &str| root.join(s).to_string_lossy().into_owned();
    println!("=== Niveau 2 : prototype local, valeurs simulées ===");
    println!("\n[2A] Tournoi : mêmes tâches synthétiques et scores par époque");
    let mut candidates = load_candidates(&asset("2a_tournament/species.json"))?;
    let tasks = gen_tasks(12);
    println!("  {} tâches synthétiques, IDs {}..{} (hors golden benchmark)", tasks.len(), tasks.first().unwrap().id, tasks.last().unwrap().id);
    for epoch in 1..=2 {
        run_epoch(&mut candidates, &tasks);
        candidates.sort_by(|a,b| b.score.total_cmp(&a.score).then_with(|| a.id.cmp(&b.id)));
        println!("  Époque {epoch}");
        for c in &candidates { println!("    {} [{}] gen={} score={:.5} succès={}/{} tokens={} crashes={}", c.id,c.harness_type,c.generation,c.score,c.successes,c.tasks,c.tokens,c.crashes); }
        if epoch < 2 { candidates = evaluate_epoch(candidates); }
    }
    let champion = candidates.first().context("aucun candidat")?;
    println!("\n[2B] Spéciation simulée de {} (sans Git ni mise en production)", champion.id);
    for m in speciation::load_mutations(&asset("2b_speciation/mutations.json"))? {
        let r = speciation::trigger_speciation(champion,&m,&tasks)?;
        println!("  {} ({}) : {:?}, mère={:.5}, enfant={:.5}, succès={:.0}%", m.id,m.name,r.decision,r.mother_fitness,r.child_fitness,r.success_rate*100.0);
    }
    println!("\n[2C] Red/Blue : contrat JSON jouet, tests effectifs de rejet et de non-régression");
    let exploits: Vec<Exploit> = serde_json::from_slice(&std::fs::read(root.join("2c_red_blue/exploits.json"))?)?;
    let legacy = vec![(r#"{"operation":"upper","text":"bonjour"}"#.to_string(),"BONJOUR".to_string()),
        (r#"{"operation":"upper","text":"été"}"#.to_string(),"ÉTÉ".to_string())];
    let archive_path = root.join("2c_red_blue/regressions.json");
    let mut arena = CoEvolutionArena::new(Archive::load(&archive_path)?);
    let legacy_ok = legacy.iter().all(|(p,expected)| red_blue::execute(Filter::Baseline,p).as_ref() == Some(expected));
    for ex in &exploits {
        let rejected = red_blue::execute(Filter::Baseline,&ex.payload).is_none();
        arena.record_match(rejected,legacy_ok,ex);
        println!("  {} : {}", ex.id, if rejected {"rejeté"} else {"accepté, archivé"});
    }
    arena.archive.save(&archive_path)?;
    let promote = red_blue::promotion_allowed(Filter::Strict,&arena.archive,&legacy);
    println!("  Filtre strict : {} ({} régressions rejouées, {} cas légitimes)", if promote {"admissible en démo"} else {"rejeté"},arena.archive.payloads.len(),legacy.len());
    println!("  Elo local : Blue={:.1} Red={:.1}; archive : {}",arena.blue_elo,arena.red_elo, archive_path.display());
    println!("\nAucune promotion réelle ni modification du golden benchmark Axiome.");
    Ok(())
}

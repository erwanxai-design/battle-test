//! `meta-api` — démarre la dorsale HTTP de l'Agentic OS.
//!
//! ```text
//! meta-api [--addr 127.0.0.1:7700] [--journal <chemin>] [--token <secret>] [--seed]
//! ```
//!
//! - `--addr` : adresse d'écoute. **Défaut `127.0.0.1:7700`** — l'API est
//!   privée (`hmi_private` du corpus) ; `0.0.0.0` est accepté mais affiché
//!   comme un risque.
//! - `--journal` : journal JSONL à lire (tolérant aux lignes corrompues).
//! - `--token` : exige `X-Meta-Token` (défaut : API ouverte en local).
//! - `--seed` : injecte une trace de démonstration (usine mintée, tickets radar,
//!   budget) pour que `/v1/status` et `/v1/doctor` aient quelque chose à dire.
//!
//! Sans `--seed` ni `--journal`, l'API démarre sur un état vide : c'est un mode
//! valide (on peut la sonder), et `doctor` le dit explicitement.

use std::process::ExitCode;

use api::routes::AppState;
use api::server::Server;

fn main() -> ExitCode {
    let mut addr = "127.0.0.1:7700".to_string();
    let mut journal: Option<String> = None;
    let mut token: Option<String> = None;
    let mut seed = false;

    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--addr" => match args.next() {
                Some(v) => addr = v,
                None => return usage("--addr attend une valeur"),
            },
            "--journal" => match args.next() {
                Some(v) => journal = Some(v),
                None => return usage("--journal attend un chemin"),
            },
            "--token" => match args.next() {
                Some(v) => token = Some(v),
                None => return usage("--token attend une valeur"),
            },
            "--seed" => seed = true,
            "--help" | "-h" => {
                println!("{}", USAGE);
                return ExitCode::SUCCESS;
            }
            other => return usage(&format!("argument inconnu : {other}")),
        }
    }

    if addr.starts_with("0.0.0.0") {
        eprintln!(
            "⚠  {} : l'API est exposée hors loopback. Le corpus impose hmi_private \
             (127.0.0.1) ; en production, placer un proxy authentifié devant.",
            addr
        );
    }

    // État : journal, puis seed éventuel.
    let mut state = match &journal {
        Some(path) => match AppState::from_journal(path) {
            Ok(s) => {
                println!("journal lu : {} ({} événements)", path, s.entries.len());
                if s.load_issues > 0 {
                    eprintln!("⚠  {} ligne(s) illisible(s) ignorée(s) — GET /v1/doctor", s.load_issues);
                }
                s
            }
            Err(e) => {
                eprintln!("impossible de lire le journal {path} : {e}");
                return ExitCode::from(2);
            }
        },
        None => AppState::default(),
    };
    if seed {
        seed_demo(&mut state);
        println!("trace de démonstration injectée ({} événements)", state.entries.len());
    }
    state.token = token.clone();

    let server = match Server::bind(&addr, state) {
        Ok(s) => s,
        Err(e) => {
            eprintln!("impossible d'écouter sur {addr} : {e}");
            return ExitCode::from(3);
        }
    };

    println!("meta-api {} — écoute sur http://{}", api::API_VERSION, server.addr);
    println!("  GET  /v1/doctor       santé      GET  /v1/status     vue agrégée");
    println!("  GET  /v1/openapi.json contrat     POST /v1/jury/run   délibération");
    if token.is_some() {
        println!("  auth : X-Meta-Token requis");
    } else {
        println!("  auth : aucune (local) — passer --token en environnement partagé");
    }
    println!("  Ctrl-C pour arrêter.");

    match server.run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("serveur arrêté : {e}");
            ExitCode::FAILURE
        }
    }
}

/// Injecte une trace de démonstration cohérente (chaîne de hashes intacte).
///
/// On passe par `trace::EventEnvelope` (et non par des JSON écrits à la main) :
/// les `prev_hash` sont donc corrects, et les vues (`/v1/status`, jury) sont
/// réellement calculées au lieu d'être recopiées.
fn seed_demo(state: &mut AppState) {
    use serde_json::json;
    use trace::envelope::{Actor, BudgetSnapshot};

    let actor = Actor { session: "demo".into(), role: "worker".into(), level: "A2".into() };
    let budget = BudgetSnapshot { task_spent_usd: 0.42, remaining_pct: 71 };
    // Événements de démonstration (l'ordre importe : usine avant ticket).
    let seed_events: Vec<(&str, serde_json::Value)> = vec![
        ("sys.boot", json!({"machine": "demo"})),
        ("factory.minted", json!({"factory": "tsf-1"})),
        ("factory.configured", json!({"factory": "tsf-1", "owner_agent": "agent-a"})),
        ("factory.started", json!({"factory": "tsf-1"})),
        ("budget.line", json!({"account": "task", "cost_usd": 0.42, "session": "demo"})),
        ("level.change", json!({"session": "demo", "level": "A2", "reason": "boot"})),
        ("radar.swept", json!({"sweep": 1})),
        ("ticket.filed", json!({"ticket_id": "T-1", "kind": "bug", "sources": ["inbox"]})),
        ("ticket.filed", json!({"ticket_id": "T-2", "kind": "feature", "sources": ["github-search"]})),
        ("task.done", json!({"task": "T-1"})),
        ("receipt.written", json!({"task": "T-1", "verdict": "green"})),
        ("lesson.written", json!({"lesson": "un rejeu n'émet pas de ticket"})),
    ];

    // Tampon pour le chaînage : on remplit le journal via `TraceJournal` en
    // mémoire (fichier temporaire) pour bénéficier du calcul de `prev_hash`.
    let dir = std::env::temp_dir();
    let path = dir.join(format!("meta-api-seed-{}.jsonl", std::process::id()));
    let _ = std::fs::remove_file(&path);
    if let Ok(mut journal) = trace::TraceJournal::open(&path) {
        for (i, (event, payload)) in seed_events.iter().enumerate() {
            let _ = journal.record("demo", &actor, event, payload.clone(), &format!("seed-{i}"), budget.clone());
        }
        let load = trace::load_tolerant(&path, true);
        if let Ok(load) = load {
            state.entries = load.entries;
        }
    }
    let _ = std::fs::remove_file(&path);

    // Registres d'instance pour que les routes 4/9 aient une réponse.
    state.ports.insert("tsf-1".into(), vec![7710, 7711]);
    state.receipts.insert(
        "tsf-1-boot".into(),
        json!({"grade": "Good", "score": 0.82, "task": "T-1"}),
    );
    state.prompts_phase.insert(
        "plan".into(),
        "Décompose la tâche en sous-tâches testables ; une sous-tâche = un critère d'acceptation.".into(),
    );
    state.prompts_phase.insert(
        "implement".into(),
        "Écris le code minimal qui satisfait les critères ; pas de dépendance nouvelle sans justification.".into(),
    );
    state.prompts_phase.insert(
        "test".into(),
        "Chaque critère d'acceptation doit être couvert par un test déterministe.".into(),
    );
    state.prompts_phase.insert(
        "evaluate".into(),
        "Évalue la trace (jury) : chaîne intacte, succès mesurables, coût maîtrisé.".into(),
    );
    state.prompts_phase.insert(
        "release".into(),
        "Ne relâche que sous CI verte et preuve signée dans le journal.".into(),
    );
    state.prompts_role.insert(
        "lead".into(),
        "Tu es le lead : tu arbitres, tu ne codes pas. Toute décision non réversible → Ask.".into(),
    );
    state.prompts_role.insert(
        "worker".into(),
        "Tu es le worker : tu exécutes la sous-tâche, tu écris un receipt, tu ne changes pas le périmètre.".into(),
    );
    state.journal_path = Some("<seed en mémoire>".into());
}

const USAGE: &str = "\
meta-api — dorsale HTTP de l'Agentic OS (Phase 4)

USAGE:
    meta-api [--addr 127.0.0.1:7700] [--journal <chemin.jsonl>] [--token <secret>] [--seed]

OPTIONS:
    --addr <ip:port>    adresse d'écoute (défaut 127.0.0.1:7700)
    --journal <chemin>  journal JSONL à lire (lecture tolérante)
    --token <secret>    exige l'en-tête X-Meta-Token
    --seed              injecte une trace de démonstration
    -h, --help          cette aide

ROUTES (spec_api_systeme.md §3) :
    GET  /v1/doctor                      santé système
    GET  /v1/factories                   liste des usines
    POST /v1/factories                   mint {id, template, owner}
    GET  /v1/factories/{id}/ports        ports
    POST /v1/factories/{id}/ports/release
    GET  /v1/prompts/{phase}             prompt ADW
    GET  /v1/prompts/roles/{role}        prompt de rôle
    POST /v1/jury/run                    verdict + receipt
    GET  /v1/receipts/{name}             receipt
    POST /v1/verify                      vérification de preuve
    POST /v1/mailbox/send                envoi (idempotencyKey requis)
    GET  /v1/mailbox/{name}/inbox        réception
    GET  /v1/status                      vue agrégée
    GET  /v1/openapi.json                le contrat
    (WS /ws — hors périmètre v1)
";

fn usage(message: &str) -> ExitCode {
    eprintln!("{message}\n");
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

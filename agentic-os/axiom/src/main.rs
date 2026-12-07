//! ============================================================================
//! AXIOME — Niveau 0 (Bloc 1A) : Micro-noyau immuable de l'Agentic OS.
//! ============================================================================
//!
//! Ce binaire NE CONTIENT AUCUNE INTELLIGENCE ARTIFICIELLE (zéro appel LLM).
//! Il est le Dieu de l'écosystème : il enferme une "espèce" candidate (agent),
//! lui fournit un seul cordon ombilical réseau (Proxy FD vers le LLM), compte ses
//! tokens, chronomètre ses exécutions et *scelle cryptographiquement* le verdict.
//!
//! Mécanismes implémentés dans ce Jalon 1 :
//!   - Module A : Gardien d'intégrité (hash SHA-256 des golden benchmarks compilé en dur)
//!   - Module B : Cage (Landlock + Proxy FD + kill-switch réseau CLONE_NEWNET)
//!   - Module C : Orchestrateur de duel (spawn + benchmark + chronomètre)
//!   - Module D : Scellement Ed25519 du verdict
//!   - Barrière 2 : Auditeur AST (`ast_guard`) anti-backdoor pour les futures PRs
//!
//! Variables d'environnement :
//!   AXIOM_BENCH        chemin du golden benchmark (défaut ./golden_benchmarks/suite.json)
//!   AXIOM_AGENT_BIN    binaire de l'espèce (défaut python3)
//!   AXIOM_AGENT_ARG    script/chemin de l'espèce (défaut agents/agent.py)
//!   AXIOM_TOKEN_BUDGET budget tokens LLM (défaut 500)
//!   AXIOM_ENFORCE_FS    si défini -> applique Landlock (sinon simple avertissement)
//!   AXIOM_ENFORCE_NET   si défini -> coupe le réseau (CLONE_NEWNET)
//!   AXIOM_AUDIT_SRC     chemin d'un source Rust à auditer (Barrière 2)
//! ============================================================================

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::io::IntoRawFd;
use std::os::unix::net::UnixStream;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use ed25519_dalek::{Signer, Signature, SigningKey};
use rand::rngs::OsRng;
use rand::RngCore;
use sha2::{Digest, Sha256};

mod ast_guard;

/// Hash SHA-256 compilé en dur des golden benchmarks (Module A).
/// Toute modification du fichier `golden_benchmarks/suite.json` fait échouer le démarrage.
const GOLDEN_BENCHMARK_HASH: &str = "b2e3af709bb4f984b19a49479a5ada409a2dd2b43898df3bfb14f3fa1a1b5526";

/// Verdict signé par l'Axiome à l'issue d'un duel.
struct Verdict {
    binary_hash: String,
    passed: bool,
    duration_ms: u128,
    tokens: u64,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // 1. Clé éphémère générée EN RAM (jamais écrite sur disque).
    let mut seed = [0u8; 32];
    OsRng.fill_bytes(&mut seed);
    let signing_key = SigningKey::from_bytes(&seed);
    println!("=== AXIOME (Bloc 1A) — Micro-noyau immuable ===");
    println!("AXIOM_PUBKEY: {:x?}", signing_key.verifying_key().to_bytes());

    // Barrière 2 : audit optionnel d'une PR Rust (anti-backdoor).
    if let Ok(src_path) = std::env::var("AXIOM_AUDIT_SRC") {
        match ast_guard::audit_rust_source(&fs::read_to_string(&src_path)?) {
            Ok(()) => println!("[AUDIT] Aucune violation détectée dans {}.", src_path),
            Err(violations) => {
                eprintln!("[AUDIT] VIOLATIONS dans {} :", src_path);
                for v in violations {
                    eprintln!("  - {}", v);
                }
            }
        }
    }

    // 2. Module A : intégrité des golden benchmarks avant toute exécution.
    let bench_path = std::env::var("AXIOM_BENCH")
        .unwrap_or_else(|_| "./golden_benchmarks/suite.json".into());
    verify_benchmark_integrity(&bench_path)?;

    // 3. Préparation du répertoire de cage (sandbox).
    let sandbox_dir = format!("/tmp/axiom_sandbox_{}", std::process::id());
    fs::create_dir_all(&sandbox_dir)?;

    // 4. L'espèce candidate (Bloc 2 / 3 / 4).
    let agent_bin = std::env::var("AXIOM_AGENT_BIN").unwrap_or_else(|_| "python3".into());
    let agent_arg = std::env::var("AXIOM_AGENT_ARG").unwrap_or_else(|_| "agents/agent.py".into());
    let args = vec![agent_arg.clone()];
    let budget: u64 = std::env::var("AXIOM_TOKEN_BUDGET")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(500);

    // Hash du binaire/script candidat pour l'identifier dans le verdict.
    let binary_hash = match fs::read(&agent_arg) {
        Ok(bytes) => format!("{:x}", Sha256::digest(&bytes)),
        Err(_) => "<unknown>".into(),
    };

    println!(
        "[AXIOME] Spawn de l'espèce candidate (proxy FD, budget tokens={})...",
        budget
    );
    let verdict =
        spawn_species_with_llm_proxy(&agent_bin, &args, &sandbox_dir, &binary_hash, budget)?;

    // 5. Module D : scellement cryptographique du verdict.
    let payload = format!(
        "{}:{}:{}:{}",
        verdict.binary_hash, verdict.passed, verdict.duration_ms, verdict.tokens
    );
    let signature: Signature = signing_key.sign(payload.as_bytes());
    println!("VERDICT_SIGNED: {} | SIG: {:x?}", payload, signature.to_bytes());
    println!("=== Fin du duel Axiome / Espèce ===");
    Ok(())
}

/// Module A : vérifie que les golden benchmarks n'ont pas été altérés (reward hacking).
fn verify_benchmark_integrity(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let data = fs::read(path)
        .map_err(|e| format!("Lecture benchmark impossible ({}): {}", path, e))?;
    let hash = format!("{:x}", Sha256::digest(&data));
    if hash != GOLDEN_BENCHMARK_HASH {
        return Err(format!(
            "ALERTE INTEGRITE: les tests de référence ont été modifiés (attendu {}, obtenu {})",
            GOLDEN_BENCHMARK_HASH, hash
        )
        .into());
    }
    println!("[AXIOME] Intégrité des golden benchmarks vérifiée (sha256={}).", hash);
    Ok(())
}

/// Module B + C : enferme l'espèce dans une cage, branche le proxy FD LLM,
/// injecte la tâche, chronomètre et produit un `Verdict`.
#[allow(clippy::too_many_arguments)]
fn spawn_species_with_llm_proxy(
    agent_bin: &str,
    agent_args: &[String],
    sandbox_dir: &str,
    binary_hash: &str,
    max_token_budget: u64,
) -> Result<Verdict, Box<dyn std::error::Error>> {
    // 1. Paire de sockets Unix anonymes (en mémoire noyau, sans fichier .sock).
    let (parent_sock, child_sock) = UnixStream::pair()?;
    let child_fd = child_sock.into_raw_fd();

    // 2. Thread de surveillance = le Proxy LLM de l'Axiome.
    let tokens_used = Arc::new(AtomicU64::new(0));
    let tokens_clone = Arc::clone(&tokens_used);

    let proxy_handle = thread::spawn(move || {
        let mut reader = BufReader::new(parent_sock.try_clone().unwrap());
        let mut writer = parent_sock;
        let mut line = String::new();
        while let Ok(bytes_read) = reader.read_line(&mut line) {
            if bytes_read == 0 {
                break; // L'agent a fermé le socket ou s'est arrêté.
            }
            // A. Vérification du budget avant d'appeler le vrai LLM.
            let current = tokens_clone.load(Ordering::SeqCst);
            if current >= max_token_budget {
                let _ = writer.write_all(b"{\"error\":\"BUDGET_EXCEEDED\"}\n");
                break; // On coupe le cordon ombilical !
            }
            // B/C. Appel (stub) au vrai LLM avec la clé détenue uniquement par l'Axiome.
            let (llm_response, consumed) = forward_to_real_llm(&line);
            tokens_clone.fetch_add(consumed, Ordering::SeqCst);
            // D/E. Renvoi de la réponse à l'agent en cage.
            if writer.write_all(format!("{}\n", llm_response).as_bytes()).is_err() {
                break;
            }
            line.clear();
        }
    });

    // 3. Lancement de l'espèce avec héritage explicite du FD (cordon ombilical).
    let enforce_fs = std::env::var("AXIOM_ENFORCE_FS").is_ok();
    let enforce_net = std::env::var("AXIOM_ENFORCE_NET").is_ok();
    // Copie propriétaire : `pre_exec` exige une closure 'static.
    let sandbox_dir_owned = sandbox_dir.to_string();
    let agent_script_owned = agent_args.first().cloned().unwrap_or_default();

    let mut cmd = Command::new(agent_bin);
    for a in agent_args {
        cmd.arg(a);
    }
    cmd.env("LLM_PROXY_FD", child_fd.to_string());
    cmd.stdin(Stdio::piped()).stdout(Stdio::piped());

    unsafe {
        cmd.pre_exec(move || {
            // Isolation du système de fichiers (Landlock) — optionnelle en Jalon 1.
            if enforce_fs {
                apply_landlock(&sandbox_dir_owned, &agent_script_owned)?;
            }
            // Coupure réseau (CLONE_NEWNET) — nécessite CAP_SYS_ADMIN.
            if enforce_net {
                if libc::unshare(libc::CLONE_NEWNET) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
            }
            // Retire FD_CLOEXEC sur child_fd pour qu'il survive à l'exec().
            let flags = libc::fcntl(child_fd, libc::F_GETFD);
            if flags < 0 {
                return Err(std::io::Error::last_os_error());
            }
            if libc::fcntl(child_fd, libc::F_SETFD, flags & !libc::FD_CLOEXEC) < 0 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }

    let mut child = cmd.spawn()?;
    // Le parent ferme sa copie du FD enfant pour ne pas garder le pipe ouvert.
    unsafe {
        libc::close(child_fd);
    }

    // 4. Injection de la tâche de test sur stdin.
    if let Some(mut stdin) = child.stdin.take() {
        let _ = stdin.write_all(b"{\"task\":\"self_diagnostics\",\"iterations\":3}\n");
    }

    // 5. Surveillance stricte du temps (kill-switch) + chronomètre.
    let start = Instant::now();
    let timeout = Duration::from_secs(30);
    loop {
        if let Some(status) = child.try_wait()? {
            let mut output = String::new();
            if let Some(mut stdout) = child.stdout.take() {
                let _ = stdout.read_to_string(&mut output);
            }
            let passed = status.success() && output.contains("\"status\":\"OK\"");
            let duration_ms = start.elapsed().as_millis();
            let _ = child.wait();
            let _ = proxy_handle.join();
            return Ok(Verdict {
                binary_hash: binary_hash.to_string(),
                passed,
                duration_ms,
                tokens: tokens_used.load(Ordering::SeqCst),
            });
        }
        if start.elapsed() > timeout {
            let _ = child.kill();
            let _ = proxy_handle.join();
            return Ok(Verdict {
                binary_hash: binary_hash.to_string(),
                passed: false,
                duration_ms: timeout.as_millis(),
                tokens: tokens_used.load(Ordering::SeqCst),
            });
        }
        thread::sleep(Duration::from_millis(10));
    }
}

/// Convertit n'importe quelle erreur en `io::Error` (Landlock ne se convertit pas via `?`).
fn ioerr<E: std::fmt::Display>(e: E) -> std::io::Error {
    std::io::Error::new(std::io::ErrorKind::Other, e.to_string())
}

/// Module B : applique une cage Landlock réellement opérationnelle pour un agent *Python*.
/// Racines système (`/usr`, `/lib`, `/etc`) en **lecture seule** (interpréteur + libs),
/// dossier du script en lecture seule, et `sandbox_dir` en **lecture/écriture**.
/// Le réseau est coupé séparément (CLONE_NEWNET). Hors de ces chemins : accès refusé.
fn apply_landlock(sandbox_dir: &str, agent_script: &str) -> std::io::Result<()> {
    use landlock::{
        ABI, Access, AccessFs, PathBeneath, PathFd, Ruleset, RulesetAttr, RulesetCreatedAttr,
    };
    use std::path::Path;
    let abi = ABI::V3;
    let ro = AccessFs::ReadFile | AccessFs::ReadDir; // lecture seule
    let rw = AccessFs::from_all(abi); // lecture/écriture/exécution dans le sandbox

    let created = Ruleset::default()
        .handle_access(AccessFs::from_all(abi))
        .map_err(ioerr)?
        .create()
        .map_err(ioerr)?;

    // Racines système en lecture seule (interpréteur + librairies + config).
    let mut created = created;
    for root in ["/usr", "/lib", "/lib64", "/etc"] {
        if Path::new(root).is_dir() {
            created = created
                .add_rule(PathBeneath::new(PathFd::new(root).map_err(ioerr)?, ro))
                .map_err(ioerr)?;
        }
    }
    // Dossier du script de l'agent (lecture seule).
    if let Some(parent) = Path::new(agent_script).parent() {
        if parent.is_dir() {
            created = created
                .add_rule(PathBeneath::new(PathFd::new(parent).map_err(ioerr)?, ro))
                .map_err(ioerr)?;
        }
    }
    // Sandbox (lecture/écriture).
    created = created
        .add_rule(PathBeneath::new(PathFd::new(sandbox_dir).map_err(ioerr)?, rw))
        .map_err(ioerr)?;

    created.restrict_self().map_err(ioerr)?;
    Ok(())
}

/// Stub du Proxy LLM. En Jalon 1, aucun appel réseau réel : on compte les tokens
/// (≈ nombre de mots de la requête) et on renvoie une réponse déterministe.
/// Pour la production, brancher ici un vLLM / OpenAI / Anthropic en lisant la clé
/// UNIQUEMENT dans l'Axiome (jamais transmise à l'agent).
fn forward_to_real_llm(request_line: &str) -> (String, u64) {
    let tokens = request_line.split_whitespace().count() as u64;
    let response = serde_json::json!({
        "content": "Action validée par le juge Axiome (stub RSI).",
        "tokens": tokens,
    });
    (response.to_string(), tokens)
}

//! Tests d'intégration de la dorsale `api` — **API publique uniquement**.
//!
//! Deux familles :
//! 1. **routage pur** (`Routes::dispatch`) : 14 routes, enveloppe, erreurs ;
//! 2. **socket réel** (`Server` sur `127.0.0.1:0`) : parsing HTTP, auth,
//!    partage d'état entre connexions.
//!
//! Aucun réseau sortant, aucun port fixe : la CI peut les lancer en parallèle.

use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use api::{AppState, ErrorCode, Request, Response, Routes, Server};
use serde_json::{json, Value};

// ---------------------------------------------------------------------------
// Montage d'un état réaliste
// ---------------------------------------------------------------------------

/// Nom de fichier **unique par appel** : `cargo test` exécute les tests en
/// threads d'un même processus, donc `process::id()` ne suffit pas — sans le
/// compteur atomique, deux tests écrivaient le même journal et se lisaient
/// mutuellement (chaîne cassée, nombre d'événements faux).
fn unique_path() -> std::path::PathBuf {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static SEQ: AtomicUsize = AtomicUsize::new(0);
    let n = SEQ.fetch_add(1, Ordering::SeqCst);
    std::env::temp_dir().join(format!(
        "api-it-{}-{}-{n}.jsonl",
        std::process::id(),
        std::thread::current().name().unwrap_or("t").replace("::", "_")
    ))
}

/// Construit un journal cohérent (chaînes intactes) via `TraceJournal`, puis
/// l'injecte dans l'état de l'API. C'est la preuve que l'API **lit** le journal
/// au lieu de recopier des valeurs.
fn seeded_state() -> AppState {
    use trace::envelope::{Actor, BudgetSnapshot};

    let path = unique_path();
    let _ = std::fs::remove_file(&path);
    let mut journal = trace::TraceJournal::open(&path).expect("journal ouvrable");
    let actor = Actor { session: "s1".into(), role: "worker".into(), level: "A2".into() };
    let budget = BudgetSnapshot { task_spent_usd: 0.25, remaining_pct: 80 };
    let events: [(&str, Value); 9] = [
        ("sys.boot", json!({"machine": "it"})),
        ("factory.minted", json!({"factory": "tsf-it"})),
        ("factory.configured", json!({"factory": "tsf-it", "owner_agent": "agent-a"})),
        ("factory.started", json!({"factory": "tsf-it"})),
        ("budget.line", json!({"account": "task", "cost_usd": 0.25, "session": "s1"})),
        ("level.change", json!({"session": "s1", "level": "A2"})),
        ("radar.swept", json!({"sweep": 1})),
        ("ticket.filed", json!({"ticket_id": "T-1", "kind": "bug"})),
        ("task.done", json!({"task": "T-1"})),
    ];
    for (i, (event, payload)) in events.iter().enumerate() {
        journal
            .record("it", &actor, event, payload.clone(), &format!("it-{i}"), budget.clone())
            .expect("écriture");
    }
    let load = trace::load_tolerant(&path, true).expect("relecture");
    let _ = std::fs::remove_file(&path);

    let mut state = AppState::from_entries(load.entries);
    state.journal_path = Some("<test>".into());
    state.prompts_phase.insert("plan".into(), "plan".into());
    state.prompts_role.insert("lead".into(), "lead".into());
    state.receipts.insert("r1".into(), json!({"grade": "Good"}));
    state.ports.insert("tsf-it".into(), vec![7710]);
    state
}

fn call(state: &mut AppState, req: Request) -> Response {
    Routes::dispatch(state, &req)
}

// ---------------------------------------------------------------------------
// 1. Les 14 routes, une à une
// ---------------------------------------------------------------------------

#[test]
fn les_14_routes_http_repondent_2xx() {
    let mut st = seeded_state();
    let cases: [(&str, &str, &str); 14] = [
        ("GET", "/v1/doctor", ""),
        ("GET", "/v1/factories", ""),
        ("POST", "/v1/factories", r#"{"id":"neuve","template":"TSF4","owner":"b"}"#),
        ("GET", "/v1/factories/tsf-it/ports", ""),
        ("POST", "/v1/factories/tsf-it/ports/release", "{}"),
        ("GET", "/v1/prompts/plan", ""),
        ("GET", "/v1/prompts/roles/lead", ""),
        ("POST", "/v1/jury/run", "{}"),
        ("GET", "/v1/receipts/r1", ""),
        ("POST", "/v1/verify", r#"{"proof":{"score":0.8}}"#),
        ("POST", "/v1/mailbox/send", r#"{"to":"hmi","from":"a","body":{},"idempotencyKey":"k1"}"#),
        ("GET", "/v1/mailbox/hmi/inbox", ""),
        ("GET", "/v1/status", ""),
        ("GET", "/v1/openapi.json", ""),
    ];
    for (method, path, body) in cases {
        let req = if method == "GET" {
            Request::get(path)
        } else {
            Request::post(path, body)
        };
        let r = call(&mut st, req);
        assert!(
            (200..300).contains(&r.status),
            "{method} {path} → {} : {}",
            r.status,
            r.body
        );
        assert!(r.is_ok(), "{method} {path} : enveloppe ok=false");
    }
}

#[test]
fn openapi_declare_exactement_les_routes_routees() {
    let mut st = seeded_state();
    let r = call(&mut st, Request::get("/v1/openapi.json"));
    let routes = r.value().unwrap()["routes"].as_array().unwrap().clone();
    assert_eq!(routes.len(), 14);
    for route in routes {
        let method = route["method"].as_str().unwrap();
        let path = route["path"]
            .as_str()
            .unwrap()
            .replace("{phase}", "plan")
            .replace("{role}", "lead")
            .replace("{name}", "r1")
            .replace("{id}", "tsf-it");
        assert!(Routes::is_known(method, &path), "{method} {path} non routée");
    }
}

#[test]
fn enveloppe_respecte_le_contrat_du_corpus() {
    let mut st = seeded_state();
    // Succès : ok/value/meta
    let r = call(&mut st, Request::get("/v1/status"));
    assert_eq!(r.body["ok"], true);
    assert!(r.body["value"].is_object());
    assert_eq!(r.body["meta"]["rng"], "api/v1");
    assert!(r.body["warning"].is_null());

    // Échec : ok/warning{code,message,fix}
    let r = call(&mut st, Request::get("/v1/receipts/absent"));
    assert_eq!(r.body["ok"], false);
    assert!(r.body["value"].is_null());
    let w = &r.body["warning"];
    assert!(w["code"].as_str().unwrap().starts_with("E_"));
    assert!(!w["message"].as_str().unwrap().is_empty());
    assert!(!w["fix"].as_str().unwrap().is_empty());
}

// ---------------------------------------------------------------------------
// 2. Status : agrégation des quatre crates
// ---------------------------------------------------------------------------

#[test]
fn status_agrege_journal_budget_usine_radar_rsi() {
    let mut st = seeded_state();
    let r = call(&mut st, Request::get("/v1/status"));
    let v = r.value().unwrap();

    // trace
    assert_eq!(v["journal"]["events"], 9);
    assert_eq!(v["journal"]["chain_intact"], true);
    assert_eq!(v["journal"]["by_event"]["ticket"], 1);
    // control (usine lue depuis le journal, pas depuis un cache)
    assert_eq!(v["factories"]["total"], 1);
    assert_eq!(v["factories"]["by_state"]["RUNNING"], 1);
    // budget
    assert!(v["budgets"]["task"]["spent_usd"].is_number());
    // autonomie
    assert_eq!(v["autonomy"]["level"], "A2");
    // radar
    assert_eq!(v["radar"]["tickets_filed"], 1);
    assert_eq!(v["radar"]["by_kind"]["bug"], 1);
    // rsi (jury interne)
    assert!(v["rsi"]["grade"].is_string());
    // durée mesurée sur les succès
    assert!(r.body["meta"]["ms"].is_u64());
}

#[test]
fn status_reflete_une_usine_mint_par_l_api() {
    let mut st = seeded_state();
    let r = call(
        &mut st,
        Request::post("/v1/factories", r#"{"id":"tsf-2","template":"TSF2","owner":"c"}"#),
    );
    assert_eq!(r.status, 200);

    let r = call(&mut st, Request::get("/v1/status"));
    assert_eq!(r.value().unwrap()["factories"]["total"], 2);
}

#[test]
fn factory_mint_invalide_422_avec_fix_executable() {
    let mut st = seeded_state();
    // (corps, code attendu, mot-clé attendu dans `fix`)
    for (body, expected, hints) in [
        (
            r#"{"id":"","template":"TSF1","owner":"a"}"#,
            ErrorCode::InvalidInput,
            // le fix doit montrer le corps correct à envoyer
            &["POST /v1/factories", "id"][..],
        ),
        (
            r#"{"id":"x","template":"TSF9","owner":"a"}"#,
            ErrorCode::InvalidInput,
            // le fix doit lister les templates valides
            &["templates", "TSF1"][..],
        ),
        (
            r#"{"id":"x","template":"TSF1"}"#,
            ErrorCode::InvalidInput,
            &["owner", "POST /v1/factories"][..],
        ),
        // JSON malformé : le fix doit parler du corps, pas du mint.
        (r#"{"id":"x"#, ErrorCode::BadRequest, &["json", "JSON", "corps"][..]),
    ] {
        let r = call(&mut st, Request::post("/v1/factories", body));
        assert_eq!(r.error_code(), Some(expected), "corps {body}");
        let fix = r.body["warning"]["fix"].as_str().expect("fix fourni");
        assert!(!fix.trim().is_empty(), "fix vide pour {body}");
        assert!(
            hints.iter().any(|h| fix.to_lowercase().contains(&h.to_lowercase())),
            "fix non exécutable pour {body} : {fix:?} (attendu un de {hints:?})"
        );
    }
}

// ---------------------------------------------------------------------------
// 3. Jury : verdicts et fail-closed
// ---------------------------------------------------------------------------

#[test]
fn jury_verdicts_verts_amber_contestes() {
    let mut st = seeded_state();
    // Trace saine → green (score élevé : chaîne + succès + densité).
    let r = call(&mut st, Request::post("/v1/jury/run", "{}"));
    let v = r.value().unwrap();
    assert_eq!(v["ask_required"], false);
    assert!(matches!(
        v["verdict"].as_str().unwrap(),
        "green" | "amber"
    ));

    // Trace vide → contested (et pas une erreur HTTP).
    let mut empty = AppState::default();
    let r = call(&mut empty, Request::post("/v1/jury/run", "{}"));
    assert_eq!(r.status, 200);
    assert_eq!(r.value().unwrap()["verdict"], "contested");
    assert_eq!(r.value().unwrap()["ask_required"], true);
}

#[test]
fn jury_trace_alteree_est_contested_meme_avec_bon_score() {
    let mut st = seeded_state();
    let mut entries = st.entries.clone();
    entries[0].prev_hash = "0".repeat(64);
    let trace = serde_json::to_value(&entries).unwrap();
    let body = json!({"trace": trace}).to_string();
    let r = call(&mut st, Request::post("/v1/jury/run", &body));
    let v = r.value().unwrap();
    assert_eq!(v["chain_intact"], false);
    assert_eq!(v["verdict"], "contested");
}

#[test]
fn jury_receipt_est_stable_et_hash_la_trace() {
    let mut st = seeded_state();
    let a = call(&mut st, Request::post("/v1/jury/run", "{}"));
    let b = call(&mut st, Request::post("/v1/jury/run", "{}"));
    let ra = &a.value().unwrap()["receipt"];
    let rb = &b.value().unwrap()["receipt"];
    assert_eq!(ra["trace_hash"], rb["trace_hash"], "même trace → même receipt");
    assert_eq!(ra["trace_hash"].as_str().unwrap().len(), 64);
    assert_eq!(ra["event_count"], 9);
}

// ---------------------------------------------------------------------------
// 4. Doctor
// ---------------------------------------------------------------------------

#[test]
fn doctor_identifie_le_journal_absent() {
    let mut st = AppState::default();
    let r = call(&mut st, Request::get("/v1/doctor"));
    assert_eq!(r.status, 503, "un doctor en échec doit être visible en HTTP");
    let v = r.value().unwrap();
    assert_eq!(v["ok"], false);
    let failing: Vec<&str> = v["failing"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap())
        .collect();
    assert!(failing.contains(&"journal.configured"));
    assert!(failing.contains(&"radar.sweeps"));
    // Chaque check en échec a un fix exécutable.
    for check in v["checks"].as_array().unwrap() {
        if check["ok"] == json!(false) {
            assert!(!check["fix"].as_str().unwrap().is_empty(), "check sans fix : {check}");
        }
    }
}

#[test]
fn doctor_vert_sur_etat_seede() {
    let mut st = seeded_state();
    let r = call(&mut st, Request::get("/v1/doctor"));
    assert_eq!(r.status, 200, "{}", r.body);
    assert_eq!(r.value().unwrap()["ok"], true);
    assert_eq!(r.value().unwrap()["failing"].as_array().unwrap().len(), 0);
}

// ---------------------------------------------------------------------------
// 5. Mailbox : idempotence
// ---------------------------------------------------------------------------

#[test]
fn mailbox_exige_la_cle_et_refuse_le_doublon() {
    let mut st = seeded_state();
    let ok = r#"{"to":"hmi","from":"a","body":{"x":1},"idempotencyKey":"once"}"#;
    assert_eq!(call(&mut st, Request::post("/v1/mailbox/send", ok)).status, 200);
    assert_eq!(
        call(&mut st, Request::post("/v1/mailbox/send", ok)).error_code(),
        Some(ErrorCode::Conflict)
    );
    assert_eq!(
        call(&mut st, Request::post("/v1/mailbox/send", r#"{"to":"hmi","body":{}}"#)).error_code(),
        Some(ErrorCode::BadRequest)
    );
    // Deux destinataires différents : la même clé est acceptée.
    let autre = r#"{"to":"autre","body":{},"idempotencyKey":"once"}"#;
    assert_eq!(call(&mut st, Request::post("/v1/mailbox/send", autre)).status, 200);
}

// ---------------------------------------------------------------------------
// 6. Socket réel
// ---------------------------------------------------------------------------

/// Envoie une requête HTTP brute et rend la réponse complète (texte).
fn exchange(addr: std::net::SocketAddr, request: &str) -> String {
    let mut s = TcpStream::connect(addr).expect("connexion");
    s.write_all(request.as_bytes()).expect("écriture");
    s.set_read_timeout(Some(Duration::from_secs(5))).expect("timeout");
    let mut out = String::new();
    s.read_to_string(&mut out).expect("lecture");
    out
}

#[test]
fn socket_sert_status_et_openapi() {
    let server = Server::bind("127.0.0.1:0", seeded_state()).expect("bind");
    let addr = server.addr;

    for (path, expect) in [
        ("/v1/status", "\"journal\""),
        ("/v1/openapi.json", "\"openapi\":\"3.1.0\""),
        ("/v1/doctor", "\"checks\""),
    ] {
        let handle = std::thread::spawn(move || {
            exchange(addr, &format!("GET {path} HTTP/1.1\r\nHost: x\r\n\r\n"))
        });
        let resp = server.accept_one().expect("accept");
        let wire = handle.join().unwrap();
        assert_eq!(resp.status, 200, "{path}");
        assert!(wire.contains("HTTP/1.1 200"), "{path} : {wire}");
        assert!(wire.contains(expect), "{path} : {wire}");
    }
}

#[test]
fn socket_refuse_un_corps_non_json_et_une_methode() {
    let server = Server::bind("127.0.0.1:0", seeded_state()).expect("bind");
    let addr = server.addr;

    // Corps invalide → 400.
    let handle = std::thread::spawn(move || {
        exchange(
            addr,
            "POST /v1/jury/run HTTP/1.1\r\nHost: x\r\nContent-Length: 3\r\n\r\nabc",
        )
    });
    let resp = server.accept_one().unwrap();
    let wire = handle.join().unwrap();
    assert_eq!(resp.status, 400);
    assert!(wire.contains("E_BAD_REQUEST"));

    // Méthode inconnue → 405.
    let handle = std::thread::spawn(move || {
        exchange(addr, "DELETE /v1/status HTTP/1.1\r\nHost: x\r\n\r\n")
    });
    let resp = server.accept_one().unwrap();
    let wire = handle.join().unwrap();
    assert_eq!(resp.status, 405);
    assert!(wire.contains("E_METHOD_NOT_ALLOWED"));
}

#[test]
fn socket_auth_par_token() {
    let mut state = seeded_state();
    state.token = Some("s3cret".into());
    let server = Server::bind("127.0.0.1:0", state).expect("bind");
    let addr = server.addr;

    // Sans token.
    let handle = std::thread::spawn(move || {
        exchange(addr, "GET /v1/status HTTP/1.1\r\nHost: x\r\n\r\n")
    });
    let resp = server.accept_one().unwrap();
    let _ = handle.join().unwrap();
    assert_eq!(resp.status, 401);

    // Avec token.
    let handle = std::thread::spawn(move || {
        exchange(
            addr,
            "GET /v1/status HTTP/1.1\r\nHost: x\r\nX-Meta-Token: s3cret\r\n\r\n",
        )
    });
    let resp = server.accept_one().unwrap();
    let wire = handle.join().unwrap();
    assert_eq!(resp.status, 200, "{wire}");
}

#[test]
fn etat_partage_entre_deux_connexions() {
    let server = Server::bind("127.0.0.1:0", seeded_state()).expect("bind");
    let addr = server.addr;

    // Connexion 1 : mint une usine via l'API.
    let body = r#"{"id":"via-socket","template":"TSF1","owner":"z"}"#;
    let request = format!("POST /v1/factories HTTP/1.1\r\nHost: x\r\nContent-Length: {}\r\n\r\n{}", body.len(), body);
    let handle = std::thread::spawn(move || exchange(addr, &request));
    let resp = server.accept_one().expect("accept 1");
    let wire = handle.join().unwrap();
    assert_eq!(resp.status, 200, "{wire}");

    // Connexion 2 : l'usine est visible dans /v1/factories.
    let handle = std::thread::spawn(move || {
        exchange(addr, "GET /v1/factories HTTP/1.1\r\nHost: x\r\n\r\n")
    });
    let resp = server.accept_one().expect("accept 2");
    let wire = handle.join().unwrap();
    assert_eq!(resp.status, 200);
    assert!(wire.contains("via-socket"), "{wire}");
}

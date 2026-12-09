//! **Routage pur** : `(method, path, query) → handler → Response`.
//!
//! Le serveur ([`crate::server`]) ne fait que du transport ; toute la logique
//! de l'API est ici, dans une fonction **pure** que les tests appellent
//! directement. C'est ce qui permet de tester les 15 routes sans ouvrir un
//! socket, sans thread, sans port.
//!
//! ## Table des routes (`spec_api_systeme.md` §3)
//!
//! | # | route | ici |
//! |---|---|---|
//! | 1 | `GET /v1/doctor` | [`Routes::doctor`] |
//! | 2 | `GET /v1/factories` | [`Routes::factories`] |
//! | 3 | `POST /v1/factories` | [`Routes::mint_factory`] |
//! | 4 | `GET /v1/factories/{id}/ports` | [`Routes::ports`] |
//! | 5 | `POST /v1/factories/{id}/ports/release` | [`Routes::release_ports`] |
//! | 6 | `GET /v1/prompts/{phase}` | [`Routes::prompt_phase`] |
//! | 7 | `GET /v1/prompts/roles/{role}` | [`Routes::prompt_role`] |
//! | 8 | `POST /v1/jury/run` | [`Routes::jury_run`] |
//! | 9 | `GET /v1/receipts/{name}` | [`Routes::receipt`] |
//! | 10 | `POST /v1/verify` | [`Routes::verify`] |
//! | 11 | `POST /v1/mailbox/send` | [`Routes::mailbox_send`] |
//! | 12 | `GET /v1/mailbox/{name}/inbox` | [`Routes::mailbox_inbox`] |
//! | 13 | `GET /v1/status` | [`Routes::status`] |
//! | 15 | `GET /v1/openapi.json` | [`Routes::openapi`] |
//!
//! La route 14 (`WS /ws`) est **hors périmètre v1** : le protocole
//! `envelopes/protocol.ts` du corpus n'est pas implémenté ici (voir README,
//! « Limites assumées »).

use std::collections::BTreeMap;
use std::time::Instant;

use serde_json::{json, Value};
use trace::Scorer;

use crate::envelope::{ErrorCode, Response};

/// État de l'API : ce qu'elle sait lire.
///
/// Toutes les vues sont **dérivées du journal** (règle du corpus : « la vérité
/// est dans le journal »), sauf `ports` qui est un registre en mémoire (les
/// ports ne sont pas un événement du journal).
#[derive(Debug, Clone)]
pub struct AppState {
    /// Enveloppes du journal (déjà lues, tolérant aux lignes corrompues).
    pub entries: Vec<trace::EventEnvelope>,
    /// Registre des ports par usine (id → liste de ports).
    pub ports: BTreeMap<String, Vec<u16>>,
    /// Boîtes aux lettres (nom → messages reçus).
    pub mailboxes: BTreeMap<String, Vec<Value>>,
    /// Receipts consultables (nom → JSON).
    pub receipts: BTreeMap<String, Value>,
    /// Prompts connus (phase → texte) et par rôle (rôle → texte).
    pub prompts_phase: BTreeMap<String, String>,
    pub prompts_role: BTreeMap<String, String>,
    /// Machine de l'instance (pour les transitions d'usines).
    pub machine: String,
    /// Token attendu dans `X-Meta-Token` (`None` = API ouverte, mode dev).
    pub token: Option<String>,
    /// Journal lisible ? (sert à `/v1/doctor`).
    pub journal_path: Option<String>,
    /// Anomalies de lecture du journal (D5).
    pub load_issues: usize,
}

impl Default for AppState {
    fn default() -> Self {
        AppState {
            entries: Vec::new(),
            ports: BTreeMap::new(),
            mailboxes: BTreeMap::new(),
            receipts: BTreeMap::new(),
            prompts_phase: BTreeMap::new(),
            prompts_role: BTreeMap::new(),
            machine: "local".into(),
            token: None,
            journal_path: None,
            load_issues: 0,
        }
    }
}

impl AppState {
    /// État depuis un journal déjà chargé.
    pub fn from_entries(entries: Vec<trace::EventEnvelope>) -> Self {
        AppState { entries, ..Default::default() }
    }

    /// État depuis un fichier de journal (lecture tolérante D5).
    pub fn from_journal(path: impl AsRef<std::path::Path>) -> std::io::Result<Self> {
        let load = trace::load_tolerant(path.as_ref(), true)?;
        Ok(AppState {
            entries: load.entries,
            load_issues: load.issues.len(),
            journal_path: Some(path.as_ref().display().to_string()),
            ..Default::default()
        })
    }

    /// Le token est-il valide pour cette requête ? (`None` = API ouverte)
    pub fn authorized(&self, presented: Option<&str>) -> bool {
        match &self.token {
            None => true,
            Some(expected) => presented == Some(expected.as_str()),
        }
    }
}

/// Une requête déjà parsée.
#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub method: String,
    pub path: String,
    pub query: BTreeMap<String, String>,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl Request {
    pub fn get(path: &str) -> Self {
        Request {
            method: "GET".into(),
            path: path.into(),
            query: BTreeMap::new(),
            headers: BTreeMap::new(),
            body: Vec::new(),
        }
    }

    pub fn post(path: &str, body: &str) -> Self {
        let mut headers = BTreeMap::new();
        headers.insert("content-type".into(), "application/json".into());
        Request {
            method: "POST".into(),
            path: path.into(),
            query: BTreeMap::new(),
            headers,
            body: body.as_bytes().to_vec(),
        }
    }

    /// Avec un en-tête (nom comparaison insensible à la casse).
    pub fn with_header(mut self, name: &str, value: &str) -> Self {
        self.headers.insert(name.to_ascii_lowercase(), value.into());
        self
    }

    /// Paramètre de requête.
    pub fn param(&self, name: &str) -> Option<&str> {
        self.query.get(name).map(String::as_str)
    }

    /// Corps JSON (erreur 400 si illisible).
    pub fn json(&self) -> Result<Value, Response> {
        if self.body.is_empty() {
            return Ok(json!({}));
        }
        serde_json::from_slice(&self.body).map_err(|e| {
            Response::err(
                ErrorCode::BadRequest,
                format!("corps JSON invalide : {e}"),
                "envoyer un objet JSON valide (Content-Type: application/json)",
            )
        })
    }

    /// Token présenté dans `X-Meta-Token`.
    pub fn presented_token(&self) -> Option<&str> {
        self.headers.get("x-meta-token").map(String::as_str)
    }

    /// Segments de chemin (sans le préfixe `/v1`).
    fn segments(&self) -> Vec<&str> {
        self.path
            .split('?')
            .next()
            .unwrap_or("")
            .trim_start_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .collect()
    }
}

/// **Clé du payload `factory.*`** telle que l'entend `FactoryRegistry::from_entries`.
///
/// Une seule définition pour toute l'API : chercher `id` au lieu de `factory`
/// fait ignorer l'événement *en silence* par la projection (bug corrigé deux
/// fois dans ce crate avant d'être centralisé ici).
pub const FACTORY_KEY: &str = "factory";

/// Clé du template dans `factory.minted`.
pub const FACTORY_TEMPLATE_KEY: &str = "template";

/// Clé du propriétaire dans `factory.minted` (le registre attend `owner_agent`).
pub const FACTORY_OWNER_KEY: &str = "owner_agent";

/// L'usine `id` apparaît-elle dans le journal (`factory.minted`) ?
fn factory_in_journal(entries: &[trace::EventEnvelope], id: &str) -> bool {
    entries.iter().any(|e| {
        e.event == "factory.minted"
            && e.payload.get(FACTORY_KEY).and_then(|v| v.as_str()) == Some(id)
    })
}

/// Le routeur : toutes les routes, en pur.
pub struct Routes;

impl Routes {
    /// Point d'entrée unique : auth → préfixe → route → enveloppe.
    ///
    /// Toute erreur interne est convertie en `500 E_INTERNAL` : une **panique**
    /// n'est pas censée sortir d'ici, mais un `Result` non géré non plus.
    pub fn dispatch(state: &mut AppState, req: &Request) -> Response {
        let started = Instant::now();

        // 1. Auth (uniforme, avant tout routage : pas de fuite d'existence).
        if !state.authorized(req.presented_token()) {
            return Response::err(
                ErrorCode::Unauthorized,
                "token manquant ou invalide",
                "renseigner X-Meta-Token (ou lancer l'API sans token en dev)",
            );
        }

        // 2. Réponse métier.
        let mut response = Self::route(state, req);

        // 3. Durée mesurée, sauf sur erreur de routage (pas de `meta` là).
        let ms = started.elapsed().as_millis() as u64;
        if response.is_ok() {
            if let Some(meta) = response.body.get_mut("meta") {
                meta["ms"] = json!(ms);
            }
        }
        response
    }

    /// La route est-elle **reconnue** ? (indépendant de la ressource)
    ///
    /// Sert aux tests et à `/v1/openapi.json` : on veut prouver que chaque
    /// route déclarée est routée, sans dépendre d'un état qui la ferait
    /// répondre 404 « ressource inconnue » (ce 404-là est un succès de routage).
    pub fn is_known(method: &str, path: &str) -> bool {
        let segments = |p: &str| -> Vec<String> {
            p.split('?')
                .next()
                .unwrap_or("")
                .trim_start_matches('/')
                .split('/')
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        };
        let seg = segments(path);
        if seg.first().map(String::as_str) != Some("v1") {
            return false;
        }
        let rest: Vec<&str> = seg[1..].iter().map(String::as_str).collect();
        let get = method == "GET";
        let post = method == "POST";
        matches!(
            (get, post, rest.as_slice()),
            (true, _, ["openapi.json"])
                | (true, _, ["doctor"])
                | (true, _, ["status"])
                | (true, _, ["factories"])
                | (_, true, ["factories"])
                | (_, true, ["jury", "run"])
                | (_, true, ["verify"])
                | (_, true, ["mailbox", "send"])
                | (true, _, ["factories", _, "ports"])
                | (_, true, ["factories", _, "ports", "release"])
                // v1.1 (design_team_ask §4, design_cycle_usines)
                | (true, _, ["decisions"])
                | (true, _, ["factories", _, "state"])
                | (_, true, ["factories", _, "pause"])
                | (_, true, ["factories", _, "resume"])
                | (_, true, ["factories", _, "retire"])
                | (true, _, ["config", "effective"])
                | (true, _, ["prompts", _])
                | (true, _, ["prompts", "roles", _])
                | (true, _, ["receipts", _])
                | (true, _, ["mailbox", _, "inbox"])
        )
    }

    fn route(state: &mut AppState, req: &Request) -> Response {
        let seg = req.segments();
        // Préfixe obligatoire : /v1/…
        if seg.first() != Some(&"v1") {
            return Response::err(
                ErrorCode::NotFound,
                format!("route inconnue : {} {}", req.method, req.path),
                "toutes les routes commencent par /v1 (voir GET /v1/openapi.json)",
            );
        }
        let rest = &seg[1..];
        let get = req.method == "GET";
        let post = req.method == "POST";

        match rest {
            ["openapi.json"] if get => Self::openapi(state),
            ["doctor"] if get => Self::doctor(state),
            ["status"] if get => Self::status(state),
            ["factories"] if get => Self::factories(state),
            ["factories"] if post => Self::mint_factory(state, req),
            ["jury", "run"] if post => Self::jury_run(state, req),
            ["verify"] if post => Self::verify(state, req),
            ["mailbox", "send"] if post => Self::mailbox_send(state, req),

            ["factories", id, "ports"] if get => Self::ports(state, id),
            ["factories", id, "ports", "release"] if post => Self::release_ports(state, id),

            // v1.1 — décisions, cycle de vie, config
            ["decisions"] if get => Self::decisions(state),
            ["config", "effective"] if get => Self::config_effective(state),
            ["factories", id, "state"] if get => Self::factory_state(state, id),
            ["factories", id, "pause"] if post => Self::factory_pause(state, id, req),
            ["factories", id, "resume"] if post => Self::factory_resume(state, id),
            ["factories", id, "retire"] if post => Self::factory_retire(state, id),

            ["prompts", phase] if get => Self::prompt_phase(state, phase),
            ["prompts", "roles", role] if get => Self::prompt_role(state, role),

            ["receipts", name] if get => Self::receipt(state, name),
            ["mailbox", name, "inbox"] if get => Self::mailbox_inbox(state, name),

            // Route existante mais mauvaise méthode → 405 (et pas 404).
            ["doctor"] | ["status"] | ["factories"] | ["openapi.json"] | ["verify"]
            | ["jury", "run"] | ["mailbox", "send"] | ["decisions"]
            | ["config", "effective"] => Response::err(
                ErrorCode::MethodNotAllowed,
                format!("{} non autorisé sur {}", req.method, req.path),
                "consulter les méthodes de la route dans GET /v1/openapi.json",
            ),

            _ => Response::err(
                ErrorCode::NotFound,
                format!("route inconnue : {} {}", req.method, req.path),
                "voir GET /v1/openapi.json pour la liste des routes",
            ),
        }
    }

    // ---------------------------------------------------------------------
    // 13 · GET /v1/status — la vue agrégée de l'OS
    // ---------------------------------------------------------------------

    /// Statut agrégé : journal, budgets, autonomie, usines, radar, RSI, décisions.
    ///
    /// C'est la route qui **relie les crates** : chaque bloc vient d'un crate
    /// différent, et le tout est calculé depuis le même journal.
    pub fn status(state: &AppState) -> Response {
        let entries = &state.entries;

        // Bloc journal (trace).
        let score = trace::TraceScorer::new().score(entries);
        let chain = trace::verify_chain_report(entries);
        let journal = json!({
            "events": entries.len(),
            "chain_intact": chain.intact,
            "first_break": chain.first_break,
            "load_issues": state.load_issues,
            "path": state.journal_path,
            "score": {
                "value": score.score,
                "successes": score.successes,
                "failures": score.failures,
                "cost_usd": score.cost_usd,
                "cost_per_success": score.cost_per_success,
            },
            "by_event": count_by_prefix(entries),
        });

        // Bloc budgets (control C4).
        let ledger = control::BudgetLedger::from_entries(entries, control::BudgetLimits::kit_defaults());
        let mut budgets = serde_json::Map::new();
        for account in control::Account::ALL {
            let spent = ledger.spent_on(account);
            let used = ledger.used_pct(account);
            budgets.insert(
                account.as_str().into(),
                json!({
                    "spent_usd": round3(spent),
                    "used_pct": used.map(round3),
                    "closed": ledger.is_closed(account),
                }),
            );
        }

        // Bloc autonomie (control C1).
        let session = most_active_session(entries);
        let level = control::current_level(entries, &session)
            .or_else(|| control::current_level(entries, ""))
            .map(|l| l.as_str().to_string());
        let autonomy_block = json!({
            "session": session,
            "level": level,
            "budget_explicit": entries.iter().any(|e| e.event == "budget.line"),
            "policy_default": control::AutonomyPolicy::default_policy().level.as_str(),
        });

        // Bloc usines (control B1).
        let registry = control::FactoryRegistry::from_entries(entries);
        let mut states: BTreeMap<String, usize> = BTreeMap::new();
        let mut factories = Vec::new();
        for f in registry.factories.values() {
            *states.entry(f.state.as_str().to_string()).or_insert(0) += 1;
            factories.push(json!({
                "id": f.id,
                "state": f.state.as_str(),
                "template": f.config.as_ref().map(|c| c.template.as_str()),
                "owner": f.config.as_ref().map(|c| c.owner_agent.clone()),
                "machine": f.machine,
                "since": f.state_since,
            }));
        }
        let factory_block = json!({
            "total": registry.factories.len(),
            "by_state": states,
            "held_resources": registry.retired_with_held_resources().len(),
            "items": factories,
        });

        // Bloc radar (P2).
        let filed = entries.iter().filter(|e| e.event == "ticket.filed").count();
        let swept = entries.iter().filter(|e| e.event == "radar.swept").count();
        let mut kinds: BTreeMap<String, usize> = BTreeMap::new();
        for e in entries.iter().filter(|e| e.event == "ticket.filed") {
            if let Some(k) = e.payload.get("kind").and_then(|v| v.as_str()) {
                *kinds.entry(k.to_string()).or_insert(0) += 1;
            }
        }
        let radar = json!({
            "tickets_filed": filed,
            "sweeps": swept,
            "by_kind": kinds,
            "pending_runs": filed, // les tickets filés attendent leur run kernel
        });

        // Bloc RSI (②③④⑤).
        let eval = rsi::Evaluator::new().evaluate(entries);
        let rsi_block = json!({
            "grade": eval.grade.as_str(),
            "score": eval.score,
            "evaluated_events": eval.trace_score.event_count,
            "receipt_trace_hash": eval.receipt.trace_hash,
        });

        // Bloc décisions (C3).
        let decisions = control::decisions_view(entries);
        let open_asks = decisions.iter().filter(|d| d.status == "asked").count();

        Response::ok(json!({
            "journal": journal,
            "budgets": budgets,
            "autonomy": autonomy_block,
            "factories": factory_block,
            "radar": radar,
            "rsi": rsi_block,
            "decisions": {
                "total": decisions.len(),
                "open": open_asks,
            },
        }))
    }

    // ---------------------------------------------------------------------
    // 1 · GET /v1/doctor
    // ---------------------------------------------------------------------

    /// Santé système : chaque check est `{name, ok, detail, fix?}`.
    ///
    /// Un doctor qui dit « tout va bien » sans avoir rien vérifié est pire
    /// qu'un doctor absent — chaque ligne est une vérification réelle.
    pub fn doctor(state: &AppState) -> Response {
        let mut checks: Vec<Value> = Vec::new();

        // Journal présent ?
        let has_journal = state.journal_path.is_some();
        checks.push(json!({
            "name": "journal.configured",
            "ok": has_journal,
            "detail": state.journal_path.clone().unwrap_or_else(|| "aucun journal".into()),
            "fix": if has_journal { Value::Null } else { json!("lancer meta-api --journal <chemin>.jsonl") },
        }));

        // Chaîne intacte ?
        let chain = trace::verify_chain_report(&state.entries);
        checks.push(json!({
            "name": "journal.chain",
            "ok": chain.intact,
            "detail": if chain.intact { format!("{} enveloppes", chain.checked) } else { format!("rupture à l'index {:?}", chain.first_break) },
            "fix": if chain.intact { Value::Null } else { json!("restaurer le journal depuis une sauvegarde (append-only, ne pas éditer)") },
        }));

        // Lignes corrompues ?
        checks.push(json!({
            "name": "journal.tolerant_load",
            "ok": state.load_issues == 0,
            "detail": format!("{} anomalie(s) de lecture", state.load_issues),
            "fix": if state.load_issues == 0 { Value::Null } else { json!("inspecter les lignes tronquées (trace::replay)") },
        }));

        // Budget épuisé ?
        let ledger = control::BudgetLedger::from_entries(&state.entries, control::BudgetLimits::kit_defaults());
        let closed: Vec<&str> = control::Account::ALL
            .iter()
            .filter(|a| ledger.is_closed(**a))
            .map(|a| a.as_str())
            .collect();
        checks.push(json!({
            "name": "budget.open",
            "ok": closed.is_empty(),
            "detail": if closed.is_empty() { "aucun compte fermé".to_string() } else { format!("comptes fermés : {}", closed.join(", ")) },
            "fix": if closed.is_empty() { Value::Null } else { json!("GET /v1/status puis arbitrer le budget (control::BudgetGuard)") },
        }));

        // Événements radar récents ?
        let radar_ok = state.entries.iter().any(|e| e.event == "radar.swept");
        checks.push(json!({
            "name": "radar.sweeps",
            "ok": radar_ok,
            "detail": if radar_ok { "au moins un sweep tracé".into() } else { "aucun sweep dans le journal".to_string() },
            "fix": if radar_ok { Value::Null } else { json!("cargo run -p radar --bin meta-radar -- --journal <journal>") },
        }));

        let failing: Vec<String> = checks
            .iter()
            .filter(|c| c["ok"] == json!(false))
            .map(|c| c["name"].as_str().unwrap_or("?").to_string())
            .collect();
        let ok = failing.is_empty();

        // Le doctor échoue-t-il ? 200 quand tout va bien, 503 sinon : un client
        // peut se contenter du code HTTP (monitoring).
        let body = json!({
            "ok": ok,
            "checks": checks,
            "failing": failing,
        });
        if ok {
            Response::ok(body)
        } else {
            // On garde l'enveloppe : `value` porte le détail des checks.
            Response { status: 503, body: json!({ "ok": true, "value": body, "meta": crate::envelope::Meta::now() }) }
        }
    }

    // ---------------------------------------------------------------------
    // 2–5 · usines et ports
    // ---------------------------------------------------------------------

    /// Liste des usines (registre = projection du journal).
    pub fn factories(state: &AppState) -> Response {
        let registry = control::FactoryRegistry::from_entries(&state.entries);
        let items: Vec<Value> = registry
            .factories
            .values()
            .map(|f| {
                json!({
                    "id": f.id,
                    "state": f.state.as_str(),
                    "template": f.config.as_ref().map(|c| c.template.as_str()),
                    "owner": f.config.as_ref().map(|c| c.owner_agent.clone()),
                    "budget_account": f.config.as_ref().map(|c| c.budget_account.clone()),
                    "ports": state.ports.get(&f.id).cloned().unwrap_or_default(),
                })
            })
            .collect();
        Response::ok(json!({ "count": items.len(), "items": items }))
    }

    /// Mint d'une usine : `{id, template, owner}`.
    ///
    /// C'est la seule route d'écriture du registre v1 ; elle valide **avant**
    /// de créer (fail-closed) et renvoie la transition.
    pub fn mint_factory(state: &mut AppState, req: &Request) -> Response {
        let body = match req.json() {
            Ok(v) => v,
            Err(r) => return r,
        };
        let id = match body.get("id").and_then(|v| v.as_str()) {
            Some(s) if !s.trim().is_empty() => s.trim().to_string(),
            _ => {
                return Response::err(
                    ErrorCode::InvalidInput,
                    "champ `id` manquant ou vide",
                    "POST /v1/factories {\"id\":\"tsf-1\",\"template\":\"TSF1\",\"owner\":\"agent\"}",
                )
            }
        };
        let template = match body
            .get("template")
            .and_then(|v| v.as_str())
            .and_then(control::Template::parse)
        {
            Some(t) => t,
            None => {
                return Response::err(
                    ErrorCode::InvalidInput,
                    "champ `template` manquant ou inconnu",
                    "templates valides : TSF1, TSF2, TSF3, TSF4 (GET /v1/openapi.json)",
                )
            }
        };
        let owner = body.get("owner").and_then(|v| v.as_str()).unwrap_or("").trim().to_string();
        if owner.is_empty() {
            return Response::err(
                ErrorCode::InvalidInput,
                "champ `owner` manquant (une usine sans propriétaire est ingérable)",
                "POST /v1/factories {\"id\":\"tsf-1\",\"template\":\"TSF1\",\"owner\":\"agent\"}",
            );
        }

        let mut registry = control::FactoryRegistry::from_entries(&state.entries);
        match registry.mint(&id, template, &owner, &state.machine) {
            Ok(t) => {
                // **Le registre n'est pas la vérité : le journal l'est.** Sans
                // cet append, l'usine n'existerait que dans une variable locale :
                // un second mint du même id réussirait et `/v1/status` ne la
                // verrait jamais. On écrit donc l'événement dans le journal.
                // **Contrat du registre** (`FactoryRegistry::from_entries`) :
                // la clé est `factory` (pas `id`) et le propriétaire
                // `owner_agent` (pas `owner`). Un payload hors contrat est
                // ignoré en silence par la projection — d'où ce test de
                // contrat plus bas.
                let appended = append_event(
                    state,
                    "factory.minted",
                    // Clés littérales OBLIGATOIRES : `json!({ CONST: … })`
                    // produit la clé "CONST", pas la valeur de la constante.
                    // Le test `le_payload_mint_envoye_des_cles_litterales`
                    // verrouille ça côté route ET côté registre.
                    json!({
                        "factory": id,
                        "template": template.as_str(),
                        "owner_agent": owner,
                    }),
                    &format!("api:mint:{id}"),
                );
                if let Err(message) = appended {
                    return Response::err(
                        ErrorCode::Unavailable,
                        message,
                        "le journal est la source de vérité : vérifier son accès en écriture",
                    );
                }
                Response::ok(json!({
                    "factory": id,
                    "event": t.event,
                    "template": template.as_str(),
                    "state": "MINTED",
                }))
            }
            Err(e) => Response::err(
                ErrorCode::Conflict,
                format!("mint refusé : {e:?}"),
                "l'id est déjà pris — GET /v1/factories pour choisir un autre id",
            ),
        }
    }

    /// Ports d'une usine.
    pub fn ports(state: &AppState, id: &str) -> Response {
        // 404 si l'usine n'existe ni dans le journal ni dans le registre.
        if !factory_in_journal(&state.entries, id) && !state.ports.contains_key(id) {
            return Response::err(
                ErrorCode::NotFound,
                format!("usine inconnue : {id}"),
                "GET /v1/factories pour la liste des usines",
            );
        }
        let ports = state.ports.get(id).cloned().unwrap_or_default();
        Response::ok(json!({ "factory": id, "ports": ports, "count": ports.len() }))
    }

    /// Libère les ports d'une usine.
    pub fn release_ports(state: &mut AppState, id: &str) -> Response {
        match state.ports.get_mut(id) {
            Some(list) => {
                let released: Vec<u16> = std::mem::take(list);
                Response::ok(json!({ "factory": id, "released": released }))
            }
            None => Response::err(
                ErrorCode::NotFound,
                format!("aucun port alloué pour {id}"),
                "GET /v1/factories pour vérifier l'id de l'usine",
            ),
        }
    }

    // ---------------------------------------------------------------------
    // v1.1 · décisions (design_team_ask §4)
    // ---------------------------------------------------------------------

    /// `GET /v1/decisions` — le decision ledger, **dérivé du journal**.
    ///
    /// La vérité est dans `decision.asked` / `decision.answered` /
    /// `decision.expired` ; cette route n'est qu'une vue. Elle ne doit donc
    /// jamais rien inventer : une tâche sans événement n'apparaît pas.
    pub fn decisions(state: &AppState) -> Response {
        let rows = control::decisions_view(&state.entries);

        // Statuts observés, pour que l'HMI puisse filtrer sans tout relire.
        let mut par_statut: BTreeMap<String, usize> = BTreeMap::new();
        for r in &rows {
            *par_statut.entry(r.status.clone()).or_insert(0) += 1;
        }

        let items: Vec<Value> = rows
            .iter()
            .map(|r| {
                json!({
                    "asked_ts": r.asked_ts,
                    "answered_ts": r.answered_ts,
                    "question": r.question,
                    "trigger": r.trigger,
                    "option": r.option,
                    "decider": r.decider,
                    "status": r.status,
                })
            })
            .collect();

        // Une décision « ouverte » est une décision qui attend un humain :
        // c'est ce que l'HMI doit mettre en avant (design_team_ask §5).
        let open = rows.iter().filter(|r| r.status == "asked").count();

        Response::ok(json!({
            "total": rows.len(),
            "open": open,
            "by_status": par_statut,
            "items": items,
            // L'en-tête du fichier généré, pour que l'HMI puisse écrire
            // decisions.md sans redéfinir le format.
            "markdown_header": control::ask::DECISIONS_MD_HEADER,
        }))
    }

    // ---------------------------------------------------------------------
    // v1.1 · config effective (design_config §2)
    // ---------------------------------------------------------------------

    /// `GET /v1/config/effective` — quelle valeur s'applique, et **d'où**.
    ///
    /// Le point qui compte n'est pas la valeur mais la **couche gagnante** :
    /// quand un budget journalier est à 12 $, il faut pouvoir répondre « posé
    /// par l'équipe, pas par le défaut du kit » (`design_config.md` §2).
    pub fn config_effective(state: &AppState) -> Response {
        // On résout les limites effectives (défauts du kit, surchargables par la
        // config) ; le ledger, lui, ne sert ici qu'à refléter ce qui est déjà
        // consommé — on l'expose pour que l'appelant voie les deux ensemble.
        let limites_resolues = control::BudgetLimits::kit_defaults();
        let ledger =
            control::BudgetLedger::from_entries(&state.entries, control::BudgetLimits::kit_defaults());

        let mut limites = serde_json::Map::new();
        for account in control::Account::ALL {
            let setting = limites_resolues.limit(account);
            limites.insert(
                account.as_str().into(),
                json!({
                    "value_usd": setting.value_usd,
                    "layer": setting.layer.as_str(),
                    // Le consommé est dans le même bloc : une limite sans son
                    // usage ne dit pas si elle est sur le point de mordre.
                    "spent_usd": round3(ledger.spent_on(account)),
                    "used_pct": ledger.used_pct(account).map(round3),
                }),
            );
        }

        Response::ok(json!({
            "levels": {
                // Les niveaux viennent du journal (`level.change`), la couche
                // lue est donc toujours le runtime — on l'expose pour que
                // l'absence de pin soit vérifiable plutôt que supposée.
                "session": most_active_session(&state.entries),
                "level": control::current_level(&state.entries, &most_active_session(&state.entries))
                    .or_else(|| control::current_level(&state.entries, ""))
                    .map(|l| l.as_str().to_string()),
                "default_level": control::AutonomyPolicy::default_policy().level.as_str(),
            },
            "budgets": limites,
            "machine": state.machine,
        }))
    }

    // ---------------------------------------------------------------------
    // v1.1 · cycle de vie d'une usine (design_cycle_usines)
    // ---------------------------------------------------------------------

    /// `GET /v1/factories/{id}/state` — l'état **et** la raison de cet état.
    pub fn factory_state(state: &AppState, id: &str) -> Response {
        let registry = control::FactoryRegistry::from_entries(&state.entries);
        match registry.factories.get(id) {
            Some(f) => {
                // Une usine RETIRED qui tient encore des ressources est un bug
                // de retire, pas un détail : `design_cycle_usines.md` exige que
                // doctor le signale. On l'expose ici aussi pour que l'appelant
                // n'ait pas à rejouer la logique.
                let ports_tenus = state.ports.get(id).map(|p| p.len()).unwrap_or(0);
                let fuite = f.state == control::FactoryState::Retired && ports_tenus > 0;
                Response::ok(json!({
                    "factory": f.id,
                    "state": f.state.as_str(),
                    "since": f.state_since,
                    "machine": f.machine,
                    "template": f.config.as_ref().map(|c| c.template.as_str()),
                    "owner_agent": f.config.as_ref().map(|c| c.owner_agent.clone()),
                    "autonomy_ceiling": f.config.as_ref().map(|c| c.autonomy_ceiling.clone()),
                    "ports_tenus": ports_tenus,
                    "resources_held_after_retire": fuite,
                }))
            }
            None => Response::err(
                ErrorCode::NotFound,
                format!("usine inconnue : {id}"),
                "GET /v1/factories pour la liste des usines",
            ),
        }
    }

    /// `POST /v1/factories/{id}/pause` — pause, optionnelle­ment motivée.
    ///
    /// L'événement `factory.paused` porte le motif : une pause sans raison est
    /// indébogable six mois plus tard (c'est le cas de l'auto-pause budget).
    pub fn factory_pause(state: &mut AppState, id: &str, req: &Request) -> Response {
        // Corps facultatif : `{}` ou vide = motif par défaut. Un corps
        // *invalide* reste une erreur — on ne devine pas une intention.
        let body = match req.json() {
            Ok(v) => v,
            Err(r) => return r,
        };
        let reason = body
            .get("reason")
            .and_then(|r| r.as_str())
            .map(str::trim)
            .filter(|r| !r.is_empty())
            .unwrap_or("pause demandée via l'API")
            .to_string();

        let mut registry = control::FactoryRegistry::from_entries(&state.entries);
        match registry.pause(id, &reason) {
            Ok(t) => {
                let key = format!("api:pause:{id}:{}", t.to.as_str());
                if let Err(e) = append_event(
                    state,
                    "factory.paused",
                    json!({ "factory": id, "reason": reason }),
                    &key,
                ) {
                    return Response::err(
                        ErrorCode::Unavailable,
                        e,
                        "le journal est la source de vérité : vérifier son accès en écriture",
                    );
                }
                Response::ok(json!({
                    "factory": id,
                    "from": t.from.as_str(),
                    "state": t.to.as_str(),
                    "reason": reason,
                }))
            }
            Err(e) => Self::transition_error(id, e),
        }
    }

    /// `POST /v1/factories/{id}/resume` — reprend une usine en pause.
    pub fn factory_resume(state: &mut AppState, id: &str) -> Response {
        let mut registry = control::FactoryRegistry::from_entries(&state.entries);
        match registry.resume(id) {
            Ok(t) => {
                let key = format!("api:resume:{id}:{}", t.to.as_str());
                if let Err(e) =
                    append_event(state, "factory.resumed", json!({ "factory": id }), &key)
                {
                    return Response::err(
                        ErrorCode::Unavailable,
                        e,
                        "le journal est la source de vérité : vérifier son accès en écriture",
                    );
                }
                Response::ok(json!({
                    "factory": id,
                    "from": t.from.as_str(),
                    "state": t.to.as_str(),
                }))
            }
            Err(e) => Self::transition_error(id, e),
        }
    }

    /// `POST /v1/factories/{id}/retire` — **toujours HTL**.
    ///
    /// `design_cycle_usines.md` : « retire et upgrade = toujours HTL ». Le
    /// retrait est destructif et irréversible ; aucune autonomie ne l'autorise,
    /// quel que soit le niveau. On vérifie donc la matrice **avant** d'agir, et
    /// on libère les ports dans le même mouvement — une usine retirée qui tient
    /// ses ports est un bug de retire.
    pub fn factory_retire(state: &mut AppState, id: &str) -> Response {
        let session = most_active_session(&state.entries);
        let niveau = control::current_level(&state.entries, &session)
            .unwrap_or(control::AutonomyPolicy::default_policy().level);
        let budget_explicite = state.entries.iter().any(|e| e.event == "budget.line");
        let decision = control::authorize(niveau, control::ActionClass::Destructive, budget_explicite);

        // Trois issues distinctes, et il faut les distinguer :
        //  - HTL   → un humain peut l'autoriser : on enregistre l'Ask et on
        //            répond 423 (verrouillé **en attente de décision**) ;
        //  - Deny  → aucun humain n'est sollicité, c'est interdit (403) ;
        //  - Allow → ne devrait jamais arriver pour `destructive` : si ça
        //            arrive, c'est que la matrice a bougé, et `control` est
        //            l'autorité — on la suit plutôt que de coder en dur.
        match decision {
            control::Decision::Htl => {
                // On crée l'Ask plutôt que de refuser sèchement : le ledger
                // garde la trace qu'un humain a été sollicité, et l'HMI a de
                // quoi l'afficher.
                let ask_id = format!("retire-{id}");
                let _ = append_event(
                    state,
                    "decision.asked",
                    json!({
                        "ask": ask_id,
                        "question": format!("Retirer définitivement l'usine {id} ?"),
                        "trigger": "retire",
                        "options": ["retire", "stop"],
                        "default": "stop",
                    }),
                    &format!("api:ask:{ask_id}"),
                );
                return Response::err(
                    ErrorCode::Locked,
                    format!(
                        "retirer {id} exige une décision humaine (niveau {} → {})",
                        niveau.as_str(),
                        decision.as_str()
                    ),
                    format!(
                        "ouvrir l'Ask déjà enregistré (id {ask_id}) et répondre via l'HMI ; \
                         retire est toujours HTL, aucun niveau ne l'autorise seul"
                    ),
                );
            }
            control::Decision::Deny => {
                return Response::err(
                    ErrorCode::Forbidden,
                    format!(
                        "retirer {id} est interdit au niveau {} (pas même une escalade)",
                        niveau.as_str()
                    ),
                    "élever d'abord le niveau d'autonomie par une décision humaine (Team Ask)",
                );
            }
            _ => {}
        }

        let mut registry = control::FactoryRegistry::from_entries(&state.entries);
        match registry.retire(id) {
            Ok(t) => {
                let key = format!("api:retire:{id}:{}", t.to.as_str());
                if let Err(e) =
                    append_event(state, "factory.retired", json!({ "factory": id }), &key)
                {
                    return Response::err(
                        ErrorCode::Unavailable,
                        e,
                        "le journal est la source de vérité : vérifier son accès en écriture",
                    );
                }
                // Libération des ressources dans le même geste.
                let released: Vec<u16> = state.ports.remove(id).unwrap_or_default();
                Response::ok(json!({
                    "factory": id,
                    "from": t.from.as_str(),
                    "state": t.to.as_str(),
                    "released": released,
                }))
            }
            Err(e) => Self::transition_error(id, e),
        }
    }

    /// Traduit une erreur de transition `control` en réponse d'API.
    ///
    /// Deux familles, et les confondre serait un mensonge à l'appelant :
    /// - **404** `Unknown` : la ressource n'existe pas ;
    /// - **409** pour tout le reste : l'entrée est valide, c'est l'**état** de
    ///   la ressource qui interdit l'opération (`design_erreurs.md` §4).
    fn transition_error(id: &str, e: control::TransitionError) -> Response {
        if matches!(e, control::TransitionError::Unknown { .. }) {
            return Response::err(
                ErrorCode::NotFound,
                format!("usine inconnue : {id}"),
                "GET /v1/factories pour la liste des usines",
            );
        }
        Response::err(
            ErrorCode::Conflict,
            format!("transition impossible sur {id} : {e}"),
            format!("GET /v1/factories/{id}/state pour connaître l'état courant, puis choisir une transition valide"),
        )
    }

    // ---------------------------------------------------------------------
    // 6–7 · prompts
    // ---------------------------------------------------------------------

    pub fn prompt_phase(state: &AppState, phase: &str) -> Response {
        match state.prompts_phase.get(phase) {
            Some(text) => Response::ok(json!({ "phase": phase, "prompt": text })),
            None => Response::err(
                ErrorCode::NotFound,
                format!("phase inconnue : {phase}"),
                "phases disponibles : plan, implement, test, evaluate, release",
            ),
        }
    }

    pub fn prompt_role(state: &AppState, role: &str) -> Response {
        match state.prompts_role.get(role) {
            Some(text) => Response::ok(json!({ "role": role, "prompt": text })),
            None => Response::err(
                ErrorCode::NotFound,
                format!("rôle inconnu : {role}"),
                "GET /v1/openapi.json pour la liste des rôles configurés",
            ),
        }
    }

    // ---------------------------------------------------------------------
    // 8 · POST /v1/jury/run — la délibération déterministe
    // ---------------------------------------------------------------------

    /// Juri : évalue une trace (ou le journal courant) contre un seuil et rend
    /// un verdict signé.
    ///
    /// Formats acceptés :
    /// - `{}` → évalue le journal de l'instance ;
    /// - `{"trace": [...]}` → évalue une trace fournie (rejeu hors-ligne) ;
    /// - `{"threshold": 0.5}` → seuil de contestation (défaut `0.5`, borne
    ///   `[0,1]` sinon 422).
    ///
    /// Verdicts : `green` (score ≥ 0.75), `amber` (≥ seuil), `contested`
    /// (< seuil) — le vocabulaire de `design_autonomie.md` §2 et
    /// `design_team_ask.md` §4 (jury `contested` → Ask humain).
    pub fn jury_run(state: &AppState, req: &Request) -> Response {
        let body = match req.json() {
            Ok(v) => v,
            Err(r) => return r,
        };

        let threshold = match body.get("threshold") {
            None => 0.5,
            Some(v) => match v.as_f64() {
                Some(f) if (0.0..=1.0).contains(&f) => f,
                _ => {
                    return Response::err(
                        ErrorCode::InvalidInput,
                        "`threshold` doit être un nombre dans [0,1]",
                        "POST /v1/jury/run {\"threshold\":0.5}",
                    )
                }
            },
        };

        // Trace fournie ou journal courant.
        let entries: Vec<trace::EventEnvelope> = match body.get("trace") {
            None | Some(Value::Null) => state.entries.clone(),
            Some(value) => match serde_json::from_value(value.clone()) {
                Ok(v) => v,
                Err(e) => {
                    return Response::err(
                        ErrorCode::InvalidInput,
                        format!("`trace` invalide : {e}"),
                        "fournir une liste d'enveloppes EventEnvelope (voir trace::EventEnvelope)",
                    )
                }
            },
        };

        let report = rsi::Evaluator::new().evaluate(&entries);
        let verdict = if report.score >= 0.75 {
            "green"
        } else if report.score >= threshold {
            "amber"
        } else {
            "contested"
        };
        // Une trace non contestée qui porte une chaîne cassée reste contestée :
        // la conformité prime sur le score (règle fail-closed du corpus).
        let verdict = if !report.trace_score.chain_intact { "contested" } else { verdict };

        Response::ok(json!({
            "verdict": verdict,
            "score": report.score,
            "threshold": threshold,
            "grade": report.grade.as_str(),
            "chain_intact": report.trace_score.chain_intact,
            "events": report.trace_score.event_count,
            "receipt": {
                "trace_hash": report.receipt.trace_hash,
                "event_count": report.receipt.event_count,
                "grade": report.receipt.grade.as_str(),
                "score": report.receipt.score,
            },
            "ask_required": verdict == "contested",
        }))
    }

    // ---------------------------------------------------------------------
    // 9–10 · receipts et verify
    // ---------------------------------------------------------------------

    pub fn receipt(state: &AppState, name: &str) -> Response {
        match state.receipts.get(name) {
            Some(v) => Response::ok(v.clone()),
            None => Response::err(
                ErrorCode::NotFound,
                format!("receipt inconnu : {name}"),
                "POST /v1/jury/run pour produire un receipt de trace",
            ),
        }
    }

    /// Vérification d'une preuve : `{proof: <json>}` → verdict.
    ///
    /// Trois contrôles indépendants, dans cet ordre : forme (objet), chaîne
    /// (si la preuve porte `entries`), score (si elle porte `score`).
    pub fn verify(state: &AppState, req: &Request) -> Response {
        let body = match req.json() {
            Ok(v) => v,
            Err(r) => return r,
        };
        let Some(proof) = body.get("proof") else {
            return Response::err(
                ErrorCode::InvalidInput,
                "champ `proof` manquant",
                "POST /v1/verify {\"proof\":{\"score\":0.9,\"entries\":[]}}",
            );
        };
        if !proof.is_object() {
            return Response::err(
                ErrorCode::InvalidInput,
                "`proof` doit être un objet JSON",
                "POST /v1/verify {\"proof\":{\"score\":0.9}}",
            );
        }

        let mut checks: Vec<Value> = Vec::new();
        checks.push(json!({ "name": "proof.shape", "ok": true }));

        if let Some(entries) = proof.get("entries") {
            match serde_json::from_value::<Vec<trace::EventEnvelope>>(entries.clone()) {
                Ok(list) => {
                    let chain = trace::verify_chain_report(&list);
                    checks.push(json!({
                        "name": "proof.chain",
                        "ok": chain.intact,
                        "detail": format!("{} enveloppes vérifiées", chain.checked),
                    }));
                }
                Err(e) => checks.push(json!({
                    "name": "proof.chain",
                    "ok": false,
                    "detail": format!("entries illisibles : {e}"),
                })),
            }
        }

        if let Some(score) = proof.get("score") {
            let ok = score.as_f64().map(|s| (0.0..=1.0).contains(&s)).unwrap_or(false);
            checks.push(json!({
                "name": "proof.score",
                "ok": ok,
                "detail": format!("score = {score}"),
            }));
        }

        // Cohérence avec le journal vivant : une preuve antérieure au journal
        // n'est pas vérifiable (on ne peut pas la rejouer contre un état absent).
        checks.push(json!({
            "name": "journal.present",
            "ok": !state.entries.is_empty(),
            "detail": format!("{} événements dans le journal", state.entries.len()),
        }));

        let all_ok = checks.iter().all(|c| c["ok"] == json!(true));
        Response::ok(json!({ "verified": all_ok, "checks": checks }))
    }

    // ---------------------------------------------------------------------
    // 11–12 · mailbox
    // ---------------------------------------------------------------------

    /// Envoi d'un message : `{to, from, body, idempotencyKey}`.
    ///
    /// **`idempotencyKey` requis** (spec route 11) : sans elle, un retry réseau
    /// duplique le message. La clé est refusée si déjà vue pour ce destinataire.
    pub fn mailbox_send(state: &mut AppState, req: &Request) -> Response {
        let body = match req.json() {
            Ok(v) => v,
            Err(r) => return r,
        };
        let to = body.get("to").and_then(|v| v.as_str()).map(str::trim).unwrap_or("");
        if to.is_empty() {
            return Response::err(
                ErrorCode::InvalidInput,
                "champ `to` manquant",
                "POST /v1/mailbox/send {\"to\":\"hmi\",\"from\":\"agent\",\"body\":{},\"idempotencyKey\":\"k-1\"}",
            );
        }
        let key = body.get("idempotencyKey").and_then(|v| v.as_str()).map(str::trim).unwrap_or("");
        if key.is_empty() {
            return Response::err(
                ErrorCode::BadRequest,
                "`idempotencyKey` requis (un retry sans clé duplique le message)",
                "POST /v1/mailbox/send {…,\"idempotencyKey\":\"<unique>\"}",
            );
        }
        let from = body.get("from").and_then(|v| v.as_str()).unwrap_or("unknown");

        let inbox = state.mailboxes.entry(to.to_string()).or_default();
        // Déduplication : la clé est cherchée dans les messages déjà reçus.
        let duplicate = inbox.iter().any(|m| m.get("idempotencyKey").and_then(|v| v.as_str()) == Some(key));
        if duplicate {
            return Response::err(
                ErrorCode::Conflict,
                format!("idempotencyKey `{key}` déjà utilisée pour `{to}`"),
                "réutiliser la clé d'origine (le message est déjà livré) ou en générer une nouvelle",
            );
        }
        let message = json!({
            "idempotencyKey": key,
            "from": from,
            "to": to,
            "body": body.get("body").cloned().unwrap_or(Value::Null),
            "ts": trace::envelope::now_iso(),
        });
        inbox.push(message.clone());
        Response::ok(json!({ "delivered": true, "to": to, "idempotencyKey": key, "depth": inbox.len() }))
    }

    /// Boîte de réception d'un nom (vide = 200 avec liste vide, pas 404).
    pub fn mailbox_inbox(state: &AppState, name: &str) -> Response {
        let messages = state.mailboxes.get(name).cloned().unwrap_or_default();
        Response::ok(json!({ "inbox": name, "count": messages.len(), "messages": messages }))
    }

    // ---------------------------------------------------------------------
    // 15 · GET /v1/openapi.json
    // ---------------------------------------------------------------------

    /// Le contrat lui-même : généré depuis la table des routes (pas recopié).
    pub fn openapi(state: &AppState) -> Response {
        let routes: Vec<Value> = ROUTE_TABLE
            .iter()
            .map(|(method, path, desc)| json!({ "method": method, "path": path, "description": desc }))
            .collect();
        // Les prompts configurés sont exposés pour que le client découvre les
        // valeurs valides sans lire le code.
        let mut phases: Vec<&String> = state.prompts_phase.keys().collect();
        phases.sort();
        let mut roles: Vec<&String> = state.prompts_role.keys().collect();
        roles.sort();
        Response::ok(json!({
            "openapi": "3.1.0",
            "rng": crate::envelope::RNG,
            "info": {
                "title": "Agentic OS API",
                "version": env!("CARGO_PKG_VERSION"),
            },
            "servers": [{ "url": "http://127.0.0.1:7700" }],
            "envelope": {
                "ok": "{ ok: true, value, meta: { rng, ts, ms? } }",
                "err": "{ ok: false, warning: { code, message, fix } }",
            },
            "routes": routes,
            "prompts": { "phases": phases, "roles": roles },
            "out_of_scope": [
                "WS /ws : route 14, protocole envelopes/protocol.ts non implémenté en v1",
                "MCP : 4 serveurs stdio / 14 tools (spec_api_systeme.md §5)",
            ],
        }))
    }
}


/// Table des routes — **source unique** de `/v1/openapi.json`.
const ROUTE_TABLE: &[(&str, &str, &str)] = &[
    ("GET", "/v1/doctor", "santé système (checks + runtimes)"),
    ("GET", "/v1/factories", "liste des usines + ports"),
    ("POST", "/v1/factories", "mint d'une usine {id, template, owner}"),
    ("GET", "/v1/factories/{id}/ports", "ports d'une usine"),
    ("POST", "/v1/factories/{id}/ports/release", "libérer les ports"),
    // v1.1 — design_team_ask §4 et design_cycle_usines
    ("GET", "/v1/decisions", "decision ledger (vue dérivée du journal)"),
    ("GET", "/v1/config/effective", "valeur ET couche gagnante par réglage"),
    ("GET", "/v1/factories/{id}/state", "état d'une usine + ressources tenues"),
    ("POST", "/v1/factories/{id}/pause", "mettre en pause (motif facultatif)"),
    ("POST", "/v1/factories/{id}/resume", "reprendre une usine en pause"),
    ("POST", "/v1/factories/{id}/retire", "retirer définitivement (toujours HTL)"),
    ("GET", "/v1/prompts/{phase}", "prompt d'une phase ADW"),
    ("GET", "/v1/prompts/roles/{role}", "prompt d'un rôle"),
    ("POST", "/v1/jury/run", "délibération → verdict + receipt"),
    ("GET", "/v1/receipts/{name}", "lire un receipt"),
    ("POST", "/v1/verify", "vérifier une preuve"),
    ("POST", "/v1/mailbox/send", "envoyer un message (idempotencyKey requis)"),
    ("GET", "/v1/mailbox/{name}/inbox", "boîte de réception"),
    ("GET", "/v1/status", "vue agrégée de l'OS"),
    ("GET", "/v1/openapi.json", "le contrat lui-même"),
];

/// Ajoute un événement au journal en mémoire, **avec le bon chaînage**.
///
/// `EventEnvelope::new` pose `prev_hash = hash_of("", "")`, ce qui n'est vrai
/// que pour la première ligne. On recopie donc le hash de la dernière
/// enveloppe : sans ça, toute écriture via l'API casserait la chaîne, et
/// `doctor` basculerait en 503 au premier mint.
///
/// Idempotence : un événement de même `idempotencyKey` n'est pas réécrit (même
/// contrat que `TraceJournal`).
fn append_event(
    state: &mut AppState,
    event: &str,
    payload: Value,
    key: &str,
) -> Result<(), String> {
    if state
        .entries
        .iter()
        .any(|e| e.idempotency_key == key)
    {
        return Ok(());
    }
    let prev = match state.entries.last() {
        Some(last) => last.compute_hash(),
        None => trace::envelope::hash_of("", ""),
    };
    let actor = trace::envelope::Actor {
        session: "api".into(),
        role: "hmi".into(),
        level: "A2".into(),
    };
    let mut env = trace::EventEnvelope::new(
        &state.machine,
        &actor,
        event,
        payload,
        key,
        trace::envelope::BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 },
    );
    env.prev_hash = prev;
    state.entries.push(env);
    Ok(())
}

/// Compte les événements par préfixe (`task.`, `budget.`…).
fn count_by_prefix(entries: &[trace::EventEnvelope]) -> BTreeMap<String, usize> {
    let mut out: BTreeMap<String, usize> = BTreeMap::new();
    for e in entries {
        let prefix = e.event.split('.').next().unwrap_or("?");
        *out.entry(prefix.to_string()).or_insert(0) += 1;
    }
    out
}

/// Session la plus active (celle avec le plus d'événements).
///
/// Sert au niveau d'autonomie par défaut de `/v1/status` : une instance sans
/// `level.change` doit encore répondre « quel niveau s'applique ? ».
fn most_active_session(entries: &[trace::EventEnvelope]) -> String {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for e in entries {
        *counts.entry(e.actor.session.as_str()).or_insert(0) += 1;
    }
    counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(a.0)))
        .map(|(s, _)| s.to_string())
        .unwrap_or_default()
}

fn round3(v: f64) -> f64 {
    (v * 1000.0).round() / 1000.0
}

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::{Actor, BudgetSnapshot};

    fn actor() -> Actor {
        Actor { session: "s1".into(), role: "worker".into(), level: "A2".into() }
    }

    /// Petit constructeur d'enveloppe : l'id/ts/hash sont générés par `trace`.
    fn env(event: &str, payload: Value) -> trace::EventEnvelope {
        let key = format!("k-{event}-{}", payload.to_string().len());
        trace::EventEnvelope::new(
            "m1",
            &actor(),
            event,
            payload,
            &key,
            BudgetSnapshot { task_spent_usd: 0.1, remaining_pct: 90 },
        )
    }

    /// Construit un état dont les enveloppes sont **chaînées** (comme un vrai
    /// journal) : `EventEnvelope::new` laisse `prev_hash` au hash du vide, donc
    /// recoller deux enveloppes brutes produit une chaîne cassée.
    fn state_with(events: &[(&str, Value)]) -> AppState {
        AppState::from_entries(chain(events.iter().map(|(e, p)| env(e, p.clone())).collect()))
    }

    /// Recâble `prev_hash` pour que `verify_chain_report` voie une chaîne
    /// intacte (même contrat que `TraceJournal`).
    fn chain(mut entries: Vec<trace::EventEnvelope>) -> Vec<trace::EventEnvelope> {
        let mut prev = trace::envelope::hash_of("", "");
        for e in entries.iter_mut() {
            e.prev_hash = prev.clone();
            prev = e.compute_hash();
        }
        entries
    }

    #[test]
    fn route_inconnue_404_avec_fix() {
        let mut st = AppState::default();
        let r = Routes::dispatch(&mut st, &Request::get("/v2/nope"));
        assert_eq!(r.status, 404);
        assert_eq!(r.error_code(), Some(ErrorCode::NotFound));
        assert!(r.body["warning"]["fix"].as_str().unwrap().contains("openapi"));
    }

    #[test]
    fn mauvaise_methode_405_pas_404() {
        let mut st = AppState::default();
        let r = Routes::dispatch(&mut st, &Request::post("/v1/status", "{}"));
        assert_eq!(r.status, 405);
        assert_eq!(r.error_code(), Some(ErrorCode::MethodNotAllowed));
    }

    #[test]
    fn auth_uniforme_avant_routage() {
        let mut st = AppState::default();
        st.token = Some("secret".into());
        // Sans token : 401 même sur une route inexistante (pas de fuite).
        let r = Routes::dispatch(&mut st, &Request::get("/v1/inexistant"));
        assert_eq!(r.status, 401);
        // Mauvais token.
        let r = Routes::dispatch(&mut st, &Request::get("/v1/status").with_header("X-Meta-Token", "faux"));
        assert_eq!(r.status, 401);
        // Bon token.
        let r = Routes::dispatch(&mut st, &Request::get("/v1/status").with_header("X-Meta-Token", "secret"));
        assert_eq!(r.status, 200);
    }

    #[test]
    fn status_agrege_les_quatre_crates() {
        let st = state_with(&[
            ("task.done", json!({"task": "t1"})),
            ("budget.line", json!({"account": "task", "cost_usd": 0.5})),
            ("factory.minted", json!({"factory": "tsf-1"})),
            ("ticket.filed", json!({"ticket_id": "T-1", "kind": "bug"})),
            ("radar.swept", json!({"sweep": 1})),
        ]);
        let mut st = st;
        let r = Routes::dispatch(&mut st, &Request::get("/v1/status"));
        assert_eq!(r.status, 200);
        let v = r.value().unwrap();
        assert_eq!(v["journal"]["events"], 5);
        assert_eq!(v["journal"]["chain_intact"], true);
        assert_eq!(v["radar"]["tickets_filed"], 1);
        assert_eq!(v["radar"]["sweeps"], 1);
        assert_eq!(v["radar"]["by_kind"]["bug"], 1);
        assert_eq!(v["factories"]["total"], 1);
        assert!(v["rsi"]["grade"].is_string());
        assert!(v["budgets"].is_object());
        assert!(v["autonomy"]["session"].is_string());
        assert_eq!(r.body["meta"]["rng"], "api/v1", "meta est frère de value");
        assert!(r.body["meta"]["ms"].is_u64());
    }

    #[test]
    fn doctor_vert_sur_journal_sain() {
        let mut st = state_with(&[
            ("radar.swept", json!({"sweep": 1})),
            ("task.done", json!({"task": "t1"})),
        ]);
        st.journal_path = Some("/tmp/j.jsonl".into());
        let r = Routes::dispatch(&mut st, &Request::get("/v1/doctor"));
        assert_eq!(r.status, 200);
        let v = r.value().unwrap();
        assert_eq!(v["ok"], true);
        assert_eq!(v["checks"].as_array().unwrap().len(), 5);
    }

    #[test]
    fn doctor_rouge_si_chain_cassee_et_status_503() {
        let mut entries = vec![
            env("task.done", json!({})),
            env("task.done", json!({"x": 1})),
        ];
        // On casse le prev_hash de la seconde enveloppe (journal falsifié).
        entries[1].prev_hash = "0".repeat(64);
        let mut st = AppState::from_entries(entries);
        st.journal_path = Some("/tmp/j.jsonl".into());
        let r = Routes::dispatch(&mut st, &Request::get("/v1/doctor"));
        assert_eq!(r.status, 503);
        let v = r.value().unwrap();
        assert_eq!(v["ok"], false);
        assert!(v["failing"].as_array().unwrap().iter().any(|x| x == "journal.chain"));
    }

    #[test]
    fn mint_usine_puis_ports_et_conflit() {
        let mut st = state_with(&[("factory.minted", json!({"factory": "existante"}))]);
        // Mint valide.
        let r = Routes::dispatch(
            &mut st,
            &Request::post("/v1/factories", r#"{"id":"tsf-2","template":"TSF1","owner":"agent-a"}"#),
        );
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["template"], "TSF1");
        // Re-mint du même id → 409.
        let r = Routes::dispatch(
            &mut st,
            &Request::post("/v1/factories", r#"{"id":"tsf-2","template":"TSF1","owner":"agent-a"}"#),
        );
        assert_eq!(r.status, 409);
    }

    #[test]
    fn le_payload_mint_est_compris_par_le_registre_control() {
        // Test de contrat entre deux crates : l'API écrit `factory.minted`,
        // control le projette. Si les clés divergent (`id` vs `factory`,
        // `owner` vs `owner_agent`), la projection ignore l'événement **en
        // silence** — c'est exactement le bug qui a fait échouer ce crate.
        let mut st = AppState::default();
        let r = Routes::dispatch(
            &mut st,
            &Request::post("/v1/factories", r#"{"id":"contrat","template":"TSF3","owner":"agent-x"}"#),
        );
        assert_eq!(r.status, 200);

        let registry = control::FactoryRegistry::from_entries(&st.entries);
        let f = registry.get("contrat").expect("l'usine doit exister dans la projection");
        assert_eq!(f.state, control::FactoryState::Minted);
        let cfg = f.config.as_ref().expect("config présente");
        assert_eq!(cfg.template, control::Template::Tsf3);
        assert_eq!(cfg.owner_agent, "agent-x", "clé `owner_agent` attendue par le registre");
    }

    #[test]
    fn mint_valide_les_champs_avec_fix() {
        let mut st = AppState::default();
        for (body, code) in [
            (r#"{"template":"TSF1","owner":"a"}"#, ErrorCode::InvalidInput),
            (r#"{"id":"x","template":"NOPE","owner":"a"}"#, ErrorCode::InvalidInput),
            (r#"{"id":"x","template":"TSF1"}"#, ErrorCode::InvalidInput),
            (r#"{"id":"x","template":"TSF1","owner":"a""#, ErrorCode::BadRequest),
        ] {
            let r = Routes::dispatch(&mut st, &Request::post("/v1/factories", body));
            assert_eq!(r.error_code(), Some(code), "corps: {body}");
            assert!(!r.body["warning"]["fix"].as_str().unwrap().is_empty());
        }
    }

    #[test]
    fn le_payload_mint_envoye_des_cles_litterales() {
        // Le vrai piège : `json!({ CONST: v })` sérialise la clé "CONST".
        // On inspecte donc le payload RÉELLEMENT écrit dans le journal.
        let mut st = state_with(&[]);
        let r = Routes::dispatch(
            &mut st,
            &Request::post("/v1/factories", r#"{"id":"f9","template":"TSF4","owner":"agent-z"}"#),
        );
        assert_eq!(r.status, 200, "{}", r.body);
        let minted = st
            .entries
            .iter()
            .find(|e| e.event == "factory.minted")
            .expect("factory.minted écrit");
        let obj = minted.payload.as_object().unwrap();
        let mut keys: Vec<&str> = obj.keys().map(|s| s.as_str()).collect();
        keys.sort_unstable();
        assert_eq!(keys, vec!["factory", "owner_agent", "template"], "clés écrites : {keys:?}");
        assert_eq!(minted.payload["factory"], "f9");
        assert_eq!(minted.payload["owner_agent"], "agent-z");
        // Et la projection control le comprend : statut non nul, pas "ignoré".
        assert!(factory_in_journal(&st.entries, "f9"));
    }

    #[test]
    fn les_cles_du_payload_factory_sont_celles_du_registre() {
        // Verrou de contrat : ces trois constantes doivent rester alignées sur
        // `control::FactoryRegistry::from_entries`. Si control change ses clés,
        // ce test le dit avant que la projection n'ignore les événements.
        assert_eq!(FACTORY_KEY, "factory");
        assert_eq!(FACTORY_TEMPLATE_KEY, "template");
        assert_eq!(FACTORY_OWNER_KEY, "owner_agent");

        // Et le helper d'existence lit bien cette clé.
        let st = state_with(&[("factory.minted", json!({"factory": "cle"}))]);
        assert!(factory_in_journal(&st.entries, "cle"));
        assert!(!factory_in_journal(&st.entries, "inconnue"));
        // Un payload qui n'utilise pas la clé n'est pas vu (c'est le piège).
        let bad = state_with(&[("factory.minted", json!({"id": "cle"}))]);
        assert!(!factory_in_journal(&bad.entries, "cle"));
    }

    #[test]
    fn ports_404_puis_200_puis_release() {
        let mut st = state_with(&[("factory.minted", json!({"factory": "f1"}))]);
        let r = Routes::dispatch(&mut st, &Request::get("/v1/factories/f1/ports"));
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["count"], 0);
        st.ports.insert("f1".into(), vec![7700, 7701]);
        let r = Routes::dispatch(&mut st, &Request::get("/v1/factories/f1/ports"));
        assert_eq!(r.value().unwrap()["ports"], json!([7700, 7701]));
        let r = Routes::dispatch(&mut st, &Request::post("/v1/factories/f1/ports/release", "{}"));
        assert_eq!(r.value().unwrap()["released"], json!([7700, 7701]));
        let r = Routes::dispatch(&mut st, &Request::get("/v1/factories/inconnue/ports"));
        assert_eq!(r.status, 404);
    }
    #[test]
    fn prompts_404_avec_valeurs_valides() {
        let mut st = AppState::default();
        st.prompts_phase.insert("plan".into(), "planifie la tâche".into());
        st.prompts_role.insert("lead".into(), "tu es le lead".into());

        let r = Routes::dispatch(&mut st, &Request::get("/v1/prompts/plan"));
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["prompt"], "planifie la tâche");

        let r = Routes::dispatch(&mut st, &Request::get("/v1/prompts/nope"));
        assert_eq!(r.status, 404);
        assert!(r.body["warning"]["fix"].as_str().unwrap().contains("plan"));

        let r = Routes::dispatch(&mut st, &Request::get("/v1/prompts/roles/lead"));
        assert_eq!(r.value().unwrap()["role"], "lead");

        // /prompts/roles (sans rôle) est une route inconnue.
        let r = Routes::dispatch(&mut st, &Request::get("/v1/prompts/roles"));
        assert_eq!(r.status, 404);
    }

    #[test]
    fn jury_vert_sur_trace_saine() {
        let mut st = state_with(&[("task.done", json!({"task": "t1"}))]);
        let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", "{}"));
        assert_eq!(r.status, 200);
        let v = r.value().unwrap();
        assert_eq!(v["verdict"], "green");
        assert_eq!(v["ask_required"], false);
        assert!(v["receipt"]["trace_hash"].as_str().unwrap().len() == 64);
        assert_eq!(v["events"], 1);
    }

    #[test]
    fn jury_contested_quand_trace_vide() {
        let mut st = AppState::default();
        let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", "{}"));
        let v = r.value().unwrap();
        assert_eq!(v["verdict"], "contested");
        assert_eq!(v["ask_required"], true);
        // Une trace vide n'est pas une erreur : c'est un verdict.
        assert_eq!(r.status, 200);
    }

    #[test]
    fn jury_trace_fournie_et_seuil_borne() {
        let mut st = AppState::default();
        // Trace fournie : un task.done sain.
        let trace = json!([env("task.done", json!({"task": "t"}))]);
        let body = json!({ "trace": trace, "threshold": 0.9 }).to_string();
        let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", &body));
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["threshold"], 0.9);

        for bad in ["{\"threshold\":1.5}", "{\"threshold\":\"haut\"}"] {
            let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", bad));
            assert_eq!(r.error_code(), Some(ErrorCode::InvalidInput), "{bad}");
        }
        // Trace illisible → 422 avec fix.
        let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", "{\"trace\":123}"));
        assert_eq!(r.error_code(), Some(ErrorCode::InvalidInput));
    }

    #[test]
    fn jury_contested_si_chain_cassee_meme_avec_bon_score() {
        let mut entries = chain(vec![env("task.done", json!({"task": "t"}))]);
        entries[0].prev_hash = "f".repeat(64);
        let st = AppState::from_entries(entries);
        let mut st = st;
        let r = Routes::dispatch(&mut st, &Request::post("/v1/jury/run", "{}"));
        assert_eq!(r.value().unwrap()["verdict"], "contested");
        assert_eq!(r.value().unwrap()["chain_intact"], false);
    }

    #[test]
    fn receipts_404_puis_200() {
        let mut st = AppState::default();
        let r = Routes::dispatch(&mut st, &Request::get("/v1/receipts/r1"));
        assert_eq!(r.status, 404);
        st.receipts.insert("r1".into(), json!({"grade": "Good"}));
        let r = Routes::dispatch(&mut st, &Request::get("/v1/receipts/r1"));
        assert_eq!(r.value().unwrap()["grade"], "Good");
    }

    #[test]
    fn verify_controle_forme_chaine_et_score() {
        let mut st = state_with(&[("task.done", json!({})), ("task.done", json!({"a": 1}))]);
        let entries = json!(&st.entries);
        // Preuve valide.
        let body = json!({ "proof": { "score": 0.9, "entries": entries } }).to_string();
        let r = Routes::dispatch(&mut st, &Request::post("/v1/verify", &body));
        assert_eq!(r.value().unwrap()["verified"], true);

        // Score hors bornes.
        let body = json!({ "proof": { "score": 1.7 } }).to_string();
        let r = Routes::dispatch(&mut st, &Request::post("/v1/verify", &body));
        assert_eq!(r.value().unwrap()["verified"], false);

        // Sans proof → 422.
        let r = Routes::dispatch(&mut st, &Request::post("/v1/verify", "{}"));
        assert_eq!(r.error_code(), Some(ErrorCode::InvalidInput));

        // Proof non-objet → 422.
        let r = Routes::dispatch(&mut st, &Request::post("/v1/verify", "{\"proof\":[]}"));
        assert_eq!(r.error_code(), Some(ErrorCode::InvalidInput));
    }

    #[test]
    fn mailbox_idempotence_et_inbox() {
        let mut st = AppState::default();
        let msg = r#"{"to":"hmi","from":"agent","body":{"t":1},"idempotencyKey":"k1"}"#;
        let r = Routes::dispatch(&mut st, &Request::post("/v1/mailbox/send", msg));
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["depth"], 1);

        // Même clé → 409 (idempotence exigée par la spec).
        let r = Routes::dispatch(&mut st, &Request::post("/v1/mailbox/send", msg));
        assert_eq!(r.error_code(), Some(ErrorCode::Conflict));

        // Clé absente → 400.
        let r = Routes::dispatch(
            &mut st,
            &Request::post("/v1/mailbox/send", r#"{"to":"hmi","body":{}}"#),
        );
        assert_eq!(r.error_code(), Some(ErrorCode::BadRequest));

        // Inbox.
        let r = Routes::dispatch(&mut st, &Request::get("/v1/mailbox/hmi/inbox"));
        assert_eq!(r.value().unwrap()["count"], 1);
        assert_eq!(r.value().unwrap()["messages"][0]["from"], "agent");

        // Inbox vide = 200 (pas 404).
        let r = Routes::dispatch(&mut st, &Request::get("/v1/mailbox/personne/inbox"));
        assert_eq!(r.status, 200);
        assert_eq!(r.value().unwrap()["count"], 0);
    }

    #[test]
    fn openapi_decrit_toutes_les_routes_implementees() {
        let mut st = AppState::default();
        st.prompts_phase.insert("plan".into(), "p".into());
        let r = Routes::dispatch(&mut st, &Request::get("/v1/openapi.json"));
        let v = r.value().unwrap();
        let routes = v["routes"].as_array().unwrap();
        // 14 routes v1 + 6 routes v1.1. Ce nombre est une **garde** : ajouter
        // une route sans la déclarer ici (ou l'inverse) casse le test.
        assert_eq!(
            routes.len(),
            20,
            "20 routes HTTP : 14 en v1 + 6 en v1.1 ; la 15e de la spec est WS /ws, hors périmètre"
        );

        // Chaque route déclarée est **reconnue** par le routeur.
        for route in routes {
            let method = route["method"].as_str().unwrap();
            let path = route["path"]
                .as_str()
                .unwrap()
                .replace("{phase}", "plan")
                .replace("{role}", "lead")
                .replace("{name}", "x")
                .replace("{id}", "f1");
            assert!(
                Routes::is_known(method, &path),
                "route déclarée mais non routée : {method} {path}"
            );
        }
        // Et le routeur ne reconnaît pas n'importe quoi.
        assert!(!Routes::is_known("GET", "/v1/inconnu"));
        assert!(!Routes::is_known("DELETE", "/v1/status"));
        assert!(!Routes::is_known("GET", "/v2/status"));

        assert_eq!(v["rng"], "api/v1");
        assert!(v["out_of_scope"][0].as_str().unwrap().contains("WS"));
    }

    #[test]
    fn les_14_routes_repondent_sur_un_etat_seede() {
        // État complet : une usine, ses ports, un receipt, des prompts.
        let mut st = state_with(&[
            ("factory.minted", json!({"factory": "f1"})),
            ("radar.swept", json!({"sweep": 1})),
        ]);
        st.journal_path = Some("<test>".into());
        st.ports.insert("f1".into(), vec![7700, 7701]);
        st.receipts.insert("x".into(), json!({"grade": "Good"}));
        st.prompts_phase.insert("plan".into(), "p".into());
        st.prompts_role.insert("lead".into(), "l".into());

        let cases: [(&str, &str); 14] = [
            ("GET", "/v1/doctor"),
            ("GET", "/v1/factories"),
            ("POST", "/v1/factories"),
            ("GET", "/v1/factories/f1/ports"),
            ("POST", "/v1/factories/f1/ports/release"),
            ("GET", "/v1/prompts/plan"),
            ("GET", "/v1/prompts/roles/lead"),
            ("POST", "/v1/jury/run"),
            ("GET", "/v1/receipts/x"),
            ("POST", "/v1/verify"),
            ("POST", "/v1/mailbox/send"),
            ("GET", "/v1/mailbox/hmi/inbox"),
            ("GET", "/v1/status"),
            ("GET", "/v1/openapi.json"),
        ];
        for (method, path) in cases {
            let body = match path {
                "/v1/factories" => r#"{"id":"neuve","template":"TSF2","owner":"a"}"#,
                "/v1/mailbox/send" => r#"{"to":"hmi","body":{},"idempotencyKey":"k-x"}"#,
                "/v1/verify" => r#"{"proof":{"score":0.5}}"#,
                _ => "{}",
            };
            let req = if method == "GET" {
                Request::get(path)
            } else {
                Request::post(path, body)
            };
            let resp = Routes::dispatch(&mut st, &req);
            assert!(
                (200..300).contains(&resp.status),
                "{method} {path} → {} (attendu 2xx)",
                resp.status
            );
        }
    }

    #[test]
    fn status_serialise_et_met_ms() {
        let mut st = state_with(&[("task.done", json!({}))]);
        let r = Routes::dispatch(&mut st, &Request::get("/v1/status"));
        assert!(r.body["meta"]["ms"].is_u64());
        assert_eq!(r.body["meta"]["rng"], "api/v1");
        assert!(r.body["meta"]["ts"].as_str().unwrap().ends_with('Z'));
    }
}

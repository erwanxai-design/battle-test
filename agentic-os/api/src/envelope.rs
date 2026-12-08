//! **L'enveloppe unique** — le contrat de communication de l'API v1.
//!
//! Repris tel quel de `specs/metafactory-design/spec_api_systeme.md` §3 :
//!
//! ```jsonc
//! // 200
//! { "ok": true,  "value": { … }, "meta": { "rng": "api/v1", "ts": "…" } }
//! // 4xx/5xx
//! { "ok": false, "warning": { "code": "E_…", "message": "…", "fix": "commande exécutable" } }
//! ```
//!
//! Le `fix` exécutable vient du pattern `E_LEAD_MAILBOX_INVALID` (design_erreurs.md) :
//! une erreur qui ne dit pas **quoi taper** n'est pas une erreur utile.
//!
//! ## Pourquoi une enveloppe et pas du JSON nu
//!
//! 1. **Un seul parseur côté client** : `ok` d'abord, `value` ou `warning` ensuite.
//!    Pas d'ambiguïté entre « 404 ressource inconnue » et « 200 avec liste vide ».
//! 2. **Le code d'erreur est stable**, le message ne l'est pas : on test le code,
//!    on affiche le message.
//! 3. **`meta.rng`** identifie le schéma (`api/v1`), ce qui rend une réponse
//!    auto-descriptive et datable — condition du `N/N−1` (design_hygiene).
//!
//! ## Codes d'erreur
//!
//! Le corpus en définit une partie ([`spec_api_systeme.md`] §3 + `design_erreurs.md`
//! §4) ; [`ErrorCode`] en fixe la liste **fermée** pour v1 : ajouter un code est
//! un changement de schéma, donc une nouvelle version d'API.

use serde::{Deserialize, Serialize};

/// Rangement (namespace) du schéma de réponse.
pub const RNG: &str = "api/v1";

/// Code d'erreur stable. Liste **fermée** : un code inconnu est un bug, pas un cas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ErrorCode {
    /// 400 — requête malformée (JSON invalide, champ manquant).
    BadRequest,
    /// 401 — token absent/invalide (`X-Meta-Token`).
    Unauthorized,
    /// 403 — authentifié mais pas autorisé (niveau, extension off).
    Forbidden,
    /// 404 — ressource inconnue (jamais un `warning` silencieux).
    NotFound,
    /// 405 — méthode non autorisée sur cette route.
    MethodNotAllowed,
    /// 409 — conflit (claim, idempotenceKey réutilisée).
    Conflict,
    /// 422 — entrée invalide mais bien formée ; `fix` obligatoire.
    InvalidInput,
    /// 423 — état verrouillé (usine gelée, budget épuisé).
    Locked,
    /// 500 — bug interne.
    Internal,
    /// 503 — environnement indisponible (journal absent, capteur KO).
    Unavailable,
}

impl ErrorCode {
    /// Code texte `E_*` du corpus.
    pub fn as_str(self) -> &'static str {
        match self {
            ErrorCode::BadRequest => "E_BAD_REQUEST",
            ErrorCode::Unauthorized => "E_UNAUTHORIZED",
            ErrorCode::Forbidden => "E_FORBIDDEN",
            ErrorCode::NotFound => "E_NOT_FOUND",
            ErrorCode::MethodNotAllowed => "E_METHOD_NOT_ALLOWED",
            ErrorCode::Conflict => "E_CONFLICT",
            ErrorCode::InvalidInput => "E_INVALID_INPUT",
            ErrorCode::Locked => "E_LOCKED",
            ErrorCode::Internal => "E_INTERNAL",
            ErrorCode::Unavailable => "E_UNAVAILABLE",
        }
    }

    /// Statut HTTP associé (table de `design_erreurs.md` §4).
    pub fn status(self) -> u16 {
        match self {
            ErrorCode::BadRequest => 400,
            ErrorCode::Unauthorized => 401,
            ErrorCode::Forbidden => 403,
            ErrorCode::NotFound => 404,
            ErrorCode::MethodNotAllowed => 405,
            ErrorCode::Conflict => 409,
            ErrorCode::InvalidInput => 422,
            ErrorCode::Locked => 423,
            ErrorCode::Internal => 500,
            ErrorCode::Unavailable => 503,
        }
    }

    /// Reconnaît un code texte.
    #[allow(clippy::should_implement_trait)]
    pub fn parse(s: &str) -> Option<ErrorCode> {
        const ALL: [ErrorCode; 10] = [
            ErrorCode::BadRequest,
            ErrorCode::Unauthorized,
            ErrorCode::Forbidden,
            ErrorCode::NotFound,
            ErrorCode::MethodNotAllowed,
            ErrorCode::Conflict,
            ErrorCode::InvalidInput,
            ErrorCode::Locked,
            ErrorCode::Internal,
            ErrorCode::Unavailable,
        ];
        ALL.iter().copied().find(|c| c.as_str() == s)
    }
}

/// L'avertissement d'une réponse en échec.
///
/// `fix` est **obligatoire** et doit être une commande/copie exécutable :
/// c'est la partie de l'erreur qui fait gagner du temps à l'humain.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Warning {
    pub code: String,
    pub message: String,
    /// Commande exécutable, ou « aucun correctif automatique : … ».
    pub fix: String,
}

impl Warning {
    /// Construit un avertissement ; `fix` vide est remplacé par un texte
    /// explicite (on ne laisse jamais un champ obligatoire vide).
    pub fn new(code: ErrorCode, message: impl Into<String>, fix: impl Into<String>) -> Self {
        let fix = fix.into();
        Warning {
            code: code.as_str().into(),
            message: message.into(),
            fix: if fix.trim().is_empty() {
                "aucun correctif automatique : inspecter le journal (GET /v1/status)".into()
            } else {
                fix
            },
        }
    }
}

/// Métadonnées de toute réponse.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Meta {
    /// Namespace du schéma (`api/v1`).
    pub rng: String,
    /// Horodatage ISO-8601 UTC de la réponse.
    pub ts: String,
    /// Durée de traitement, en millisecondes (0 pour les erreurs de routage).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ms: Option<u64>,
}

impl Meta {
    pub fn now() -> Self {
        Meta { rng: RNG.into(), ts: trace::envelope::now_iso(), ms: None }
    }

    pub fn with_ms(mut self, ms: u64) -> Self {
        self.ms = Some(ms);
        self
    }
}

/// Réponse enveloppée : **exactement** `ok+value` ou `ok+warning`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(untagged)]
pub enum Envelope<T> {
    /// Succès : `{ ok: true, value, meta }`.
    Ok { ok: bool, value: T, meta: Meta },
    /// Échec : `{ ok: false, warning }`.
    Err { ok: bool, warning: Warning },
}

impl<T> Envelope<T> {
    /// Réponse de succès.
    pub fn ok(value: T) -> Self {
        Envelope::Ok { ok: true, value, meta: Meta::now() }
    }

    /// Réponse de succès avec durée mesurée.
    pub fn ok_ms(value: T, ms: u64) -> Self {
        Envelope::Ok { ok: true, value, meta: Meta::now().with_ms(ms) }
    }

    /// Réponse d'échec.
    pub fn err(code: ErrorCode, message: impl Into<String>, fix: impl Into<String>) -> Self {
        Envelope::Err { ok: false, warning: Warning::new(code, message, fix) }
    }

    pub fn is_ok(&self) -> bool {
        matches!(self, Envelope::Ok { .. })
    }
}

impl<T: Serialize> Envelope<T> {
    /// Sérialise en JSON (l'`ok` est un littéral : jamais déduit).
    pub fn to_json(&self) -> serde_json::Value {
        serde_json::to_value(self).expect("enveloppe sérialisable")
    }
}

/// Réponse telle que la sérialise le serveur (statut HTTP + corps).
#[derive(Debug, Clone, PartialEq)]
pub struct Response {
    pub status: u16,
    pub body: serde_json::Value,
}

impl Response {
    /// `200` avec `value`.
    pub fn ok<T: Serialize>(value: T) -> Self {
        let env: Envelope<T> = Envelope::ok(value);
        Response { status: 200, body: env.to_json() }
    }

    /// `200` avec `value` et durée.
    pub fn ok_ms<T: Serialize>(value: T, ms: u64) -> Self {
        let env: Envelope<T> = Envelope::ok_ms(value, ms);
        Response { status: 200, body: env.to_json() }
    }

    /// Erreur enveloppée : le statut HTTP **correspond** au code.
    pub fn err(code: ErrorCode, message: impl Into<String>, fix: impl Into<String>) -> Self {
        let env: Envelope<()> = Envelope::err(code, message, fix);
        Response { status: code.status(), body: env.to_json() }
    }

    pub fn is_ok(&self) -> bool {
        self.body.get("ok").and_then(|v| v.as_bool()) == Some(true)
    }

    /// Code d'erreur éventuel (utile aux tests et au client).
    pub fn error_code(&self) -> Option<ErrorCode> {
        self.body
            .get("warning")
            .and_then(|w| w.get("code"))
            .and_then(|c| c.as_str())
            .and_then(ErrorCode::parse)
    }

    /// Partie `value` (None si erreur).
    pub fn value(&self) -> Option<&serde_json::Value> {
        self.body.get("value")
    }

    /// Rend le corps JSON compact (une ligne, pour le socket).
    pub fn render(&self) -> String {
        format!(
            "HTTP/1.1 {} {}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            self.status,
            reason(self.status),
            self.body.to_string().len(),
            self.body
        )
    }
}

/// Raison HTTP standard (les seuls statuts que cette API émet).
pub fn reason(status: u16) -> &'static str {
    match status {
        200 => "OK",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        409 => "Conflict",
        422 => "Unprocessable Entity",
        423 => "Locked",
        500 => "Internal Server Error",
        503 => "Service Unavailable",
        _ => "Unknown",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn succes_a_la_forme_du_corpus() {
        let r = Response::ok(serde_json::json!({"hello": "world"}));
        assert_eq!(r.status, 200);
        assert_eq!(r.body["ok"], true);
        assert_eq!(r.body["value"]["hello"], "world");
        assert_eq!(r.body["meta"]["rng"], "api/v1");
        assert!(r.body["warning"].is_null());
        assert!(r.error_code().is_none());
    }

    #[test]
    fn echec_a_la_forme_du_corpus() {
        let r = Response::err(ErrorCode::NotFound, "usine inconnue", "GET /v1/factories");
        assert_eq!(r.status, 404);
        assert_eq!(r.body["ok"], false);
        assert_eq!(r.body["warning"]["code"], "E_NOT_FOUND");
        assert_eq!(r.body["warning"]["message"], "usine inconnue");
        assert_eq!(r.body["warning"]["fix"], "GET /v1/factories");
        assert!(r.body["value"].is_null());
        assert_eq!(r.error_code(), Some(ErrorCode::NotFound));
    }

    #[test]
    fn fix_vide_devient_explicite() {
        let w = Warning::new(ErrorCode::Internal, "panne", "");
        assert!(w.fix.contains("aucun correctif"));
        assert!(!w.fix.trim().is_empty());
    }

    #[test]
    fn statuts_http_conformes_a_la_table() {
        use ErrorCode::*;
        let table = [
            (BadRequest, 400),
            (Unauthorized, 401),
            (Forbidden, 403),
            (NotFound, 404),
            (MethodNotAllowed, 405),
            (Conflict, 409),
            (InvalidInput, 422),
            (Locked, 423),
            (Internal, 500),
            (Unavailable, 503),
        ];
        for (code, status) in table {
            assert_eq!(code.status(), status, "{code:?}");
            assert_eq!(ErrorCode::parse(code.as_str()), Some(code));
            assert_eq!(reason(status) != "Unknown", true, "raison manquante pour {status}");
        }
    }

    #[test]
    fn tous_les_codes_sont_uniques_et_prefixed() {
        use ErrorCode::*;
        let all = [
            BadRequest,
            Unauthorized,
            Forbidden,
            NotFound,
            MethodNotAllowed,
            Conflict,
            InvalidInput,
            Locked,
            Internal,
            Unavailable,
        ];
        let mut names: Vec<&str> = all.iter().map(|c| c.as_str()).collect();
        names.sort_unstable();
        let n = names.len();
        names.dedup();
        assert_eq!(names.len(), n, "codes dupliqués");
        assert!(all.iter().all(|c| c.as_str().starts_with("E_")));
        assert_eq!(ErrorCode::parse("E_N_IMPORTE_QUOI"), None);
    }

    #[test]
    fn rendu_http_a_un_entete_correct() {
        let r = Response::ok(serde_json::json!({"a": 1}));
        let raw = r.render();
        assert!(raw.starts_with("HTTP/1.1 200 OK\r\n"));
        assert!(raw.contains("Content-Type: application/json"));
        let body_len = r.body.to_string().len();
        assert!(raw.contains(&format!("Content-Length: {body_len}")));
        assert!(raw.ends_with(&r.body.to_string()));
    }

    #[test]
    fn meta_porte_l_horodatage_et_la_duree() {
        let r = Response::ok_ms(serde_json::json!([]), 12);
        assert_eq!(r.body["meta"]["ms"], 12);
        assert!(r.body["meta"]["ts"].as_str().unwrap().ends_with('Z'));
    }

    #[test]
    fn serialisation_ok_est_bool_litteral() {
        let r = Response::ok(42);
        let s = serde_json::to_string(&r.body).unwrap();
        assert!(s.contains("\"ok\":true"), "{s}");
    }
}

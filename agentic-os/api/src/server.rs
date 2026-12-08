//! **Serveur HTTP sans dépendance** : un `TcpListener` et un parseur de
//! requêtes de 200 lignes.
//!
//! ## Pourquoi pas `axum`/`hyper` ?
//!
//! La Phase 4 livrée (`telemetry`, PR #7) a cassé `main` parce qu'un crate
//! ajouté au workspace n'était pas compilé avant merge. Ici, la priorité est
//! **la CI déterministe** : zéro dépendance réseau = rien à télécharger, rien
//! à faire évoluer, et le serveur est testable sur `127.0.0.1:0` (port
//! éphémère) en quelques millisecondes.
//!
//! ## Ce que ce serveur fait
//!
//! - HTTP/1.1, une requête par connexion (`Connection: close`) ;
//! - `GET`/`POST`, en-têtes insensibles à la casse, corps JSON ;
//! - `Content-Length` obligatoire pour un corps (pas de chunked) ;
//! - limite de taille (1 Mio) et de durée (5 s) : un client lent ne bloque pas
//!   le serveur indéfiniment ;
//! - **thread par connexion** — suffisant pour une HMI privée sur `127.0.0.1`.
//!
//! ## Ce qu'il ne fait pas
//!
//! TLS, HTTP/2, keep-alive, chunked, WebSocket. La route 14 (`WS /ws`) est
//! hors périmètre (voir README). L'API est **privée** : elle doit être liée à
//! `127.0.0.1` (défaut), jamais à `0.0.0.0` — c'est la règle `hmi_private` du
//! corpus (`spec_api_systeme.md` : « HMI privée, **jamais** sur le bind LAN »).

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::envelope::{ErrorCode, Response};
use crate::routes::{AppState, Request, Routes};

/// Limite de taille d'une requête (en-têtes + corps).
pub const MAX_REQUEST_BYTES: usize = 1024 * 1024;

/// Délai maximal de lecture d'une requête (anti slowloris).
pub const READ_TIMEOUT: Duration = Duration::from_secs(5);

/// Erreur de parsing HTTP.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseError {
    /// Requête vide (connexion ouverte puis fermée).
    Empty,
    /// Ligne de requête illisible (`GET /v1/status HTTP/1.1` attendu).
    BadRequestLine(String),
    /// Méthode non supportée par ce serveur.
    UnsupportedMethod(String),
    /// En-tête sans `:`.
    BadHeader(String),
    /// `Content-Length` absent ou invalide alors qu'un corps est attendu.
    BadContentLength(String),
    /// Requête plus grosse que [`MAX_REQUEST_BYTES`].
    TooLarge(usize),
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ParseError::Empty => write!(f, "requête vide"),
            ParseError::BadRequestLine(l) => write!(f, "ligne de requête invalide : {l:?}"),
            ParseError::UnsupportedMethod(m) => write!(f, "méthode non supportée : {m}"),
            ParseError::BadHeader(h) => write!(f, "en-tête invalide : {h:?}"),
            ParseError::BadContentLength(v) => write!(f, "Content-Length invalide : {v:?}"),
            ParseError::TooLarge(n) => write!(f, "requête trop grosse : {n} octets"),
        }
    }
}

impl ParseError {
    /// Réponse à renvoyer pour cette erreur (jamais une connexion muette).
    pub fn to_response(&self) -> Response {
        match self {
            ParseError::Empty => Response::err(
                ErrorCode::BadRequest,
                "requête vide",
                "envoyer une requête HTTP/1.1 avec un chemin (/v1/status)",
            ),
            ParseError::BadRequestLine(_) | ParseError::BadHeader(_) => Response::err(
                ErrorCode::BadRequest,
                self.to_string(),
                "format attendu : GET /v1/status HTTP/1.1",
            ),
            ParseError::UnsupportedMethod(m) => Response::err(
                ErrorCode::MethodNotAllowed,
                format!("méthode non supportée : {m}"),
                "utiliser GET ou POST",
            ),
            ParseError::BadContentLength(_) => Response::err(
                ErrorCode::BadRequest,
                self.to_string(),
                "fournir Content-Length: <n> avec un corps JSON",
            ),
            ParseError::TooLarge(_) => Response::err(
                ErrorCode::BadRequest,
                self.to_string(),
                "réduire le corps (limite 1 Mio) — envoyer une trace par lot",
            ),
        }
    }
}

/// Parse un flux d'octets déjà lu en [`Request`].
///
/// Fonction **pure** (aucun socket) : c'est elle que testent les tests de
/// parsing ; [`serve_once`] ne fait que l'appeler sur des octets lus.
pub fn parse_http(raw: &[u8]) -> Result<Request, ParseError> {
    if raw.is_empty() {
        return Err(ParseError::Empty);
    }
    if raw.len() > MAX_REQUEST_BYTES {
        return Err(ParseError::TooLarge(raw.len()));
    }
    // Les en-têtes HTTP sont de l'ASCII ; un octet non-UTF8 dans la ligne de
    // requête est une erreur de client, pas une panique.
    let text = String::from_utf8_lossy(raw);
    let mut sections = text.splitn(2, "\r\n\r\n");
    let head = sections.next().unwrap_or("");
    let body_text = sections.next().unwrap_or("");

    let mut lines = head.split("\r\n");
    let request_line = lines.next().ok_or_else(|| ParseError::BadRequestLine(String::new()))?;
    let mut parts = request_line.split_whitespace();
    let method = parts
        .next()
        .ok_or_else(|| ParseError::BadRequestLine(request_line.into()))?
        .to_ascii_uppercase();
    let target = parts
        .next()
        .ok_or_else(|| ParseError::BadRequestLine(request_line.into()))?;
    // La version (`HTTP/1.1`) est tolérée absente : un client minimal n'a pas
    // toujours cette rigueur, et on ne veut pas le punir pour ça.
    if !matches!(method.as_str(), "GET" | "POST") {
        return Err(ParseError::UnsupportedMethod(method));
    }

    let mut headers: BTreeMap<String, String> = BTreeMap::new();
    for line in lines {
        if line.is_empty() {
            continue;
        }
        let (name, value) = line
            .split_once(':')
            .ok_or_else(|| ParseError::BadHeader(line.to_string()))?;
        headers.insert(name.trim().to_ascii_lowercase(), value.trim().to_string());
    }

    // Content-Length : obligatoire pour un corps. On lit **exactement** ce
    // nombre d'octets, pas plus (le reste serait de la requête suivante, non
    // supportée : Connection: close).
    let body = match headers.get("content-length") {
        Some(v) => {
            let n: usize = v
                .parse()
                .map_err(|_| ParseError::BadContentLength(v.clone()))?;
            if n > MAX_REQUEST_BYTES {
                return Err(ParseError::TooLarge(n));
            }
            body_text.as_bytes().iter().take(n).copied().collect()
        }
        None => Vec::new(),
    };

    // Séparation chemin / query.
    let (path, query) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), parse_query(q)),
        None => (target.to_string(), BTreeMap::new()),
    };

    Ok(Request { method, path, query, headers, body })
}

/// `a=1&b=2` → map (décode `%20`/`+` : les noms de projets peuvent contenir
/// des espaces).
pub fn parse_query(raw: &str) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        out.insert(percent_decode(k), percent_decode(v));
    }
    out
}

/// Décodage `%XX` et `+` → espace (sans dépendance).
fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out: Vec<u8> = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        match bytes[i] {
            b'+' => {
                out.push(b' ');
                i += 1;
            }
            b'%' if i + 2 < bytes.len() => {
                let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
                match u8::from_str_radix(hex, 16) {
                    Ok(b) => {
                        out.push(b);
                        i += 3;
                    }
                    Err(_) => {
                        out.push(b'%');
                        i += 1;
                    }
                }
            }
            b => {
                out.push(b);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Lit une requête complète depuis un flux (en-têtes puis corps).
///
/// Rend les octets bruts ; le parsing est fait par [`parse_http`] (testable).
pub fn read_request(stream: &mut TcpStream) -> std::io::Result<Vec<u8>> {
    stream.set_read_timeout(Some(READ_TIMEOUT))?;
    let mut buf = Vec::new();
    let mut chunk = [0u8; 4096];
    loop {
        let n = stream.read(&mut chunk)?;
        if n == 0 {
            break;
        }
        buf.extend_from_slice(&chunk[..n]);
        if buf.len() > MAX_REQUEST_BYTES {
            break;
        }
        if let Some(header_end) = find_subslice(&buf, b"\r\n\r\n") {
            let head = String::from_utf8_lossy(&buf[..header_end]);
            let want = head
                .lines()
                .find_map(|l| {
                    let (k, v) = l.split_once(':')?;
                    if k.trim().eq_ignore_ascii_case("content-length") {
                        v.trim().parse::<usize>().ok()
                    } else {
                        None
                    }
                })
                .unwrap_or(0);
            let have = buf.len() - (header_end + 4);
            if have >= want {
                break;
            }
        }
    }
    Ok(buf)
}

/// Trouve la première occurrence de `needle` dans `haystack`.
fn find_subslice(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Sert **une** requête sur un flux déjà accepté (une réponse, puis fermeture).
pub fn serve_once(stream: &mut TcpStream, state: &Arc<Mutex<AppState>>) -> std::io::Result<Response> {
    let raw_bytes = read_request(stream)?;
    // Un état empoisonné (panique dans un handler) est traité comme une
    // indisponibilité : on répond, on ne laisse pas le client sans réponse.
    let response = match parse_http(&raw_bytes) {
        Ok(req) => match state.lock() {
            Ok(mut guard) => Routes::dispatch(&mut guard, &req),
            Err(_) => Response::err(
                ErrorCode::Unavailable,
                "état de l'API verrouillé (incident précédent)",
                "redémarrer meta-api puis GET /v1/doctor",
            ),
        },
        Err(err) => err.to_response(),
    };
    let _ = stream.write_all(response.render().as_bytes());
    let _ = stream.flush();
    Ok(response)
}

/// Serveur lié. Le `Drop` ferme le socket : un test peut démarrer puis arrêter
/// une instance sans fuite de port.
pub struct Server {
    listener: TcpListener,
    pub addr: std::net::SocketAddr,
    state: Arc<Mutex<AppState>>,
}

impl Server {
    /// Lie `addr` (`127.0.0.1:0` = port éphémère).
    pub fn bind(addr: &str, state: AppState) -> std::io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let local = listener.local_addr()?;
        Ok(Server { listener, addr: local, state: Arc::new(Mutex::new(state)) })
    }

    /// Référence partagée à l'état (pour injecter des données en test).
    pub fn state(&self) -> Arc<Mutex<AppState>> {
        Arc::clone(&self.state)
    }

    /// Accepte une connexion, la sert, rend la réponse.
    ///
    /// Utilisée par [`Server::run`] (boucle) et par les tests (un appel).
    pub fn accept_one(&self) -> std::io::Result<Response> {
        let (mut stream, _peer) = self.listener.accept()?;
        serve_once(&mut stream, &self.state)
    }

    /// Boucle de service : bloquante, un thread par connexion.
    ///
    /// Ne rend jamais la main (sauf erreur d'accept) : c'est le mode démon.
    pub fn run(&self) -> std::io::Result<()> {
        for incoming in self.listener.incoming() {
            match incoming {
                Ok(mut stream) => {
                    let state = Arc::clone(&self.state);
                    std::thread::spawn(move || {
                        let _ = serve_once(&mut stream, &state);
                    });
                }
                // Un client qui casse la connexion ne tue pas le serveur.
                Err(_) => continue,
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_get_simple() {
        let input = b"GET /v1/status HTTP/1.1\r\nHost: localhost\r\n\r\n";
        let req = parse_http(input).unwrap();
        assert_eq!(req.method, "GET");
        assert_eq!(req.path, "/v1/status");
        assert!(req.body.is_empty());
        assert_eq!(req.headers.get("host").map(String::as_str), Some("localhost"));
    }

    #[test]
    fn parse_post_avec_corps_et_query() {
        let input = b"POST /v1/jury/run?threshold=0.4&x=a+b HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}";
        let req = parse_http(input).unwrap();
        assert_eq!(req.method, "POST");
        assert_eq!(req.path, "/v1/jury/run");
        assert_eq!(req.param("threshold"), Some("0.4"));
        assert_eq!(req.param("x"), Some("a b"));
        assert_eq!(req.body, b"{}");
    }

    #[test]
    fn methodes_non_supportees_rejetees() {
        let input = b"PUT /v1/status HTTP/1.1\r\n\r\n";
        assert_eq!(parse_http(input), Err(ParseError::UnsupportedMethod("PUT".into())));
        assert_eq!(parse_http(b""), Err(ParseError::Empty));
    }

    #[test]
    fn requete_malformee() {
        assert!(matches!(parse_http(b"GARBAGE\r\n\r\n"), Err(ParseError::BadRequestLine(_))));
        assert!(parse_http(b"GET /v1/status HTTP/1.1\r\nPasDeDeuxPoints\r\n\r\n").is_err());
        assert!(matches!(
            parse_http(b"POST /v1/verify HTTP/1.1\r\nContent-Length: abc\r\n\r\n"),
            Err(ParseError::BadContentLength(_))
        ));
    }

    #[test]
    fn content_length_tronque_le_corps() {
        // Deux objets collés : on ne garde que le premier (Content-Length).
        let input = b"POST /v1/verify HTTP/1.1\r\nContent-Length: 2\r\n\r\n{}GARBAGE";
        let req = parse_http(input).unwrap();
        assert_eq!(req.body, b"{}");
    }

    #[test]
    fn version_http_facultative() {
        // Un client minimal qui écrit juste "GET /v1/status" est accepté.
        let req = parse_http(b"GET /v1/status\r\n\r\n").unwrap();
        assert_eq!(req.path, "/v1/status");
    }

    #[test]
    fn percent_decoding() {
        let q = parse_query("id=mon%20projet&b=1&c");
        assert_eq!(q.get("id").map(String::as_str), Some("mon projet"));
        assert_eq!(q.get("b").map(String::as_str), Some("1"));
        assert_eq!(q.get("c").map(String::as_str), Some(""));
        // Séquences invalides : pas de panique, on garde le texte.
        assert_eq!(parse_query("x=%zz").get("x").map(String::as_str), Some("%zz"));
    }

    #[test]
    fn serveur_loopback_de_bout_en_bout() {
        use std::io::Write as _;
        // Port éphémère : deux tests ne se marchent pas dessus.
        let mut state = AppState::default();
        state.prompts_phase.insert("plan".into(), "p".into());
        let server = Server::bind("127.0.0.1:0", state).unwrap();
        let addr = server.addr;
        assert!(addr.port() > 0);

        // Client minimal dans un thread (le serveur sert une requête).
        let handle = std::thread::spawn(move || {
            let mut s = TcpStream::connect(addr).unwrap();
            s.write_all(b"GET /v1/openapi.json HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut out = String::new();
            s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
            s.read_to_string(&mut out).unwrap();
            out
        });
        let response = server.accept_one().unwrap();
        let wire = handle.join().unwrap();

        assert_eq!(response.status, 200);
        assert!(wire.starts_with("HTTP/1.1 200 OK"));
        assert!(wire.contains("\"rng\":\"api/v1\""));
        assert!(wire.contains("\"openapi\":\"3.1.0\""));
    }

    #[test]
    fn erreur_de_parsing_recoit_une_reponse_http() {
        use std::io::Write as _;
        let server = Server::bind("127.0.0.1:0", AppState::default()).unwrap();
        let addr = server.addr;
        let handle = std::thread::spawn(move || {
            let mut s = TcpStream::connect(addr).unwrap();
            s.write_all(b"BIDON\r\n\r\n").unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        });
        let _ = server.accept_one().unwrap();
        let wire = handle.join().unwrap();
        assert!(wire.starts_with("HTTP/1.1 400"), "{wire}");
        assert!(wire.contains("E_BAD_REQUEST"));
    }

    #[test]
    fn auth_sur_le_vrai_socket() {
        use std::io::Write as _;
        let mut state = AppState::default();
        state.token = Some("tok".into());
        let server = Server::bind("127.0.0.1:0", state).unwrap();
        let addr = server.addr;
        let handle = std::thread::spawn(move || {
            let mut s = TcpStream::connect(addr).unwrap();
            s.write_all(b"GET /v1/status HTTP/1.1\r\nHost: x\r\n\r\n").unwrap();
            let mut out = String::new();
            s.read_to_string(&mut out).unwrap();
            out
        });
        let response = server.accept_one().unwrap();
        let _ = handle.join().unwrap();
        assert_eq!(response.status, 401);
    }

    #[test]
    fn limite_de_taille() {
        let big = vec![b'a'; MAX_REQUEST_BYTES + 1];
        assert!(matches!(parse_http(&big), Err(ParseError::TooLarge(_))));
    }

    #[test]
    fn etat_partage_entre_connexions() {
        // Le serveur modifie l'état (mint) et la connexion suivante le voit.
        let server = Server::bind("127.0.0.1:0", AppState::default()).unwrap();
        let state = server.state();
        {
            let mut guard = state.lock().unwrap();
            let req = Request::post(
                "/v1/factories",
                r#"{"id":"persist","template":"TSF3","owner":"a"}"#,
            );
            let r = Routes::dispatch(&mut guard, &req);
            assert_eq!(r.status, 200);
        }
        let guard = state.lock().unwrap();
        assert!(guard.entries.iter().any(|e| e.event == "factory.minted"));
    }
}

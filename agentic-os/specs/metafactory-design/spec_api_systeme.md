# Spec — API du système + découpage **MCP**
### *Une surface, trois visages : CLI · HTTP/WS · outils MCP — sur la même enveloppe*

**STATUT : DESIGN SEULE** — aucun build (consigne user) ; §6 = file de build
**préparatoire**, rien de ce document ne sera exécuté tant que le veto build est actif.

**Base de vérité** : surface réelle inventoriée dans `bin/meta` (doctor|up|attach|mint|ports),
`bin/*.mjs`, `factory/runtime/ports.json`, `envelopes/protocol.ts` (WS /ws déjà présent),
`meta.toml`. **Manifeste machine** : `engines/kernel/mcp/tools.manifest.json`.

---

## §0 — Principes (non négociables)

1. **Une surface, trois visages** : la CLI, l'API HTTP/WS et les outils MCP appellent le
   **même noyau** (Python). Un MCP = **projection** de l'API, jamais une deuxième logique.
2. **Même enveloppe partout** : `envelopes/protocol.ts` (héritage swf) étendue — voir §4.
   Un outil MCP renvoie le **même JSON** que la route équivalente.
3. **Fail-closed** (règle agentmbx) : entrée invalide → erreur structurée, jamais
   d'exception brute ; sortie = `{ok:true,value} | {ok:false,warning}`.
4. **P-1** : zéro dépendance imposée — l'API tourne avec `python3` seul (stdlib
   `http.server`/`asyncio`), Node reste optionnel (HMI coque).
5. **P-3** : aucun chemin absolu ; tout est relatif au kit ou à `--root`/`META_ROOT`.
6. **Ports** : toute écoute passe par `tools/allocate_ports.py` + `factory/runtime/ports.json`
   (plage 7700–7999, `hmi_private` 127.0.0.1 / `product_public` LAN) — **jamais** de port codé en dur.
7. **Auth v1 = LAN de confiance** (bind + mode), token simple en header pour MCP local ;
   le durcissement (signatures, i2i) = passe P2P Iron suivante (§5 de l'arbre hôte).

## §1 — Surface existante (point de départ honnête)

| Face | État | Détail |
|---|---|---|
| `bin/meta` (sh) | ✅ live | `doctor · up · attach · mint · ports · help` — `up`/`attach` = **stubs** (annoncent l'implémentation) |
| `bin/*.mjs` | ✅ live | doctor · mint (`--template --port --modules`) · supervise · init · integrations · login · verify · typecheck · clean · record-openrouter-models · smoke ×2 |
| Config | ✅ | `meta.toml` : `[hmi] host/port`, `[adapters.hosts] active` |
| Ports | ✅ | registre + test-bind + `--release`, `mode:lan` |
| Wire WS | ✅ (fichier) | `envelopes/protocol.ts` : `/ws`, `RpcErrorCode`, `SubmitWireContent` — **serveur non monté** |
| HTTP API | ❌ | **à bâtir** (cette spec) |
| MCP | ❌ | **à bâtir** (manifeste ci-joint) |

## §2 — Modèle de ressources (le vocabulaire de l'API)

| Ressource | Clé | État source | Lecture | Écriture |
|---|---|---|---|---|
| `factory` | id (`usine-alpha`) | `meta.toml` + `ports.json` | GET | mint (bin/mint) |
| `session` | uuid | `trace/` (P-5) | GET list | POST start/claim/done |
| `task` | `T####` | SQLite `trace.db` (futur) ou JSONL | GET · GET next | POST claim · POST done (DoD) |
| `receipt` | fichier | `factory/runtime/**/…receipt.json` | GET | POST (jury, best_of_n, verify) |
| `trial` | `trials/<date>/trial-0N` | arbre (cahier best-of-N) | GET list | POST create |
| `juror verdict` | — | `best_of_n.jury.json` | GET | POST run (jury.py) |
| `mailbox` | MBX_NAME | `factories/mailbox/` (L2) | GET inbox | POST send (idempotencyKey) |
| `board` | lane | L2 overseer (futur) | GET | — |
| `prompt` | phase | `engines/kernel/adw/*.md` + roles/ | GET | — |
| `adapter/host` | id | `meta.toml [adapters.hosts]` + `adapters/hosts/` | GET | POST attach |
| `model` | id | `adapters/models/` (openrouter-catalog…) | GET | POST login/record |
| `doctor` | — | `bin/doctor.mjs` + checks bin/meta | GET | — |

## §3 — API HTTP/WS (v1)

**Base** : `http://{hmi_bind}:{hmi_private}` (registre ports, défaut 7700) — HMI privée,
**jamais** sur le bind LAN. Le `product_public` (7701) sert aux routes « produit » (ce que
les autres usines appellent) quand elles existent ; v1 : tout sur hmi_private.

**Format** : JSON. Réponse **enveloppe unique** :

```jsonc
// 200
{ "ok": true,  "value": { … }, "meta": { "rng": "api/v1", "ts": "…" } }
// 4xx/5xx
{ "ok": false, "warning": { "code": "E_…", "message": "…", "fix": "commande exécutable" } }
```
(le `fix` exécutable vient du pattern cleo `E_LEAD_MAILBOX_INVALID`)

| # | Méthode + route | Rôle | Backs (existant) |
|---|---|---|---|
| 1 | `GET /v1/doctor` | santé système (checks + runtimes) | `bin/doctor.mjs`, checks `bin/meta` |
| 2 | `GET /v1/factories` | liste usines + ports | `factory/runtime/ports.json` |
| 3 | `POST /v1/factories` | mint usine (`--template --port --modules`) | `bin/mint.mjs` |
| 4 | `GET /v1/factories/{id}/ports` | détail ports + bind | `tools/allocate_ports.py` |
| 5 | `POST /v1/factories/{id}/ports/release` | libérer | idem (`--release`) |
| 6 | `GET /v1/prompts/{phase}` | prompt adw phase | `engines/kernel/adw/` |
| 7 | `GET /v1/prompts/roles/{role}` | prompt rôle | `.agent/roles/` |
| 8 | `POST /v1/jury/run` | délibération (matrice → décision + receipt) | **`jury.py`** |
| 9 | `GET /v1/receipts/{name}` | lire un receipt | `factory/runtime/**` |
| 10 | `POST /v1/verify` | run `bin/verify.mjs` (proof) | `bin/verify.mjs` |
| 11 | `POST /v1/mailbox/send` | envoyer (idempotencyKey **requis**) | spec `kernel/mailbox/` |
| 12 | `GET /v1/mailbox/{name}/inbox` | inbox | idem |
| 13 | `GET /v1/status` | vue usine : sessions/tasks/boards (agrégat) | trace/ + registres |
| 14 | `WS /ws` | chat/submit temps réel (HMI) | **`envelopes/protocol.ts`** (existant) |
| 15 | `GET /v1/openapi.json` | le contrat lui-même | généré depuis ce tableau |

**Routes v1.1 — ✅ livrées (crate `api`, 20 routes)** : `GET /v1/decisions`
(team_ask §4) · `POST /v1/factories/{id}/{pause,resume,retire}` + `GET …/state`
(cycle_usines) · `GET /v1/config/effective` (config §2) — **les 6 sont implémentées
et testées**. Restent : `GET /v1/status` enrichi (6 compteurs C8 + coût + niveau — A6)
et le manifeste MCP, qui gagnera les tools correspondants.

Note d'implémentation sur `retire` : la route distingue **423** (`Htl` : un humain
peut autoriser, un Ask est enregistré au ledger) de **403** (`Deny` aux niveaux
A0/A1 : action interdite, aucun Ask). `design_cycle_usines.md` impose « toujours
HTL », donc `retire` n'est jamais accordé en autonomie — mais un appelant doit
savoir *pourquoi* il est refusé.

**Erreurs** : `RpcErrorCode` étendu (`extension-off | read-only` + `E_*` de la table) ;
404 = ressource inconnue (pas un warning) ; 409 = conflit claim (SAT) ; 422 = entrée
invalide avec `fix`. **Mapping complet (étendu)** : voir `design_erreurs.md` §4
(401/403 tokens & niveau · 503 env · 423 état · exit 70 bug) — ce tableau en est
l'extrait v1.

## §4 — Contrat d'enveloppe unifié

Deux lignes d'héritage à fusionner :

```ts
// protocol.ts (existant) : chat/WS
SubmitWireContent = string | ChatSubmitPayload | UserSubmitPart[]
// mailbox (spec) : kind, replyTo, idempotencyKey
// → famille unique :
Envelope = {
  id: string;            // uuid
  source: string;        // qui émet (CLI|MCP|WS|usine)
  event: string;         // ex: jury.run, mailbox.send, chat.submit
  payload: object;       // forme dépend de event (schemas/ par event)
  idempotencyKey?: string;  // obligatoire sur toute écriture (POST)
  ts: string;
}
```
**Règle** : toute **écriture** porte `idempotencyKey` (retry-safe, cf. mailbox) ; toute
**lecture** ne peut pas en avoir. Les schemas vivent à côté du code :
`schemas/<event>.json` (futur), le manifeste MCP y référence les tools.

## §5 — Découpage **MCP** (projection locale d'abord)

**Transport v1 = stdio** (local, `bin/meta mcp serve …`) ; HTTP/SSE = v2 (mêmes tools).
**4 serveurs** alignés sur les 4 zones du kit — jamais de logique dedans, uniquement
appels noyau + enveloppe :

| Serveur MCP | Zone | Tools (résumé) → route API |
|---||---|
| **`meta-core`** | pilotage | `doctor` · `status` · `factories_list` · `ports` → routes 1,13,2,4 |
| **`meta-build`** | factory | `mint` · `verify` · `integrations` → 3,10 + bin/integrations.mjs |
| **`meta-run`** | exécution | `prompt_get` · `jury_run` · `receipt_get` · `trial_list` → 6,7,8,9 |
| **`meta-mail`** | L2 régie | `mailbox_send` · `mailbox_inbox` → 11,12 |

Manifeste complet (noms, args, modes lecture/écriture, fail) :
**`engines/kernel/mcp/tools.manifest.json`** — 14 tools (9 read · 5 write), 1 par route principale.

**Règles MCP :**
1. Tool = fonction **nom `meta_<zone>_<verbe>`** (préfixe explicite dans n'importe quel client).
2. **Read-only par défaut** : un tool d'écriture exige `idempotencyKey` dans ses args
   (le client MCP le génère ; refus sinon = fail-closed).
3. Sortie = **toujours** l'enveloppe §4 (le client MCP affiche `value` ou `warning.fix`).
4. **Jamais** de chemin absolu en tool : `--root` implicite = kit détecté (env `META_ROOT`,
   sinon détection par `bin/meta` lui-même).
5. Auth : `META_API_TOKEN` comparé en temps constant au token émis par `bin/meta up`
   (header `X-Meta-Token` sur HTTP ; env sur stdio).
6. **MCP ≠ API publique** : v1 est locale (stdio + bind 127.0.0.1) ; l'exposition LAN =
   P2P Iron (mailbox + signatures), pas avant.

## §6 — Ordre de build (prépare-build) + DoD

1. **Noyau Python** `engines/kernel/api/core.py` : enveloppe, erreurs `E_*`+`fix`, lecture
   registres (ports, meta.toml) — *test : enveloppes valides + fail-closed exit/HTTP 422.*
2. **Routes 1,2,4,9,13** (lectures pures) `api/http.py` — stdlib seule — *test : curl 5
   routes sur port registre.*
3. **Écritures 3,5,8,10** (mint/ports/jury/verify) — *test : idempotencyKey manquant = 422.*
4. **`WS /ws`** : monter un vrai serveur sur `protocol.ts` (Node optionnel) ou bridge
   python→mjs — *test : submit arrive en trace.*
5. **MCP `meta-core` + `meta-run`** (stdio) — *test : client MCP de référence (ou
   `echo` JSON-RPC) appelle doctor + jury_run.*
6. **MCP `meta-build` + `meta-mail`** + routes 11,12 (mailbox L2 réel) — *test : send ×2
   même clé = 1 livraison.*
7. `bin/meta up` passe de stub à serveur (spawn http + token) ; `attach` = projections
   adapters/hosts.

**DoD** : `bin/meta doctor` vert · tout POST sans clé = 422 · tout outil MCP rappelle une
route (grep dans les logs) · aucun port hors registre · un client externe peut tout faire
en stdio local sans Node.

## §7 — Non-goals (v1)

Pas d'auth cloud/multi-tenant · pas d'exposition LAN avant P2P Iron · pas de GraphQL ·
pas de SDK par langage (l'API JSON suffit) · pas de réécriture des `.mjs` (ils restent la
brique d'exécution, l'API les appelle) · pas de base SQL obligatoire (JSONL/registres
d'abord, SQLite = P-5 optionnel).

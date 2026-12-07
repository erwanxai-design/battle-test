# Spec — System API + cutting **MCP**
### *One surface, three faces: CLI · HTTP/WS · MCP tools — on the same envelope*

**STATUT : DESIGN SEULE** — aucun build (consigne user) ; §6 = file de build
**preparatory**, none of this document will be implemented while the veto build is active.

**Truth base**: real area inventoried in `bin/meta` (doctors)
`bin/*.mjs`, `factory/runtime/ports.json`, `envelopes/protocol.ts` (WS /ws already present),
`meta.toml`. **Manifeste machine** : `engines/kernel/mcp/tools.manifest.json`.

---

## §0 — Principles (non-negotiable)

1. **One surface, three faces**: the CLI, the HTTP/WS API and the MCP tools call the
** Same kernel** (Python). A MCP = **projection** of the API, never a second logic.
2. **Same envelope everywhere**: `envelopes/protocol.ts` (swf inheritance) extended — see §4.
An MCP tool returns the same **JSON** as the equivalent route.
3. **Fail-closed** (agentmbx rule): invalid input → structured error, never
   d'exception brute ; sortie = `{ok:true,value} | {ok:false,warning}`.
4. **P-1**: zero dependency imposed — API runs with `python3` alone (stdlib
   `http.server`/`asyncio`), Node reste optionnel (HMI coque).
5. **P-3**: no absolute path; all related to kit or `--root`/`META ROOT`.
6. **Ports**: all listening goes through `tools/allocate ports.py` + `factory/runtime/ports.json`
(plage 7700–7999, `hmi private` 127.0.0.1 / `product public` LAN) — **never** hard-coded port.
7. **Auth v1 = LAN de confiance** (bind + mode), token simple en header pour MCP local ;
hardening (signatures, i2i) = pass P2P Iron next (§5 of the host tree).

## §1 — Existing surface (honest starting point)

| Face | État | Detail |
|---|---|---|
| `bin/meta` (sh) | ✅ live | `doctor · up · attach · mint · ports · help` — `up`/`attach` = **stubs** (announce implementation) |
| `bin/*.mjs` | ✅ live | doctor · mint (`--template --port --modules`) · supervise · init · integrations · login · verify · typecheck · clean · record-openrouter-models · smoke ×2 |
| Config | ✅ | `meta.toml` : `[hmi] host/port`, `[adapters.hosts] active` |
| Ports | ✅ | registre + test-bind + `--release`, `mode:lan` |
| Wire WS | ✅ (fichier) | `envelopes/protocol.ts`: `/ws`, `RpcErrorCode`, `SubmitWireContent` — **server not mounted** |
| HTTP API | ❌ | **to be built** (this spec) |
| MCP | ❌ | **to be built** (attached proof) |

## §2 — Resource model (the API vocabulary)

| Ressource | Key | État source | Lecture | Écriture |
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

**Base**: `http://{hmi bind}:{hmi private}` (port register, default 7700) — private HMI,
*Never** on the bind LAN. The `public product` (7701) is used for "product" roads (what
other plants call) when they exist; v1: everything about hmi private.

**Format**: JSON. Response ** single envelope**:

```jsonc
// 200
{ "ok": true,  "value": { … }, "meta": { "rng": "api/v1", "ts": "…" } }
// 4xx/5xx
{ "ok": false, "warning": { "code": "E_…", "message": "…", "fix": "executable command" } }
```
(the `fix` is from the pattern cleo `E LEAD MAILBOX INVALID`)

| # | Method + road | Role | Backs (existant) |
|---|---|---|---|
| 1 | `GET /v1/doctor` | health system (checks + runtimes) | `bin/doctor.mjs`, checks `bin/meta` |
| 2 | `GET /v1/factories` | liste usines + ports | `factory/runtime/ports.json` |
| 3 | `POST /v1/factories` | mint usine (`--template --port --modules`) | `bin/mint.mjs` |
| 4 | `GET /v1/factories/{id}/ports` | detail ports + bind | `tools/allocate_ports.py` |
| 5 | `POST /v1/factories/{id}/ports/release` | Release | idem (`--release`) |
| 6 | `GET /v1/prompts/{phase}` | prompt adw phase | `engines/kernel/adw/` |
| 7 | `GET /v1/prompts/roles/{role}` | prompt role | `.agent/roles/` |
| 8 | `POST /v1/jury/run` | deliberation (matrix → decision + receipt) | **`jury.py`** |
| 9 | `GET /v1/receipts/{name}` | lire un receipt | `factory/runtime/**` |
| 10 | `POST /v1/verify` | run `bin/verify.mjs` (proof) | `bin/verify.mjs` |
| 11 | `POST /v1/mailbox/send` | envoyer (idempotencyKey **requis**) | spec `kernel/mailbox/` |
| 12 | `GET /v1/mailbox/{name}/inbox` | inbox | idem |
| 13 | `GET /v1/status` | factory view: sessions/tasks/boards (aggregate) | trace/ + registres |
| 14 | `WS /ws` | chat/submit real time (HMI) | **`envelopes/protocol.ts`** (existant) |
| 15 | `GET /v1/openapi.json` | the contract itself | generated from this table |

**Routes v1.1 (issues des `design_*.md`, hors build actuel)** : `GET /v1/decisions`
(team_ask §4) · `POST /v1/factories/{id}/{pause,resume,retire}` + `GET …/state`
(cycle_usines) · `GET /v1/config/effective` (config §2) · `GET /v1/status` enrichi
(6 C8 meters + cost + level — A6). The MCP manifest will win the corresponding tools
at the same time.

**Errors**: `RpcErrorCode` extended (`extension-off-read-only` + `E *` of the table);
404 = unknown resource (not a warning); 409 = conflict claim (SAT); 422 = input
invalid with `fix`. **Comprehensive mapping**: see `design errors.md` §4
(401/403 tokens & level · approx. 503 · 423 state · exit 70 bug) — this table is
l'extrait v1.

## §4 — Unified Envelope Contract

Two legacy lines to merge:

```ts
// protocol.ts (existant) : chat/WS
SubmitWireContent = string | ChatSubmitPayload | UserSubmitPart[]
// mailbox (spec) : kind, replyTo, idempotencyKey
// → famille unique :
Envelope = {
  id: string;            // uuid
  source: string;        // which emits (CLI
  event: string;         // ex: jury.run, mailbox.send, chat.submit
  payload: object;       // shape depends on event (schemas/ per event)
  idempotencyKey?: string;  // compulsory on all entries (POST)
  ts: string;
}
```
**Rule**: all **writing** carries `idepotencyKey` (retry-safe, cf. mailbox); any
**reading** cannot have one. The schemas live next to the code:
`schemas/<event>.json` (future), the MCP manifest refers to tools.

## §5 — Cutting **MCP** (local projecting first)

**Transport v1 = stdio** (local, `bin/meta mcp serve ...`); HTTP/SSE = v2 (same tools).
**4 servers** aligned to the 4 areas of the kit — never logic in it, only
appels noyau + enveloppe :

| Serveur MCP | Zone | Tools (summary) → API route |
|---||---|
| **`meta-core`** | pilotage | `doctor` · `status` · `factories_list` · `ports` → routes 1,13,2,4 |
| **`meta-build`** | factory | `mint` · `verify` · `integrations` → 3,10 + bin/integrations.mjs |
| **`meta-run`** | implementation | `prompt_get` · `jury_run` · `receipt_get` · `trial_list` → 6,7,8,9 |
| **`meta-mail`** | L2 governed | `mailbox_send` · `mailbox_inbox` → 11,12 |

Complete Manifesto (names, args, read/write modes, fail):
**`engines/kernel/mcp/tools.manifest.json`** — 14 tools (9 read · 5 write), 1 par route principale.

**MCP rules:**
1. Tool = function **name `meta <zone> <verb>`** (explicit prefix in any client).
2. **Read-only by default**: a writing tool requires `idempotencyKey` in its args
(MCP client generates it; refusal otherwise = fail-closed).
3. Sortie = **toujours** l'enveloppe §4 (le client MCP affiche `value` ou `warning.fix`).
4. **Never** from absolute path to tool: `--root` implicit = kit detected (approx `META ROOT`,
if not detected by `bin/meta` itself).
5. Auth: `META API TOKEN` compared in constant time to the token issued by `bin/meta up`
   (header `X-Meta-Token` sur HTTP ; env sur stdio).
6. **MCP ≠ API publique** : v1 est locale (stdio + bind 127.0.0.1) ; l'exposition LAN =
   P2P Iron (mailbox + signatures), pas avant.

## §6 — Build order (prep-build) + DoD

1. **Noyau Python** `engines/kernel/api/core.py` : enveloppe, erreurs `E_*`+`fix`, lecture
   registres (ports, meta.toml) — *test : enveloppes valides + fail-closed exit/HTTP 422.*
2. **Routes 1,2,4,9,13** (lectures pures) `api/http.py` — stdlib seule — *test : curl 5
   routes sur port registre.*
3. **Écritures 3,5,8,10** (mint/ports/jury/verify) — *test : idempotencyKey manquant = 422.*
4. **`WS /ws`** : monter un vrai serveur sur `protocol.ts` (Node optionnel) ou bridge
   python→mjs — *test : submit arrive en trace.*
5. **MCP `meta-core` + `meta-run`** (stdio) — *test: reference MCP client (or
   `echo` JSON-RPC) appelle doctor + jury_run.*
6. **MCP `meta-build` + `meta-mail`** + routes 11,12 (real L2 mailbox) — *test: send ×2
same key = 1 delivery.*
7. `bin/meta up` stub to server pass (spawn http + token); `attach` = projections
   adapters/hosts.

**DoD**: `bin/meta doctor` green · all POST without key = 422 · any MCP tool recalls a
route (grep in logs) · no offline port · an external customer can do everything
en stdio local sans Node.

## §7 — Non-goals (v1)

Pas d'auth cloud/multi-tenant · pas d'exposition LAN avant P2P Iron · pas de GraphQL ·
no SDK per language (JSON API is enough) · no rewrite of `.mjs` (they remain the
execution brick, the API calls them) · no SQL base required (JSONL/registers)
d'abord, SQLite = P-5 optionnel).

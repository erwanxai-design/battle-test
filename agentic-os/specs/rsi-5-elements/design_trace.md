# A1 + D5 — Durable state: `trace/` (journal = truth, SQLite = index)
### *The base: without reliable condition, no recovery after extinction, no RSI, or out-the-loop*

**Status**: design (veto build). **Settled (D5)**: **both** — *journal append-only
JSONL = source of truth*, *SQLite `trace.db` = regenerative derivative index*. Coherent with:
P-5 ("the state lives in trace/") · awsF (*" no live task state, ever - state lives only
in the journal "*) · cleo (SQLite dual-scope) · agentum (`memory-sole-writer` = one
· existing files · gitignored (no state in git).

---

## §1 — Case D5: journal + index (why not one or the other)

| | Journal JSONL seul | SQLite seul | **Choose: both** |
|---|---|---|---|
| Incremental / crash-safe | ✅ append = quasi atomique | WAL but a bug can corrupt | Newspaper resists |
| Requests (budget balance, level, next task) | ❌ scan complet | ✅ | ✅ via index |
| Audit / Replayability (RSI, Evidence) |  | Crash condition | ✅ |
| Regeneration | truth | ❌ tout perdre si corrompu | Db = derivative, `doctor --rebuild` |

**Single rule**: *only the db is read, only the journal is written; the db is only one
cache request — if it lies, it is regenerated.
that we gitignate: we export, we do not commit the state.)

## §2 — Arborescence

```
trace/                              # racine = META_ROOT/trace (jamais ailleurs, P-3)
├── README.md                       # this contract: schematic, invariant, political
├── journal/
│   ├── events-<machine>-<AAAA-MM>.jsonl   # segments mensuels par machine
│   └── (chaque ligne : envelope §3 + prev_hash)
├── trace.db                        # derived index (gitignore)
│   └── tables vues §5
├── exports/                        # gitignored - working copies, dumps
└── receipts/                       # ← NO: Recepts stay where they were born
                                    #    (factory/runtime/**, trials/) ; la trace indexe
# their path, not their content (§5 receipts)
```

## §3 — Event envelope (merger spec api §4 + mailbox + idempotencyKey)

```jsonc
{
  "id": "evt_<uuid>",              // unique
  "ts": "2026-12-04T23:59:00+01:00",
  "machine": "tour",               // legion | mac-omarchy
  "actor": { "session": "s_…", "role": "worker", "level": "A2" },   // level C1 at moment T
  "event": "task.done",            // taxonomie §4
  "payload": { … },                // shape depends on event (schemas/ term)
  "idempotencyKey": "…",           // OBLIGATORY on all entries (Rule §4 spec api)
  "prev_hash": "sha256(previous line)",  // chaining: retraction/tamper detection
  "budget": { "task_spent_usd": 0.12, "remaining_pct": 61 }   // Instant C4
}
```
The hash + the fact of**append only** give a log **tamper-evident** without
complex: any line removed breaks the chain (`doctor --verify-chain`).

## §4 — Taxonomy of events (minimal, extensible)

| Prefix | Écrit par | Exemples |
|---|---|---|
| `task.*` | /plan /build /done | `task.created · claimed · blocked · done · failed` |
| `claim.*` | SAT (claim_file) | `claim.taken · released · stolen? · conflict` |
| `receipt.*` | jury, verify, smoke | `receipt.written` (payload = chemin + verdict) |
| `budget.*` | compteur C4 | `budget.line · granted · exhausted · overrun` |
| `level.*` | C1 | `level.change · escalate · pin · incident` |
| `decision.*` | Team Ask C3 | `decision.asked · answered · ledger_entry` |
| `lesson.*` | RSI | `lesson.written · withdrawn from (study C7) |
| `factory.*` | L4 B1 | `factory.minted · started · paused · retired` |
| `mailbox.*` | L2 (spec) | `mailbox.sent · delivered · bounced` (idempotencyKey dedup) |
| `lease.*` | B2/B4 (pulses, claims longs) | `lease.acquired · renewed · released · expired` |
| `sys.*` | doctor/supervise | `sys.boot · doctor.ok · incident` |

**Invariants** (written in `trace/README.md`, tested):
1. append-only, never UPDATE/DELETE on the journal (retention = segment rotation,
no rewriting);
2. **only one writer per machine** (module `trace-writer`, pattern agentum
memory-sole-writer): other processes go through it (or write a segment
   dedicated si writer absent → doctor fusionne) ;
3. any entry has `idepotencyKey` (retry = one line);
4. no "living" state in git (awsF rule);
5. db 100% regenerable from journal (test: drop + rebuild = same answers).

## §5 — SQLite Schema (derived index)

```sql
tasks(id, title, status, level, factory, claim, opened_ts, closed_ts, receipt_path)
claims(task_id, session, machine, taken_ts, released_ts)
receipts(path, kind, verdict, ts)                 -- index, pas contenu
budget_lines(ts, machine, session, task, account, model, tokens_in, tokens_out, cost_usd)
levels(session, level, since, pinned_by)          -- niveau courant (vue = dernier level.change)
decisions(task_id, question, answer, htler, ts)
lessons(id, text, scope, written_ts, retired_ts)
mailbox(id, idempotencyKey UNIQUE, from, to, ts)  -- send dedup
events(idx, id UNIQUE, ts, machine, actor_role, level, event, payload_json, prev_hash)
```
+ index sur `(event, ts)`, `(task_id)`, `(account, ts)`.

## §6 — Life cycle & recovery

| Cas | Comportement |
|---|---|
| db absente/corrompue | `meta doctor` : rebuild from journal + report (never reverse) |
| crash in writing | truncated line = detected at the rebuild (JSON invalid) → ignored + warning; string signals the cut |
| start (bootstrap A1-D3) | `sys.boot` + reconstruction des vues (niveau courant, soldes) |
| multi-machines (B6) | each machine has ** its segment**; the truth remains local as long as transport (B3) does not exist — fusion = concat segments + dedup `idempotencyKey` |
| detention (A8, to be defined) | segments mensuels ; politique future : N mois chauds, archivage froid `exports/`, jamais de delete silencieux |

## §7 — What the trace makes possible (why is the tripod)

- **C1**: promotions/degradations = requests on `levels` + `budget lines` (criteria)
  calculables, pas de jugement libre).
- **C4** : le solde = `SUM(budget_lines)` — pas de compteur volatil.
- **C3/C8**: `decision.*` = the ledger decision (pattern longboard/indy adopted here).
- **RSI**: play again = read again; `lesson.*` + `receipt.*` = raw material.
- **API/MCP**: `GET /v1/status` = SQLite views; no additional logic.

## §8 — DoD du design

- [ ] decided decisions: truth journal / derivative db / indexed receipts not copied
- [ ] complete envelope (id, actor+level, idempotencyKey, prev hash, budget snapshot)
- [ ] 11 event prefixes + 5 written and testable invariants
- [ ] full rebuild path described (drop db → same answers)
- [ ] unique writer + machine segments = provisional multi-host strategy (vs B3/B6)

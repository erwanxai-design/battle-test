# C1 — Échelle d'autonomie progressive (`book/autonomy/levels`)
### *The central protocol of out-the-loop: who can what, who goes up, who goes down*

**Status**: design (veto build). ** Depends on**: `design trace.md` (where the
decisions), `design budgets.md` (condition of access to A3). ** Presses**: TSF gun
(L2 = budgeted sub-agents, L3 = Team Ask HTL) · awsF (*owner acts, learned marketers*) ·
indydevdan-learning (*will use / will not / not-yet*) · JevGuard (already in place) ·
mapping `agents_niveaux.md`.

---

## §1 — Principe

**Autonomy is a property of the SESSION, not of the role or level TSF**: a factory
L4 can run in A2; an agent `worker` in A3. She **s** in the trace,
**checks** each action, **grows** by evidence, **loses** by incidents.
Only one control point: **any action passes through the matrix (level × class)
** — as `meta core` is the only point of promptness.

## §2 — Les 5 niveaux

| Niv. | Nom | Ce qui est permis | Garde-fous permanents |
|---|---|---|---|
| **A0** | Lecture seule | tools `read`, search, citation; writing **only** in `trace/` (its own observations) | — |
| **A1** | Proposition | write (tickets, patches, quick) but **nothing is applied** without validation `Team Ask` (C3) | JevGuard |
| **A2** | Monitoring | **default level**: performs claimed tasks (`/claim`), receipts, sandbox; **sensitive classes (§3) always HTL** | JevGuard · claim · receipts · budget (warn) |
| **A3** | Execution alone (out-the-loop) | executes **all classes except self-modification**, without action approval, **only with explicit budget** (C4): escalation only on triggers (§5) | JevGuard · claim · receipts · **budget dur** · lamp |
| **A4** | Auto-modification (RSI) | A3 + modification of kit/templates **in sandbox only**; application = `template change` + register; regression = return auto to A2 | tout ci-dessus + **backport soumis** (C5) |

**Golden Rules**:
1. **No explicit budget → ceiling A2** (an agent without monetary ceiling does not exceed
- *direct link C4*.
2. **A3/A4 are never granted for life**: sliding window (§4) — a level is a
Rebuttable hypothesis.
3. Sensitive classes are **defined by the kit, not the factory** (a factory does not
can not expand permissions).

## §3 — Classes d'action (matrice)

| Classe | Exemples | A0 | A1 | A2 | A3 | A4 |
|---|---|---|---|---|---|---|
| `read` | lire fichiers, `doctor`, recherche | ✅ | ✅ | ✅ | ✅ | ✅ |
| `write-claimed` | write in the perimeter of his `claim file` | ✗ | ✅* | ✅ | ✅ | ✅ |
| `write-unclaimed` | write off claim | ✗ | ✗ | ✗ (deny) | ✗ (deny) | ✗ (deny) |
| `net-egress` | send data out of machine | ✗ | ✗ | **HTL** | ⚠️ allowlist | ⚠️ allowlist |
| `money` | expenditure > task budget, purchases, keys | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `destructive` | purge, reset, overwrite massif | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `self-modify` | modifier `meta/`, hooks, prompts | ✗ | ✅* | ✅ (sandbox) | ✅ (sandbox) | ✅ (sandbox) |
| `template-backport` | write in `templates/TSFn/` | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `level-change` | promote/degrade a level | ✗ | ✗ | **HTL** | **HTL** | **HTL** |

\* proposal = written in a queue, not in the target.
**HTL** = `Team Ask` (C3). The matrix lives in **one machine-readable file**
`book/autonomy/matrix.json` — JevGuard, API (`403`), and MCP tools consult it.

## §4 — Rise / descent (earned, not declared)

**Promotion** (data = `trace/` only, slippery window 14 days):

| Transition | Conditions (toutes) | Approbation |
|---|---|---|
| A0→A1 | `doctor` vert + lecture de N=3 tâches sans anomalie | auto |
| A1→A2 | ≥ **10 accepted proposals**, zero write-unclaimed deny | auto |
| A2→A3 | ≥ **20 tasks `done` green receipts** · climbing rate < 20% · **budget still maintained** · zero `destructive` deny · 0 incident `level.*` | **HTL** (Team Ask with balance sheet) |
| A3→A4 | tout ci-dessus + ≥ 10 tâches A3 vertes + **run sandbox d'auto-modif** (golden tasks) | **HTL** |

**Degradation** (immediate, before any other rule):

| Trigger | Action |
|---|---|
| 1 `deny` JevGuard sur classe sensible | **−1 niveau** (min A0) + receipt incident |
| Budget exceeded (C4) | **−1 niveau** + `budget_exhausted` receipt |
| Receipt `failed` or verdict `contested` not resolved | -1 level (reversible after 3 green tasks) |
| Kit modif detected out of sandbox / without register | **→ A0** + incident |
| Human HTL command (downgrade) | immediate, pine as long as not raised |

Human pine ** can only be raised by a human** (the agent does not self-rehabilitate).

## §5 — Climbing triggers from A3 (out-the-loop mute)

In A3, no approval **per action**, but the agent **mounts** when:
1. classe `money`/`destructive`/`net-egress` hors allowlist → Team Ask (matrice) ;
2. **trust < threshold** on a decision (jury `contested`, score < 0.5);
3. ** 80% budget** → lamp + note; **100%** → clean stop (C4);
4. blocking > K iterations on the same ticket (loop detected);
5. any matter ** outside its scope of business** (recall of the social contract).

Climbing = event `level.escalate` in track + message Team Ask **in the
original conversation** (Conversation Prompt Rule: "Keeps the task in its
conversation").

## §6 — Where it lives (tree)

```
engines/book/autonomy/
├── levels.md          Readable contract (A0...A4, these rules)
├── matrix.json        matrice machine (niveau × classe → allow|deny|htl)
└── criteria.json      promotion/degradation thresholds (N, rate, window)
```
+ events `level.*` in `trace/` (design trace §4) + read by `bin/meta status`
(future route API `GET /v1/status` → niveau courant par session).

## §7 — DoD du design

- [ ] 9 classes × 5 levels = complete matrix, no box "to be defined"
- [ ] each transition has a criterion **calcable from trace** (no free judgment)
- [ ] any degradation path is **faster** than any promotion path
- [ ] A3 without budget = impossible (link C4 verified)
- [ ] the human pine is not bypassable by the agent

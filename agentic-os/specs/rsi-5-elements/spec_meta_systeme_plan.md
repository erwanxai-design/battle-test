# META — Plan global de la Spec

*Monorepo meta: concurrent and communicating engines based on workflows and concepts
`disler` (IndyDevDan) and their derivatives. Body of evidence: 57 repos `disler` + 36+ derivatives identified
+ 9 Russian dolls screening + layers L0–L8. Each statement in the book is a
**citation courte avec preuve** : repo, ★, ligne exacte.*

> **Thesis** : *"BUILD THE SYSTEM — THAT BUILDS THE SYSTEM"* — TAC, agenticengineer.com.
> This plan does not build a factory: it builds **the factory factory**, near the loop,
> en chemin vers out the loop engineering.

---

## 0. Book Format (Golden Rule)

Each component of the system is a 4-field plug, never again:

| Champ | Contenu |
|---|---|
| **Citation** | 1 short sentence, as written in the source |
| **Preuve** | `repo ★n` + verifiable item (README line, file, counter) |
| **Double** | The doll-module of the stack (1–) that incarnates it |
| **Combinable** | With which other component(s) it inserts (and in which engine) |

A quotation without proof is removed from the book. Evidence without quotation is a TODO.

---

## 1. Architecture : 4 engines concomitants et communiquantes

```
        ┌─────────────────────────────────────────────────────────┐
        │                    META (monorepo)                      │
        │                                                         │
   ┌────▼─────┐   tickets    ┌──────────┐  runs    ┌──────────┐   │
   │ 1 RADAR  │─────────────▶│ 2 KERNEL │─────────▶│ 3 HMI    │   │
   │ proactif │              │          │◀────────▶│ (humain) │   │
   └────┬─────┘   signaux    └────┬─────┘ 遥测     └────┬─────┘   │
        │                        │                      │         │
        │         ┌──────────────▼──────────────┐       │         │
        └────────▶│ 4 BOOK (documentation,      │◀──────┘         │
                  │ research, observability, │ │
                  │ evidence, truth) │ │
                  └─────────────────────────────┘                 │
typed envelopes (JSON Schema) + SQLite WAL + WS trace │
        └────────────── engines concomitantes ────────────────────┘
```

**Concomitance** : daemon, cron, polling, workers — everything runs in parallel
(evidence: `tac-master "systemd service... polls GitHub across allowlisted repos").
**Communication**: only one envelope typed between all engines
(evidence: sssf " **typed JSON envelopes** carry context between them", `felipemm/sssf`).

### Communication contract (common to all the monorepo)

```yaml
envelope:            # copied from sssf/adw (8 tanks adw id, JSON schema)
  id: adw_id         # 8 characters — proof: tac-6 adws/README
  source: radar|kernel|hmi|book
  event: ticket.filed|run.started|gate.failed|approval.asked|lesson.written
  payload: {…schema} # an event schema, validated at the border
  trace: sqlite-wal  # all event → trace.db (evidence: sssf WAL, "streams into SQLite")
```

---

## 2. Moteur 1 — LE RADAR PROACTIF (perception)

*Sweep proactif du monde → tickets typed vers le Kernel. C'est le capteur L5 (product/market)
and the L3 input layer (coordination) of plan L0–L8.*

| Citation | Preuve | Doll | Combinable |
|---|---|---|---|
| " watches GitHub issues across a configured allowlist of repos... **Without human intervention** " | `kryptobaseddev/tac-master` ★1 — README + `orchestrator/dispatcher.py` | ② tac-master (dispatcher) | kernel (file d'attente) |
| "**With 20 seconds**, tac-master detects the issue, classifies it (`/chore`, `/bug`, `/feature`)" | `tac-master — README, section "What it does" | ② | intake ⑦ (classification) |
| " A **proactive** pi-durable news agent that **sweeps on a cron tick** " | `disler/pi-durable-news-agent` ★183 | — (cron) | radar : veille hors-GitHub |
| "A pattern for an **always on AI Assistant**" | `disler/always-on-ai-assistant` ★1004 | — (pattern) | HMI (veille continue) |
| " Poll **Jira** for labeled tickets, **route** to a project, implementation with Harness " | `alexlayton/tinyfactory` ★0 — README | ⑧ alexlayton (routeur) | intake ⑦ |
| "GitHub issues go in and **merged sweaters** come out" | `utpalsinghdev/tiny-software-factory` ★0 | ⑦ intake | routeur ⑧ |
| "The infinite agent loop is IndyDevDan's... **applies it to UI design**" (53 IUs) | `seanivore/ui-gen` ★13 — README | — (boucle) | kernel (runs long-lived) |
| " Agentic browser automation and ui testing system " | `disler/bowser` ★271 | — | radar : capture web |

**Modules concrets du moteur** : `dispatcher` (poll 20 s, classification), `cron-sweeper`
(news, drop-zones), `router` (Jira → projet), `intake` (issue → spec), `loop-watcher`
(issues ouvertes *sur le radar himself* → auto-run — preuve tac-master : " Issues filed on
**this** repo trigger self-improvement runs").

---

## 3. Engine 2 — KERNEL (deterministic execution)

*The heart : ADW/PITER, budget, sandbox, models, memory. This is L0 (substrate) + L1 (runtime)
+ L2 (memory) + L4 (method) + L6 (economy).*

| Citation | Preuve | Doll | Combinable |
|---|---|---|---|
| " **Deterministic Python owns the graph; coding agents are bounded nodes** inside it " | `disler/super-simple-software-factory` ★1097 — README | — (engine) | ③ tac-6, ② tac-master |
| "AI agents **proposed** and deterministic code **available**" | `duanecilliers/workshop` ★6 — README (derived from SSSF) | — | idem |
| " full **PITER** pipelines (Plan -> Implementation -> Test -> Evaluate -> Release) " | `tac-master` — README + `adws/adw_sdlc_zte_iso.py` | ② tac-master | sssf engine |
| " Every run writes a **reflection lesson** into `state/knowledge/` that future Leads can draw on " | `tac-master` — README + `orchestrator/knowledge.py` (FTS5) | ② | book (L2 memory) |
| "strengthen budget... `token ledger`... daily and competitive cost enforcement " | `tac-master` — `orchestrator/budget.py`, `token_tracker.py`, `config/model_prices.yaml` | ② | HMI (budget posted) |
| " **The project shell is not a sandbox** " (aved -> the brick to be built) | `svanegmond/swf` — README, section Run | ④ swf | `agent-sandbox-skill` |
| "An agent skill for managing **solicited execution environments**" | `disler/agent-sandbox-skill` ★395 | — | kernel sandbox |
| "worktree git isolated by exit... **no shared memory, no cross-contamination** " | `tac-master` — README, Leads and Workers | ② | sssf sandbox container |
| "Combine Your Compute" (multi-model supervisor/executor) | `disler/fusion-harness` ★615 ; ext. `liodali/fusion-harness-extension` ★1 | — | roster models |
| "MCP server that provides a **unified interface to top LLM providers**" | `disler/just-prompt` ★734 ; + `disler/beyond-mcp` ★131 | — | model gateway |
| " pack single purpose, powerful AI Agents into a **single python file** " | `disler/single-file-agents` ★438 | — | agents du kernel |
| "continue, **multi-device durable agents**" | `disler/durable-pi` ★413 | — | long-lived state |
| " **typed JSON envelopes** carry context between them" + sandbox Docker + worktree `sssf/<adw id>` | `felipemm/sssf` (repackaging SSSF en CLI globale) | — | contrats §0 |
| "Module Manager... exact-version/hash-bound hotfixes with privileged application/**rollback** " | `jvz007/tac-net-rep` (Tec-Tac) — README `1.15.25` | ① Tec-Tac | vie des modules META |
| " ADW began as an extension of the foundational orchestration patterns from **IndyDevDan's** race... ~**1,800 commits and 310 merged PRs** " | `paysdoc/AI_Dev_Workflow` ★1 — README | — | proof of maturity ADW |
| " issue -> classify -> plan -> build -> test -> review -> document " (`adw plan.py` pipes) | `kh-ipt/tac-6` — `adws/`, 13 scripts | ③ tac-6 | primitives du kernel |

**Concrete models**: `adw-engine` (deterministic graph, retries, gates), `sandbox
(worktree + container + border), `budget` (ledger $/token, daily heading), `knowledge
(lessons FTS5), `models (fusion + gateway), `egress` (border of identifiers — swf `egress/` proof),
`lifecycle` (install/verify/rollback des modules — Tec-Tac).

---

## 4. Engine 3 — HMI: the near-the-loop cockpit (and the META factory, HMI view in HMI)

*The human interface. It opens the **META factory** — **an HMI view that opens in
the HMI**: a screen that shows the **TSF** (Tiny Software Factories), not a container in which
They'd live. It's the near the loop layer:*
*" you stay near the loop instead of in it: you decide what gets built, and the factory requests you
only for the decisions that are yours " — `edmulraney/tinyfactory` ★2, README.*

| Citation | Preuve | Doll | Combinable |
|---|---|---|---|
| "one long-lived agent process, **Vite/React workspace IU, WebSocket RPC**" | `svanegmond/swf` ★— — README + `client/` | ④ swf | dashboard tac-master |
| " live ADW swimlane updates via **WebSocket events** " + dashboard **Bun + View** :4000 | `tac-master` — commits `b22b705`, `dashboard/server` | ② | UI swf |
| " A run as **swim lanes**: engineer, code, planner, builder, and reviewer phases on time axis " | `disler/super-simple-software-factory` — README (visualizer bun) | — | vues HMI |
| " **Real-time monitoring** for Claude Code agents through simple hook event tracking " | `disler/claude-code-hooks-multi-agent-observability` ★1580 ; ext. `apolopena/multi-agent-workflow` ★3 | — | hooks → WS |
| " A public **dashboard** for runs of the AI Developer Workflow (ADW) toolkit across projects " | `SBub/adw-dashboard` ★0 | — | HMI multi-projets |
| " **The software factory** for quickly validating an idea at zero cost " + `npx tinyfactory my-idea` | `edmulraney/tinyfactory` ★2 — README (**the reference TSF**) | ⑤ tinyfactory | META factory (ci-dessous) |
| " a small app, the **Super Simple Software Factory that builds it**, and the rebootable sandbox system " | `disler/inkwell-agent-sandboxes-and-software-factory` ★179 | — | "app + its factory" pattern |
| " **skill alone**, which is the thing you install... `/sssf install`" | `disler/super-simple-software-factory` — README | — | bouton d'installation HMI |
| " **mint** - Fork a full copy / **init** - Mount: code here, workspace elsewhere " | `svanegmond/swf` — README, More factories | ④ | "Open a factory" button |

### The META factory — a view of the HMI, opened in the HMI

The META factory ** is not** a monorepo tree or a engine: it is **a view of
the HMI which opens in the HMI** — a screen among the screens, which *shows* the factories (their runs,
tickets, gates, budgets) without hosting them. It closes as it opens: nothing lives there
who already lives in the engines; she only makes them **see, joined**, like a doll
Russian inside the HMI.

```
HMI (human screen)
├── vue cockpit        — swimlanes, budget, approvals (④ swf + ② tac-master)
├── vue META factory   ← ouverte dans l'HMI : le catalogue des usines
│   ├── TSF tinyfactory (⑤)   runs, 16 skills, 22 workflows — la reference
│   ├── TSF intake     (⑦)    issues → PR
│   ├── TSF router     (⑧)    Jira → projet
│   ├── slices         (⑥)    tranches tracer-bullet (123 branches de preuve)
│   ├── host           (1) life cycle status of modules
│   └── runtime        (④②③) machines vivantes, daemon, ADW
├── vue book           — citations, lessons, benches
└── vue radar          — sweeps, file d'attente
```

**Approval circle (the "near the loop" incarnate)**: 3 turns of fix then the human
(evidence: `edmulraney/tinyfactory` — "after three fixed rounds, the factory requests a person");
Adam + Ryan reviews, capture by acceptance criterion; visible budget (ledger tac-master);
Kill-switch = spent budget or red gate.

---

## 5. Engine 4 — THE BOOK: documentation, search, observability, truth

* The book you read. It documents all systems, their research, their execution,
Observability of agents — and all IndyDevDan concepts. It's L8 (truth) + memory
transverse. Chaque page = citation courte avec preuve.*

| Citation | Preuve | Doll | Combinable |
|---|---|---|---|
| " the Universe is what its observations agree on, and build that idea as a **program you can run** " | `FloatingPragma/observer-patch-holography` ★770 | ⑨ OPH | invariants → tests |
| " checks -> multi-domain review -> fixed **until the slice is green** " | `adrianbrowning/software-factory` — README + 154 branches | ⑥ | gates du kernel |
| " **Benchmarks you can feel** " | `disler/benchy` ★467 ; + `disler/live-bench` ★101, `disler/elm-itv-benchmark` | — | banc d'essai des engines |
| "Master **Claude Code Hooks**" (determinism + audit) | `disler/claude-code-hooks-mastery` ★3998 ; port `a-simeshin/qwen-code-autocode-flow` ★2 | — | hooks d'audit du kernel |
| " **Multi-agent observation** through simple hook event tracking " | `disler/claude-code-hooks-multi-agent-observability` ★1580 | — | telemetry → book |
| " your agent's context and **compact** itself " | `disler/self-compact-pi-agent` ★85; derivatives `saiday/pi-self-compact`, `Saml1211/...` | — | health of the sessions |
| "from one smart **if statement** to a coding agent that dreams for Jev on its own" | `disler/ten-levels-of-jev` ★280 ; port `bravegeek/jev-claude` (hooks+MCP), fr `KeekeeZee/…-fr` | — | the range of autonomy (§6) |
| " plans, **specs**, architecture decisions " / " Plans For Fable 5 " | `disler/planf3` ★152 ; `disler/marimo-prompt-library` ★252 | — | rapid library |
| "**Damage control**" (safety hooks) | `disler/claude-code-damage-control` ★478 ; ext. `dotdevdotdev/damage-control-dev` ★2 | — | garde-fous out-the-loop |
| " turn wave prompts into **production-ready specifications** automatically" | TAC course — agenticengineer.com | — | intake → spec |
| " **reflection lesson**... future Leads can draw on " | `tac-master` — `knowledge.py` | ② | book : lessons journal |
| "A Meta-Skill for **Private-First Distribution** of Agents" | `disler/the-library` ★432 | — | distribution des skills du book |
| " Communicate your work with **diagrams** in seconds " | `disler/mermaid-js-ai-agent` ★179 | — | auto-doc des runs |

**Modules concrets** : `docs-gen` (README/run → mermaid), `citation-ledger` (chaque claim du
system → repo+ligne+date, format §0), `benchy-suite` (benchmarks des 4 engines), `hook-audit`
(each tool call plotted), `lessons` (shared FTS5 journal), `invariants (OPH-lite:
un invariant par ticket type → test automatique).

---

## 6. The scale: near the loop → out the loop engineering

*Employed aux " 10 levels " (`disler/ten-levels-of-jev` ★280) et au ZTE de TAC,
operationalized by kernel gates:*

| Niveau | Rule | Evidence/Mechanism |
|---|---|---|
| **A0** | Human Writing | baseline |
| **A1** | The written agent, the human approves each PR | thousandsfactory: "the factory requests you only for the decisions that are yours" |
| **A2** | **Near the loop** : approbation par lot, exceptions seulement | 3 fix rounds then human (tinyfactory); $ budget displayed (tac-master) |
| **A3** | **Out the loop** for known classes | `adw sdlc zte iso.py` Zero Touch Engineering (tac-master) + auto-merge policy (`auto merge: true`) |
| **A4** | Self-improvement under invariant | `adw reflect iso.py` + retro (tinyfactory) + OPH invariants; Kill-switch: out of budget, red gate, `doctor` rollback (swf) |

**Non-negotiable safeguard (out-the-loop border)**: budget by run (budget.py),
proven sandbox (agent-sandbox-skill - *" the project shell is not a sandbox "* come true),
audit hooks (hooks-mastery), rollback signed (Tec-Tac), doctor (swf).

---

## 7. Plan de construction (5 phases, livrables et KPI)

| Phase | Livrable | S'appuie sur (preuve) | KPI |
|---|---|---|---|
| **P0 — Fondation** | Monorepo, `envelopes/` (JSON Schema), `trace.db` (WAL), format citation §0 | sssf envelopes + WAL ; tac-6 `adw_id` | 100 % typed events |
| **P1 — Kernel** | ADW engine (graphe, retries, gates) + sandbox (worktree+container) + budget + knowledge | sssf ★1097 + `felipemm/sssf` + tac-master pillars + `agent-sandbox-skill` | 1 run complet < budget cap |
| **P2 — Radar** | dispatcher 20 s + cron-sweeper + router Jira + intake → tickets | tac-master dispatcher + `pi-durable-news-agent` + ⑦⑧ | latence ticket→run < 60 s |
| **P3 — HMI** | WS cockpit (swimlanes, budget, approvals) + **view META factory** (opened in HMI, TSF catalogue) | swf client + tac-master dashboard + sssf visualizer + ⑤ | 1 humain, N usines |
| **P4 — Book** | citation-ledger, docs auto (mermaid), benchy-suite, hook-audit, lessons | hooks-mastery ★3998 + observability ★1580 + benchy ★467 + OPH + the-library | 100% proven claims |
| **P5 — Autonomie** | passerelle A1→A3 (ZTE selectif) sous gates | tac-master ZTE + tinyfactory 3-rounds + damage-control | % runs out-of-loop ↑, incidents = 0 |

**Order imposed**: P1 before P2 (no radar without kernel), P4 continuous from P0 (the book is
p5 last (never before the
gates).

---

## 8. Table of contents of the spec book (to be written, chapter by chapter)

1. **Thesis** — the system-that-builds-systems (TAC + sssf citations)
2. **Corpus** — 57 repos `disler`, 36+ derivatives, 9 dolls (inventory with ★)
3. **Enveloppes** — le contrat unique de communication (P0)
4. **Radar** — chapitre 1 (table §2)
5. **Kernel** — chapitre 2 (table §3) + sous-chapitres : engine, sandbox, budget, models, knowledge, lifecycle
6. **HMI & META factory** — Chapter 3 (table §4) + META factory view (TSF catalogue, open in HMI) + approval loop
7. **Book** — chapitre 4 (table §5) + format de preuve + invariants
8. **Russian dolls** — map 1→
9. **Échelle d'autonomie** — A0→A4 + garde-fous (§6)
10. **Plan** — phases, KPI, definition of "fact" (§7)
11. **Schedules of Evidence** — Dump of Sourced Citations (this spec) + date of collection (2026-12-03)

---

## 9. Final map : dolls → engines

| Doll | Repo | Engine(s) | Role in META |
|---|---|---|---|
| ① Tec-Tac | `jvz007/tac-net-rep` | kernel (lifecycle) + meta-factory (host) | signed life cycle of modules |
| ② tac-master | `kryptobaseddev/tac-master` | radar (dispatcher) + kernel (PITER, budget, knowledge) | l'orchestrateur autonome |
| ③ tac-6 | `kh-ipt/tac-6` | kernel (primitives ADW) | the naked ADW, on board |
| ④ swf | `svanegmond/swf` | kernel (runtime durable) + **hmi** (UI, egress, mint) | la machine visible |
| ⑤ tinyfactory | `edmulraney/tinyfactory` | **hmi** (TSF reference) + kernel (quality gates) | the TSF displayed in the META factory view |
| ⑥ software-factory | `adrianbrowning/software-factory` | kernel (slices) + book (revues) | the cup and the verif |
| ⑦ tiny-software-factory | `utpalsinghdev/tiny-software-factory` | **radar** (intake) | the exit door |
| ⑧ tinyfactory (routeur) | `alexlayton/tinyfactory` | **radar** (router) | Jira → projet |
| ⑨ OPH | `FloatingPragma/observer-patch-holography` | **book** (formal truth) | le noyau qui prouve |

*The engines pass the dolls like dolls attached: the radar gives a ticket to the
kernel, the kernel throws a run and pushes telemetry to HMI, the HMI asks for approval,
and everything — ticket, run, decision, lesson — lands in the book with its quotation and proof.*

---

**État** : plan global loan → la spec Complete se draft chapitre par chapitre selon §8,
one quotation at a time, one proof at a time.

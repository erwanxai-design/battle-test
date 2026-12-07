# META — The 5 parent elements of self-improvement (RSI / Data Flywheel)
### *"If you can't measure it, you can't improve it" · "You can't scale or control what you don't understand" *

**Mission**: from a **passive monitoring** to a **auto-ameliorative system**
*Recursive Self-Improvement* *Data Flywheel*). This document is the **bone column of
measuring** of the kit: each element is mapped on a destination of the tree, on its
sources already audited, and on its holes to fill.

---

## §0 — Le principe

```
   observer → mesurer → comprendre → corriger → observer…
        ▲                                        │
        └──────────── le flywheel tourne ────────┘
```

Without measurement: no improvement, no scale, no control. The META kit does not "turn" —
** learn**, and each loop turn leaves evidence in `trace/` (contract P-5).

---

## §1 — Map of the 5 elements → kit

| # | Mission element | Destination kit | Role in flywheel |
|---|---|---|---|
| **①** | Telemetry & Tracing — *scoring every trace* | `trace/` + `envelopes/` + `book/observability/` + `book/scorers/` | **memory**: each tool call = one analysisable line |
| **②** | Reward / Success Function — *reward / fitness* | `book/reward/` + `book/benchmarks/` + `book/invariants/` | **the difference**: result  |
| **③** | Feedback loop — *data flywheel* | `envelopes/` (events) + `hmi/approvals/` + `book/lessons/` | **the signal**: approval/rejection/prompt which refines the sequence |
| **④** | Evaluation agents — *watching agents* | `book/evaluators/` + `book/autonomy/` (Jev) + `radar/classify` | **the eye**: classify millions of human-free tokens |
| **⑤** | Isolated sandbox — *last line of defence* | `kernel/sandbox/` + `book/damage_control/` + `adapters/runners/` | **the guard**: measuring drifts safely |

---

## §2 — Detail by element (destination · sources · evidence)

### 1 Telemetry and complete Tracing — *scoring every trace*
> "The granular recording of each tool call (*Tool Summary*), inputs/outputs,
> costs in tokens, latency times and errors. Each execution generates a trace
> Analytical. "

**Destination kit**
```
trace/                    JOURNAL IMMUABLE (SQLite WAL) — contrat P-5
├── schema.sql            [src: felipemm schema/schema.sql + db_schema.py]
├── trace.db              * one line per event : tool, tokens, latency, error, cost
└── exports/              * JSONL → codex/valuers (4 reads this)

envelopes/schema/events/  run.started · budget.tick · gate.failed … * le format du signal
book/observability/       hooks_audit.py · multi_agent_monitor.py · pi_agent_observability/
                          · events_to_mermaid.py  [src: hooks-mastery + disler ×3]
book/scorers/             ★ NOUVEAU — colonne `score` asked sur chaque trace (voir §4)
```
**Sources already audited**: `swf` egress ×51 (console ×10, tests ×16) + openrouter-wire
(costs) · `tac-master` `budget.py`/`knowledge.py` · `countriesdoc` `cost/` ×18 ·
`hmi/status lines/` ×10 (living status bar) · `felipemm` schema (multi-source tables).
**Candidats CSV** : `langfuse` ★38 060 · `Arize-ai/phoenix` ★12 509 · `FailproofAI` ★10 485
("Capture every run and strength... " — exactly the word *scoring*).

### 2 Reward Function / Success Criteria — *reward / fitness*
> "Design a **reward function** or measurable performance indicator
> (deterministic test success rate, IU resemblance score, metric of
> user satisfaction). Observability measures the gap between the current result and the
> objective. "

**Destination kit**
```
book/benchmarks/          LE BANC D'ESSAI
├── evals/                [src: swf test/evals/ — 7 deterministic tasks:
│                          honest-failure · pages-keep-human-edit · config-self-edit ·
│                          cron-from-chat · subagents-parallel-page · … + fixtures ×16]
├── runs/                 * 44 JSON [src: edmulraney benchmark — dont seeded ×10]
├── benchy/ · live_bench/ [src: disler — " Benchmarks you can feel "]
book/invariants/          LE CONTRAT FORMEL
├── oph_schemas/          [src: OPH schemas/ + claims/ : falsification_matrix.csv,
│                          frozen prediction register.json — the deviation is REGISTERED]
└── formal.md · gates     [src: adrianbrowning gates.ts + .abide/rubric.json = score]
book/reward/              ★ NOUVEAU — registre des fonctions (voir §4)
```
**Deviations already present**: `felipemm` `tests/test engine port.py` (port is
tested = measurable success rate) · swf `honest-failure` (hon failure is a ** success**
- the reward encodes the value, not just the result) · `LOOP EXIT SCORE` +
`AGENTIC LEVERAGE INDEX` (CSV) = system metric.
**Candidats CSV** : `promptfoo` ★27 895 (tests + red teaming) · `yzhao062/catchbench`
(benchmark de pannes d'agents sur cycle complet) · `opencompass` ★7 660.

### 3 Feedback loop — *data flywheel / feedback loop*
> "Observability allows the human (*Near-the-loop*) or the system to give a signal
> (approbation/rejet, ajustement de poids ou de prompts). Ce signal alimente une boucle
> continuing learning. "

**Destination kit**
```
THE SIGNAL IS AN ENVELOPPED
├── approval.asked · gate.failed · lesson.written · budget.tick …
hmi/approvals/            LA VOIX DE L'HUMAIN (near-the-loop)
├── loop.py * 3 fix rounds → humain   [src: edmulraney workflows fix/ ×4]
└── review-verdict · owner-decides · post-verdict · record-fix-round [src: idem]
Book/lessons/ LESSON'S MEMORY
├── journal.md            * Human lessons
└── reflect.py            [src: tac-master adw reflect iso.py — self-reflection]
trace/exports/            * JSONL → boucle suivante (① re-alimente ③)
```
**Evidence**: `lesson.writen`/`approval.asked` events already exist in the
envelopes (§0.1 d`arborescence meta.md`) — signal is **already typed**, missing
only systematic writing (§4). `hmi/mint/` stamp the plant; `hmi/status lines/`
makes the state visible so that the human can judge.
**Candidats CSV** : `rohitg00/pro-workflow` ★2 972 ( self-correcting memory that
• 'tonydzi/claw-retro' (end of session retro)
· `tonydzi/compact-canon` (anti-effacement → la memory survit to la boucle).

### ④ Agents Évaluateurs / Classificateurs — *agents watching agents / Jev*
> "On a large scale, no human can read millions of trace tokens...
> ultra-fast and economical classifiers (such as Jev, laya and other models)
> or mirror models analyse the tracks continuously to assign a quality score,
> verify compliance and trigger readjustments or self-compaction. "

**Destination kit**
```
book/evaluators/          ★ NOUVEAU — le regard continu sur trace.db (voir §4)
book/autonomy/            L'ÉCHELLE A0→A4 + LES OUTILS DÉJÀ LÀ
├── levels.md             * range maturity scale (§3 below)
├── hyper-jev/            88 fichiers de skill [src: ten-levels — JE V, le classificateur
│                          quick quoted by mission, served to 137 app files]
├── ladder/ + apps/       images ×19 + apps ×137 [src: idem]
└── jev_claude/           [src: bravegeek/jev-claude — niveaux 5–9]
radar/daemon/ TRI IN CONTINUATION (other half of the eye)
└── dispatcher.py · classify_issue.py [src: tac-master + tac-6 — classification
of each entry before routing]
adapters/models/          LE ROUTAGE JEV→FORT (economy : classer cheap, agir fort)
└── fusion.mjs · openrouter ×4 · sssf ×5 rosters [src: disler/fusion-harness + swf + inkwell]
```
**Evidence**: `ten-levels` = **1 only skill `.claude/skills/hyper-jev` served to 137 files
d'app** → le pattern " un classificateur, mille usages " est already real ; `sssf` ×5 rosters
(`deepestseek`, `frontier`, `open-weights`, `top-speed`) = le routage cheap/fort existe ;
`tac-master` `dispatcher.py` classe en continu (poll 20 s).
**Candidats CSV** : `cloudflare/security-audit-skill` ★80 944 (audits **machine-verified**
= an assessor who produces evidence) · `seldonframe/reelier` ("Agents make claims,
Reelier writes receipts ') · `ifixai-ai/iFixAi` ★47 622 (audit d'agents, humain **ou
Officer**) · `openlaw/clawsweeper` (the officer examining the outcome of the officers).

### 5 The Isolated Sandbox - *agent sandbox / last line of defence*
> "The waterproof virtual environment that serves as the last defensive bulwark. It allows
> safe measurement of drifts or attempts to escape agents while the
> system runs and improves. "

**Destination kit**
```
kernel/sandbox/           BAC À SABLE D'ARBRES (worktree par usine)
├── orchestrator.py       [src: felipemm sandbox/ ×6 — worktree_git, rundb]
├── exe/                  [src: inkwell sandbox-exe-dev : exec, fleet, browser, vm]
├── mount/                [src: inkwell sandbox_mount/{host,guest}]
└── skill.py              [src: disler/agent-sandbox-skill]
book/damage_control/      LE GARDE-FOU PENDANT L'EXÉCUTION
├── pre_tool_use_guard.py [src: disler/claude-code-damage-control — interception
│                          AVANT chaque outil]
└── anti_loop.py          [src: joeyism/opencode-anti-loop — drift = infinite loop]
adaptors/runners/ WHO EXECUTE (local · docker · ssh · exe — construction waterproof)
deploy/docker/            isolation au niveau conteneur [src: swf + tac-master + felipemm]
```
**Evidence** : lexicon of the kit — *each plant works in its own isolated git tree —
nothing pollutes the trunk"*; `felipemm` sandbox has its own tests; `inkwell` exposes
exec/fleet/browser/**vm** (degrees of sealing); `swf` container = hermetic (ADR 0003
`hermetic-skills`).

---

## §3 — The flywheel in one diagram (where each element is inserted)

```
                 ┌──────────────────────────────────────────────────────┐
                 │              RSI / DATA FLYWHEEL META                │
                 │                                                      │
   ① TRACES ────▶│  trace/trace.db + exports/JSONL                      │
Promotional │ "Each execution generates an analysisable trace" │
                 └───────────────┬──────────────────────────────────────┘
                                 │
                                 ▼
   ④ ÉVALUATEURS ─▶ book/evaluators/ + hyper-jev + radar/classify
(regarder) "agents watching agents" : score, conformity, drift
                 ┌───────────────┴──────────────────────────────────────┐
                 │                                                      │
                 ▼                                                      │
   ② RÉCOMPENSE ─▶ book/reward/ + benchmarks/ + invariants/             │
(compare) "objective result deviation" (LOOP EXIT SCORE ↑) │
                 └───────────────┬──────────────────────────────────────┘
                                 │
                                 ▼
   ③ SIGNAL ────▶ envelopes: approval.asked · gate.failed · lesson.written
   (corriger)     hmi/approvals (humain) · book/lessons/reflect.py (auto)
                 ┌───────────────┴──────────────────────────────────────┐
                 │  the signal modifies prompts/rules/weights/roster ──────┼──▶ (back ①)
                 └──────────────────────────────────────────────────────┘

   ⑤ SANDBOX ───▶ kernel/sandbox + damage_control = LE DERNIER REMPART
(protect) any RSI experiments run DEDANS; any drift
(loop, escape, cost) is measured without damage
```

**Rule de fer** : aucun ajustement (③) n'est Implemented en dehors du sandbox (⑤) sans
preuve dans `trace/` (①) validated par un Evaluator (④) contre une fonction de reward (②).
→ C'est la traduction Operational de *" citation courte avec preuve * au niveau system.

---

## §4 — The holes to be filled (NEW Skeletal pieces)

Le squelette (`arborescence_meta.md`) owns ①③⑤ quasi complets et ②④ Half.
Trois feuilles manquantes, toutes sous `engines/book/` :

```
book/
├── scorers/                ★ ① — pose un score sur CHAQUE trace
│   ├── schema.sql          * ALTER : table traces(id, tool, tokens, latency, error, score…)
│   ├── score_run.py        * batch : export bed/JSONL → written scores/
│   └── scorers/            * a file = a measured notion
│       ├── success.py      [src: swf events/ (7 deterministic tasks)]
│       ├── cost.py         [src: swf egress + tac-master budget.py]
│       └── loop_exit.py    * LOOP_EXIT_SCORE (CSV corpus : NEAR→OUT mesurable)
│
├── reward/                 ★ 2 — the register of reward functions
│   ├── registry.yaml       * name, function, weighting, scope (ticket/factory/system)
│   ├── functions/          * success_rate · ui_similarity · satisfaction · lesson_rate
│   └── README.md           * "A reward without deterministic test = TODO"
│
└── evaluators/             ★ 4 — agents looking at agents
    ├── README.md           * rule: cheap & fast first (Jev), strong then
    ├── jev_evaluator.py    [src: ten-levels hyper-jev ×88 — classificateur continu]
    ├── mirror.py           * mirror model: compare trace 
    ├── receipts.py         [src: pattern reelier — claim → receipt sur chaque action]
    └── batch.py            * continuous mode: trace bed/ → written scores/ → triggers 3
```

**Écriture du signal (③) — Supplement existant** : `envelopes` a already les events ;
missing the **writer**: `book/lessons/reflect.py` (already published)
`lesson.writer` at each loop — a line to code, not a new folder.

---

## §5 — The RSI maturity scale (to be aligned with `book/autonomy/levels.md` A0→A4)

| Niveau | État | ① | ② | ③ | ④ | ⑤ | Kit correspondant |
|---|---|---|---|---|---|---|---|
| **A0** | Surveillance passive | logs | — | — | — | — | `status_lines/` seul |
| **A1** | Scored tracks | ✅ | partiel | — | — | ✅ | `trace/` + `scorers/` |
| **A2** | Boucle humaine (near-the-loop) | ✅ | ✅ | ✅ humain | — | ✅ | + `hmi/approvals/` + `benchmarks/` |
| **A3** | Évaluateurs automatiques | ✅ | ✅ | ✅ auto | ✅ | ✅ | + `evaluators/` (Jev sur trace.db) |
| **A4** | **RSI sous garde-fous** (out-the-loop) | ✅ | ✅ | ✅ | ✅ | **under the hand** | flywheel §3 closed, sandbox = last rampart |

**La mission du kit** : amener le system de A0 → A2 d'office (c'est le squelette delivered),
et rendre A3 → A4 **activables par les builders** (un agent qui lit `book/evaluators/README.md`
can connect an evaluator without touching the kernel — plug & play, contract P-2).

---

## §6 — What the mission is changing in practice

1. **`trace/` is no longer a journal, it is the raw material**: without `scorers/`, P-5
(single state) only serves to replay — with him, it serves to **learn**.
2. **Envelope events are the nervous**: `lesson.writen`, `approval.asked`,
`gate.failed`, `budget.tick` = the 4 signals of the flywheel, already typed (§0.1).
3. **Jev is not a gadget**: `hyper-jev` (88 files, 137 apps) + `dispatcher.py` +
   rosters sssf = the element ④ **existe en sources** ; il reste to l'assembler en
   `evaluators/batch.py` (le " lit trace.db → written scores → trigger ③ ").
4. ** Sandbox becomes RSI** laboratory: any self-improvement experiment
y turns; `damage control/pre tool use guard.py` intercepts drifts *during*
the measurement — exactly the *last line of defence* of the mission.
5. **A4 = out the loop**: maturity A4 of the book is the operational definition of the
   thesis *near → out the loop* — le KPI `LOOP_EXIT_SCORE` (CSV) en est la jauge.

---

**Corpus de preuve** : 21 audits (`audit_arbres/`) + CSV 10 285 repos
(`kit complete sources csv.md`) + mission RSI (this document). Updated Skeleton:
`arborescence_meta.md` → `book/{scorers,reward,evaluators}`.

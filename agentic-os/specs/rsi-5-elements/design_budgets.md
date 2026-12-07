# C4 — Budgets & Economy (`budget.*`)
### *The guard against autonomous loops: nothing turns without ceiling, nothing exceeds in silence*

**Status**: design (veto build). ** Depends on**: `design trace.md` (ledger in the
trace). **Contraint** : `design_autonomie.md` (pas de budget → plafond A2).
**Based on**: best-of-N score and then **economy ▼** · TSF2 strict budgets
(fixed) · awsF `core/src/quota/`
+ `traps/` · agentum bornes (6 dispatchers × 4 workers) · `adapters/models/openrouter-*.ts`
(prices already catalogued).

---

## §1 — Principes

1. **No budget, no autonomy**: any session that executes (A2+) carries a budget;
   l'absence de budget = plafond A2 (C1) et comportement = **fail-closed** (stop avant
expenditure, not after).
2. **Never quiet exceedance**: 80% = visible lamp, 100% = clean stop.
Overrun = bug = incident `budget.overrun` (−1 level, C1).
3. **Any spender has an account**: each LLM call / set of tools writes a line
**append-only** in the ledger of the trace — the truth of the balance comes from the journal,
Not a meter in memory.
4. **Cost is a data, not a surprise**: unit prices come from the catalogue
OpenRouter already integrated (`adapt/models/`) — otherwise conservative estimate.

## §2 — Les comptes (5 niveaux de plafond)

| Compte | Scope | Default | Qui le pose |
|---|---|---|---|
| `task` | 1 tâche / ticket | obligatoire pour A3 (C1) | claim de la tâche |
| `session` | 1 session agent | derived from the remaining task | le harness |
| `factory:day` | usine / jour civile | meta.toml `[budget]` | owner (HTL) |
| `machine:week` | machine / semaine | meta.toml global | humain |
| `project` | plafond absolu du projet | human, rarely affected | humain (HTL) |

*Precedence** (advertisement A2): `criteria/defaults < meta.toml < env META BUDGET * < flag
CLI < Team Ask (top-up)`. A top-up is a `budget.grant` event (HTL, plot).

## §3 — Units & Measurement

- **1 unit = 1 token** for counting; **1 unit cost = USD** for ceiling
**time = second wall-lock** for time budgets (TSF2).
- Each model response provides usage (input/output/cache) → line:
  `{ts, session, task, account, model, tokens_in, tokens_out, cost_usd, ms}`.
- Tools: Fixed cost configured (
- **Aggregates**: derived SQLite views (`spend today`, `spend task`) — read-only,
the truth = the journal (design trace).

## §4 — Mechanical (closest to call)

```
avant chaque appel LLM / lot d'outils :
  solde =Σ journal (compte courant + parents)          # lecture, pas de compteur volatil
  si solde ≥ 100%  → STOP : receipt budget_exhausted + event budget.exhausted
                      + level.-1 (C1) + Team Ask "top-up ? " (in conversation)
  si solde ≥ 80%   → lamp (status_line) + mention dans le prochain Executive summary de contexte
  sinon            → appel + Writing ligne ledger (even transaction logique : ledger
BEFORE visible effect — fail-closed on writing error)
```
- **Atomicity**: if ledger writing fails → no call (never expense not
drawn). It is the same reflex as "no receipt, no done".
- **Borne concurrence** (agentum): `factory:day` accounts are shared between
factory sessions — a dispatch costs the factory, not just the session.

## §5 — Économie comme signal (RSI + Best-of-N)

1. **Best-of-N**: the existing sorting (score ▼ then economy ✓) becomes **weighted by the
remaining budget** — a variant that blows the meter out of the classification
(receipt `jury` now carries `cost` per variant).
2. **Economic lessons**: `lesson.*` can carry "avert X tokens" → enters into the
context (C7): the machine also learns **where it costs**.
3. **Dashboard** (A6): cost per task/factory/level of autonomy — the metric that says
if " match the scale to the task" is true (L1 vs L3 actual cost compared).

## §6 — Exceedance: the exact choreography

| Étape | Action | Trace |
|---|---|---|
| 1 | stop atomique (fin de l'outil en cours, rien de neuf) | — |
| 2 | receive `budget exhausted` (account, threshold, spent, request) | `receipt.*` |
| 3 | −1 niveau (A3→A2, A2 reste A2 mais stop tâche) | `level.change` |
| 4 | Team Ask in conversation: " top-up / stop / re-scoped " | `decision.*` |
| 5 | if `stop`: task → `blocked` (not `failed` — this is not an agent failure) | `task.*` |

## §7 — Where it lives

```
trace/journal/…            ledger append-only (truth)     ← design_trace
trace/trace.db aggregation views (derived)
factory/meta.toll [budget] ceilings configured
engine/book/autonomy/criteria.json thresholds 80/100 % shared C1/C4
future : GET /v1/status → comptes + niveau (route 13 enrichie)
```

## §8 — DoD du design

- [ ] no model call path without prior balance verification
- [ ] ledger writing failure = failed call (fail-closed demonstrated)
- [ ] 5 accounts + precedence sliced; top-up = plotted HTL event
- [ ] choreography 100%: stop → receive → level → Ask → blocked, testable in simulation
- [ ] best-of-N reads the cost per variant (economy is no longer a bonus, it is a constraint)

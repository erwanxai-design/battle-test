# `trace` — Élément ① RSI : Télémétrie & Tracing

Module issu du design `design_trace.md` du **pack métafactory**
(`agentic-os/specs/rsi-5-elements/`), mission RSI 5 éléments.

## Tripode

| Composant | Rôle | Règle |
|---|---|---|
| **Journal** (`TraceJournal`) | Journal append-only JSONL = *source de vérité* | écriture uniquement |
| **Enveloppe** (`EventEnvelope`) | Une ligne = un événement, chaîné par `prev_hash` (SHA-256) | tamper-evident |
| **Index** (`TraceIndex`) | Cache dérivé, reconstituable à 100% du journal | si il ment, on le reconstruit |

## Invariants testés (`invariants.rs`)

1. **append-only** — jamais de UPDATE/DELETE sur le journal.
2. **un seul writer** par machine — `TraceJournal` est le seul point d'écriture.
3. **idempotencyKey** obligatoire — retry = une seule ligne (déduplication).
4. **pas d'état vivant en git** — le journal est exporté, non committé.
5. **index 100% reconstruisible** — drop + rebuild = réponses identiques.

## Usage

```rust
use trace::{TraceJournal, Actor, BudgetSnapshot};

let mut journal = TraceJournal::open("trace/journal.jsonl")?;
let actor = Actor { session: "s_1".into(), role: "worker".into(), level: "A2".into() };
journal.record(
    "tour",
    &actor,
    "task.done",
    serde_json::json!({"task": "t1"}),
    "idem_1",
    BudgetSnapshot { task_spent_usd: 0.12, remaining_pct: 61 },
)?;
assert!(journal.verify_chain());
```

## Scorers (`scorer.rs`)

`TraceScorer` évalue une trace selon une pondération déterministe :
- chaîne intacte : 30%
- taux de succès (task.done vs task.failed) : 40%
- coût par succès : 20%
- densité : 10%

C'est la **fonction de réussite** (élément ②) nourrie par la télémétrie
(élément ①) — la matière première du flywheel RSI.

## Taxonomie (`events.rs`)

Les 11 préfixes du design : `task · claim · receipt · budget · level ·
decision · lesson · factory · mailbox · lease · sys`.

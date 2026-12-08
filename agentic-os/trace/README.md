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

## Preuves d'intégrité Merkle (`merkle.rs`)

La chaîne `prev_hash` répond à « **cette ligne** n'a pas bougé ». Elle ne répond
pas à deux questions qu'un auditeur se pose :

1. **« La ligne #42 est-elle dans ce journal ? »** — sans relire les 10 000 autres.
2. **« Le journal d'aujourd'hui contient-il vraiment celui d'hier ? »** — ou
   a-t-il été **réécrit de zéro** ? (Une réécriture complète avec des clés
   d'idempotence neuves produit une chaîne `prev_hash` parfaitement valide.)

D'où un arbre de Merkle append-only **RFC 9162 §2.1**, sans dépendance
supplémentaire (`sha2` suffit).

```rust,ignore
use trace::merkle::{leaf_hash, verify_inclusion};

// 1. Épingler une tête (taille + racine) — c'est ce qu'on publie.
let tete = journal.tree_head();
println!("{}", tete.to_json());

// 2. Prouver qu'une ligne est dans ce journal, en O(log n).
let preuve = journal.inclusion_proof(3).expect("ligne existante");
let feuille = leaf_hash(journal.entries()[3].to_line().as_bytes());
assert!(verify_inclusion(&preuve, &feuille, &tete.root_hash));

// 3. Prouver que le journal n'a pas été réécrit depuis l'épinglage.
assert!(journal.extends(&tete_le_mois_dernier));
```

### Définitions (RFC 9162 §2.1.1)

```text
MTH({})      = SHA-256()                       arbre vide
MTH({d0})    = SHA-256(0x00 || d0)             feuille  (préfixe 0x00)
MTH(D_n)     = SHA-256(0x01 || MTH(D[0:k]) || MTH(D[k:n]))   nœud (0x01)
```

`k` est **la plus grande puissance de deux strictement inférieure à n**. La
séparation de domaine `0x00`/`0x01` empêche une feuille de se faire passer pour
un nœud (seconde préimage).

### Ce que l'arbre ne fait pas

- Il ne **remplace** pas `prev_hash` : les deux sont complémentaires.
- Il ne **signe** rien : une racine publiée par un attaquant n'a aucune valeur
  tant qu'elle n'est pas épinglée hors de son contrôle. Ce module fournit la
  preuve, pas l'ancre de confiance.
- Il n'**efface** pas les anciennes racines : `extends()` suppose que vous avez
  conservé la tête précédente.

### Vérifié par

- `merkle.rs` — 17 tests, dont un balayage exhaustif des couples `(n, m)` pour
  `n ≤ 33` sur l'inclusion **et** la cohérence, et des **vecteurs de référence**
  calculés par une implémentation indépendante (Python `hashlib`).
- `journal.rs` — 10 tests : preuve sur un journal réel, détection d'un journal
  réécrit de même longueur (**le cas que `verify_chain()` ne voit pas**),
  refus d'un journal rétréci, survie de la tête à un rechargement.

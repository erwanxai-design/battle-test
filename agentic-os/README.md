# Agentic OS — Méta-Matryoshka Unifiée

**Projet unique** fusionnant les éléments les plus pertinents et performants des
3 builds testés (`os-test-1`, `os-test-2`, `os-test-3`), orienté
**RSI Out-The-Loop** (Amélioration Récursive de Soi sans intervention humaine)
et *out-the-loop engineering*.

> Le système RSI rend des **verdicts signés et immuables** sans s'impliquer
> dans la boucle d'exécution cognitive. L'Axiome est le juge hors-boucle ;
> le Kernel et les Arènes sont la boucle évolutive, pilotée mais non autoritaire.

---

## Architecture : poupées russes imbriquées

```
┌─────────────────────────────────────────────────────────────────┐
│ NIVEAU 0  AXIOME  [Rust, immuable]                              │
│  Juge / géolier. Landlock ABI2 + seccomp + Proxy FD LLM +       │
│  verdicts Ed25519 signés + audit AST anti-backdoor.             │
│  Sources : build3 (confinement) + build2 (preuves signées)       │
├─────────────────────────────────────────────────────────────────┤
│ NIVEAU 1  KERNEL ÉVOLUTIF [Rust, mutable]                      │
│  Routeur atomique (ArcSwap) + cristallisation Wasm réelle       │
│  (wasmi/wat) + scheduler budgets + evaluator Pareto signés.     │
│  Sources : build2 (cristallisation Wasm + méta-boucle)          │
├─────────────────────────────────────────────────────────────────┤
│ NIVEAU 2  ARÈNES [Rust]                                         │
│  - arenas_evo : logique pure testée (49 tests)                  │
│    2A Tournoi (fitness Pareto) · 2B Spéciation (graphe DAG) ·   │
│    2C Red/Blue (Elo, chaos MitM, archive régression)            │
│  - arenas : démos intégrées & confinées (tournois réels,        │
│    spéciation Git worktrees)                                     │
│  Sources : build1 (logique dense) + build3 (démos réelles)      │
├─────────────────────────────────────────────────────────────────┤
│ NIVEAU 3  MÉTA-BOULOCLE [Rust]                                  │
│  Orchestration conditionnelle : cristallisation → tournoi →     │
│  spéciation → red/blue → verdict final (Jalon 6).               │
│  Sources : build2 (méta.rs)                                      │
└─────────────────────────────────────────────────────────────────┘
```

## Crate fusionné

| Crate              | Rôle                         | Source principale      |
|--------------------|------------------------------|------------------------|
| `axiom`            | Niveau 0 : juge/géolier       | build 3 + build 2      |
| `kernel`           | Niveau 1 : noyau évolutif     | build 2                |
| `arenas`           | Niveau 2 : démos intégrées    | build 3                |
| `arenas_evo`       | Niveau 2 : logique pure testée| build 1 (fusion 2A/2B/2C) |
| `topology-contract`| Contrat déclaratif (topologie)| build 2                |
| `trace`            | Élément ① RSI : journal + index + replay (D5) | pack metafactory |
| `rsi`              | Éléments ②③④⑤ : reward, feedback, évaluateurs, sandbox | pack metafactory |
| `control`          | Politiques C1/C3/C4/B1 : budgets, autonomie, Team Ask, usines | pack metafactory (Phase 3) |

### Spécifications et feuille de route

| Dossier | Contenu |
|---|---|
| `specs/rsi-5-elements/` | Mission RSI (5 éléments) + 3 designs en **anglais** (miroir EN du pack) |
| `specs/metafactory-design/` | Corpus de design META en **français** (13 docs, provenance SHA-256 dans `SOURCE.md`) : trace, budgets, autonomie, Team Ask, cycle de vie des usines, DoD/drills, config, erreurs, mailbox, projection, API |
| `specs/metafactory-design/ROADMAP.md` | Feuille de route du projet (phases 3→7), constat de départ et critères d'acceptation |

> Sélection de l'inbox (2026-12-07) : `pack_construction_metafactory` est le projet retenu pour la
> phase suivante — voir `../INBOX_INVENTAIRE.md` §3.

## Statistiques

- **~5 560 lignes de Rust** (hors `trace`, `rsi`, `control`)
- **97 tests unitaires** (arènes + kernel) + **113 tests** `trace`/`rsi`/`control`
- **7 bins exécutables** (`axiom`, `kernel`, `agentic-crystallize`, `agentic-meta`,
  `agentic-red-blue`, `agentic-speciation`, `arenas` + 3 démos `arenas_evo`)
- **6 crates** dans un workspace unifié

## Points forts de la fusion

### 1. Axiome — verdicts signés et immuables (out-the-loop)
- **Confinement exécuté** : Landlock ABI 2 + seccomp (blocage des sockets,
  clone/fork, truncate) + rlimits (BUILD 3).
- **Gardien d'intégrité** : hash SHA-256 compilé en dur du golden benchmark
  (BUILD 1 + 3). Toute altération bloque le démarrage.
- **Preuves signées Ed25519 vérifiables** : chaque verdict porte le hash de
  l'agent, de l'axiome, du benchmark, le budget, le chaos, la politique
  et la topologie (BUILD 2 `evaluator`).
- **Audit AST** anti-backdoor pour les PRs Rust (BUILD 3 `ast_guard`).
- **Juge intégré** (`arena_judge`) : proxy FD, verdict signé, mode confiné.

### 2. Kernel — cristallisation Wasm réelle + méta-boucle
- **Cristallisation Wasm** : skill `arithmetic.wat` compilé et exécuté via
  **wasmi** avec métrique de fuel, sans imports, sans WASI (BUILD 2).
  Shadow de 96 cas contre un référence Python de confiance.
- **Router atomique ArcSwap** : promotion/retrait du champion sans lock.
- **Scheduler à budgets stricts** (`Budget`) + **scheduler à arènes**
  (40/35/25 % tokens) pour le Niveau 2.
- **Évaluateur Pareto signés** : sélection qualité→coût→latence, preuves
  vérifiables (BUILD 2 `evaluator`).
- **Méta-boucle conditionnelle** (`meta.rs`) : chaque phase doit explicitement
  passer (Jalon 6).

### 3. Arenas — logique dense testée + démos réelles
- **`arenas_evo`** (BUILD 1, 49 tests) :
  - **2A** : fitness Pareto qualité/coût, époque élitisme, cross-pollination.
  - **2B** : graphe cognitif DAG, mutations guidées par hypothèses,
    règles PROMOTE/NICHE/EXTINCT + pénalité anti-bloat.
  - **2C** : classement Elo, Proxy de Chaos MitM (7 fautes), archive de
    régression + condition anti-paranoïa `passed_legacy_tests`.
- **`arenas`** (BUILD 3, démos réelles/confinées) :
  - Tournoi intégré local avec juge signé + confinement optionnel.
  - Spéciation réelle via **worktrees Git** isolés (branches `spec-gen{N}`).
  - Red/Blue jouet avec tests effectifs de rejet et non-régression.

## Couche de vie — `vault/` (Obsidian, v0.1)

Le workspace embarque **`vault/`**, le vault Obsidian de l'OS (couche de vie /
OS personnel), hors du workspace Cargo (`members` explicite, aucun impact Rust) :

- **Socle : ICOR for Life 3.0.3** — dossiers `00 Inbox` → `11 Databases`,
  `_System/` (schéma, templates, outils), `.obsidian/` (14 plugins ICOR),
  skills `.agents/skills/`, règles dans `vault/AGENTS.md`.
- **Module : Superfounder Global OS 7.0.1** (`vault/12 Superfounder/`) —
  13 personas dirigeants, 44 skills GTM/prospection, orchestrateur
  (`python3 "12 Superfounder/scripts/orchestrator.py" list|validate`),
  intégralité du noyau partagé.
- **Ponts IA** : `vault/AGENTS.md` (section « Vault v0.1 », routage vie perso ↔
  business) et `vault/CLAUDE.md`.
- **Provenance** : SHA-256 des deux archives sources et règles de fusion dans
  `vault/12 Superfounder/SOURCE.md` ; suivi dans `../legacy/INTEGRATIONS.md`.

## Usage

```bash
# Tests
cargo test --workspace

# Niveau 0 : Axiome (juge + confinement)
cargo run -p axiom

# Niveau 1 : Kernel (tournoi atomique)
cargo run -p kernel

# Niveau 1 : Cristallisation Wasm réelle
cargo run -p kernel --bin agentic-crystallize

# Niveau 1 : Méta-boucle (Jalon 6)
cargo run -p kernel --bin agentic-meta

# Niveau 2 : Arènes intégrées / confinées / réelles
cargo run -p arenas            # simulation locale
cargo run -p arenas -- --integrated
cargo run -p arenas -- --confined
cargo run -p arenas -- --real
cargo run -p arenas -- --speciation

# Niveau 2 : démos logique pure (arenas_evo)
cargo run -p arenas_evo --bin tournament_demo
cargo run -p arenas_evo --bin speciation_demo
cargo run -p arenas_evo --bin red_blue_demo

# Politiques de contrôle (C1/C3/C4/B1) : budgets, autonomie, Team Ask, usines
cargo run -p control --bin meta-control
```

## Variables d'environnement

- `AXIOM_BENCH`, `AXIOM_AGENT_BIN`, `AXIOM_AGENT_ARG`, `AXIOM_TOKEN_BUDGET`
- `AXIOM_ENFORCE_FS` (Landlock), `AXIOM_ENFORCE_NET` (CLONE_NEWNET)
- `AXIOM_AUDIT_SRC` (audit AST), `AXIOM_TOPOLOGY_FILE`
- `AXIOM_STRATEGY`, `AXIOM_EPOCH_ID`, `AXIOM_BUDGET`, `AXIOM_MAX_CALLS`,
  `AXIOM_TIMEOUT_MS`, `AXIOM_CHAOS`, `AXIOM_BLUE_POLICY`
- `LLM_PROXY_FD` (cordon ombilical agent ↔ Axiome)

## Orientation RSI Out-The-Loop

1. **Immutabilité de la décision** : l'Axiome signe les verdicts ; le Kernel
   ne peut pas les altérer (preuves vérifiées par `evaluator::verify`).
2. **Auto-amélioration contrôlée** : spéciation (2B) et cristallisation (Kernel)
   produisent de nouvelles topologies/skills **en isolement** (branches Git,
   shadow Wasm) avant toute promotion.
3. **Condition anti-paranoïa** : un patch est rejeté s'il régresse les tests
   legacy (2C `passed_legacy_tests`).
4. **Méta-boucle explicite** : le verdict final (Jalon 6) exige que toutes les
   phases passent, avec dispatch réel (`meta.rs`).

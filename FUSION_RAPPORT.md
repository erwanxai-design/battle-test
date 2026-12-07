# Rapport de Fusion — Agentic OS Unifié (RSI Out-The-Loop)

Fusion des 3 builds (`os-test-1`, `os-test-2`, `os-test-3`) en **un projet unique**,
le plus performant et pertinent, orienté **RSI Out-The-Loop** (Amélioration
Récursive de Soi hors-boucle) et *out-the-loop engineering*.

Le projet résultant est livré dans **`agentic-os/`** (workspace Rust unifié).

---

## 1. Objectif retenu

Produire un système où :
- le **RSI** (récursive self-improvement) se produit **sans intervention humaine**
  et **hors de la boucle d'exécution cognitive** ;
- les **verdicts sont signés et immuables** (l'Axiome est le juge hors-boucle) ;
- l'**auto-amélioration** (spéciation, cristallisation) se fait **en isolement**
  (branches Git, shadow Wasm) avant toute promotion ;
- aucune **régression** n'est acceptée (condition anti-paranoïa).

## 2. Analyse comparative → choix de fusion

Rappel des résultats comparatifs (rapport `BATTLE_TEST_RESULTAT.md`) :
- **Maturité/exécution :** Build 2 > Build 3 > Build 1
- **Clarté/tests :** Build 1 > Build 3 > Build 2

La fusion prend **le meilleur de chaque build** :

| Composant | Build source | Choix justifié |
|---|---|---|
| **Axiome** (Niveau 0) | 3 (confinement) + 2 (preuves signées) + 1 (gardien intégrité) | Le build 3 a le confinement **exécuté** (Landlock ABI2 + seccomp) ; le build 2 apporte les **preuves Ed25519 vérifiables** (budget/chaos/topologie) ; le build 1 le gardien SHA-256 du golden benchmark. |
| **Kernel** (Niveau 1) | 2 | Le build 2 a la **cristallisation Wasm réelle** (wasmi/wat, 96 cas shadow) + routeur ArcSwap + scheduler/budgets + évaluateur Pareto signés + méta-boucle (Jalon 6). Le plus riche. |
| **Arènes** (Niveau 2) | 1 (logique pure) + 3 (démos réelles) | Le build 1 a la **logique dense et testée** (49 tests : fitness Pareto, graphe DAG, Elo, chaos MitM, archive régression). Le build 3 apporte les **démos réelles/confinées** (tournoi local, spéciation via worktrees Git). |
| **Méta-boucle** (Niveau 3) | 2 | Boucle unificatrice conditionnelle (Jalon 6). |

## 3. Architecture du projet unifié

Poupées russes imbriquées en 4 niveaux :

```
NIVEAU 0  AXIOME        [Rust, immuable]  — juge/géolier, verdicts signés
NIVEAU 1  KERNEL ÉVOLUTIF [Rust, mutable] — routeur atomique + cristallisation Wasm
NIVEAU 2  ARÈNES        [Rust]            — 2A Tournoi · 2B Spéciation · 2C Red/Blue
NIVEAU 3  MÉTA-BOULOCLE [Rust]            — orchestration RSI out-the-loop
```

### Crate `axiom` — verdicts signés et immuables
- **Confinement exécuté** : Landlock ABI 2 + seccomp (blocage des sockets,
  clone/fork, truncate) + rlimits.
- **Gardien d'intégrité** : hash SHA-256 compilé en dur du golden benchmark.
  Toute altération bloque le démarrage.
- **Preuves signées Ed25519** : chaque verdict porte le hash de l'agent,
  de l'axiome, du benchmark, le budget, le chaos, la politique, la topologie.
- **Audit AST** anti-backdoor pour les PRs Rust.
- **Juge intégré** (`arena_judge`) : proxy FD, verdict signé, mode confiné.

### Crate `kernel` — cristallisation Wasm réelle + méta-boucle
- **Cristallisation Wasm** : skill `arithmetic.wat` compilé et exécuté via
  **wasmi** avec métrique de fuel, sans imports, sans WASI.
  Shadow de 96 cas contre un référence Python de confiance.
- **Router atomique ArcSwap** : promotion/retrait du champion sans lock.
- **Scheduler à budgets stricts** (`Budget`) + **scheduler à arènes**
  (40/35/25 % tokens) pour le Niveau 2.
- **Évaluateur Pareto signés** : sélection qualité→coût→latence.
- **Méta-boucle conditionnelle** (`meta.rs`) : chaque phase doit explicitement
  passer (Jalon 6).

### Crate `arenas` — démos réelles/confinées (build 3)
- Tournoi intégré local avec juge signé + confinement optionnel.
- Spéciation réelle via **worktrees Git** isolés (branches `spec-gen{N}`).
- Red/Blue jouet avec tests effectifs de rejet et non-régression.

### Crate `arenas_evo` — logique pure testée (build 1, fusion 2A/2B/2C)
- **2A** : fitness Pareto qualité/coût, époque élitisme, cross-pollination.
- **2B** : graphe cognitif DAG, mutations guidées par hypothèses,
  règles PROMOTE/NICHE/EXTINCT + pénalité anti-bloat.
- **2C** : classement Elo, Proxy de Chaos MitM (7 fautes), archive de
  régression + condition anti-paranoïa `passed_legacy_tests`.

## 4. Statistiques du projet unifié

- **6 crates** dans un workspace Cargo unifié
- **~5 560 lignes de Rust**
- **97 tests unitaires**
- **7 bins exécutables**
- 80 fichiers (code + assets)

## 5. Corrections d'intégration appliquées

La fusion n'était pas une simple copie : les APIs et formats des builds
divergents. Les adaptations suivantes ont été nécessaires :

1. **Format de la suite de benchmark** : le `runtime.rs` du kernel (build 2)
   attendait un tableau JSON ; la suite unifiée (build 3) est un objet
   `{tasks:[]}`. Le runtime a été adapté pour compter les tâches depuis
   `tasks`.
2. **Scheduler à arènes** : le kernel build 2 a un `Scheduler` à `Budget` ;
   les arenas build 3 utilisent un `Scheduler::new(u64)` à slots d'arènes
   (`charge`, `remaining(arena)`). Ce second scheduler a été ajouté au
   kernel sous le module `arena_scheduler`, sans casser le scheduler
   `Budget`. Les arenas pointent vers `kernel::arena_scheduler`.
3. **Imports** : le package build 2 `agentic-kernel` a été renommé en
   `kernel` ; tous les `use agentic_kernel::` ont été remplacés par
   `use kernel::` (lib + 4 bins).
4. **Chemins relatifs** : les démos `arenas_evo` pointaient vers
   `../../genome` (crates imbriqués) ; recalculés en `../genome`.
5. **Chemin de l'agent** : le runtime lit `agent.py` à la racine (build 2),
   cohérent avec les bins `agentic-*`.

## 6. Assets unifiés

- `golden_benchmarks/suite.json` (build 3, hash `b2e3af…` vérifié par l'Axiome)
- `golden_benchmarks/skill_cases.json` (build 2, 96 cas de shadow Wasm)
- `genome/crystallized/arithmetic.wat` (build 2, skill Wasm réel)
- `genome/skills/arithmetic.py` (référence Python)
- `golden_regression/proxy_attacks.json` (corpus Red/Blue)
- `agent.py`, `agents/agent.py` (agents de test)
- `contracts/topology/src/lib.rs` (contrat topologie)
- `arenas/2a_tournament/`, `2b_speciation/`, `2c_red_blue/` (configs, agents,
  benchmarks locaux, rapports du build 3)

## 7. Orientation RSI Out-The-Loop

1. **Immutabilité de la décision** : l'Axiome signe les verdicts ; le Kernel
   ne peut pas les altérer (preuves vérifiées par `evaluator::verify`).
2. **Auto-amélioration contrôlée** : spéciation (2B) et cristallisation
   (Kernel) produisent de nouvelles topologies/skills **en isolement**
   (branches Git, shadow Wasm) avant toute promotion.
3. **Condition anti-paranoïa** : un patch est rejeté s'il régresse les tests
   legacy (2C `passed_legacy_tests`).
4. **Méta-boucle explicite** : le verdict final (Jalon 6) exige que toutes
   les phases passent, avec dispatch réel (`meta.rs`).

## 8. Limite connue — compilation

**Le toolchain Rust n'était pas accessible** dans ce sandbox (nettoyé entre
sessions, `apt` impossible sans root, `static.rust-lang.org` /
`sh.rustup.rs` / crates.io tous bloqués). Le projet a donc été **construit
complet et cohérent** (structure, imports, signatures, assets vérifiés
statiquement) mais **`cargo build` / `cargo test` n'ont pas pu être exécutés**.

Pour compiler et tester (sur une machine avec Rust ≥ 1.85 et accès crates.io) :

```bash
cd agentic-os
cargo test --workspace
cargo build --workspace
```

Les dépendances externes nécessaires : `ed25519-dalek`, `sha2`, `rand`,
`serde`, `serde_json`, `landlock`, `libc`, `syn`, `anyhow`, `arc-swap`,
`wasmi`, `wat`.

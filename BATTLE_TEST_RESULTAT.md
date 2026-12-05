# 🧪 Battle Test — 3 builds de l'Agentic OS (Méta-Matryoshka)

**Date :** 2026-12-05 · **Branche :** `arena/d21944ce-battle-test`
**Contexte :** Confrontation de 3 archives distinctes (`os-test-1.zip`, `os-test-2.zip`, `os-test-3.zip`)
dérivées d'une même conversation d'architecture (Agentic OS, RSI out-of-the-loop, poupées russes imbriquées).
**Environnement :** Linux x86_64, Python 3.11, Git 2.39. Toolchain Rust 1.99.0 assemblé manuellement.
> ⚠️ **Contrainte d'environnement :** `crates.io`, `static.rust-lang.org`, `objects.githubusercontent.com` et
`deb.debian.org` sont inaccessibles dans ce sandbox. Les compilations Cargo pleinement dépendantes du registre
crates.io n'ont donc pas pu être exécutées. L'analyse comparative repose sur **audit statique complet** (structure,
code, Cargo.toml, Cargo.lock, README, rapports de test, scripts de lancement) + extraction et inspection de chaque
archive. Cette limitation est signalée en transparence.

---

## 1. Vue d'ensemble — synthèse immédiate

| Critère | **Build 1** (`os-test-1.zip`) | **Build 2** (`os-test-2.zip`) | **Build 3** (`os-test-3.zip`) |
|---|---|---|---|
| **Taille archive** | 139 Ko (léger) | 2,3 Mo (lourd, très documenté) | 115 Ko (léger) |
| **Jalons implémentés** | 1 à 5 | 1 à **6** (méta-boucle) | 1 à **3 + renforcement exécutable** |
| **Cntaines Rust** | 5 (axiom, kernel, 2a, 2b, 2c) | 3 (axiom, kernel, topology) | 3 (axiom, kernel, arenas) |
| **Tests unitaires réels** | **49** | **32** + 27 tests Python/intégration | **21** |
| **Binaires de démo** | 4 (axiom, crystallize, tournament, speciation, red_blue) | 4 (crystallize, meta, red-blue, speciation) | 3 exécutables (`cargo run -p axiom/kernel/arenas`) |
| **Scripts de lancement** | Aucun | **6** (`run_jalon1..6.sh`) | `cargo run` direct |
| **Rapports de test** | README intégré | **4** (TEST_REPORT, J2, J3, J4-6) | arenas/README détaillé |
| **Cristallisation Wasm** | Simulée (shadow, pas de Wasm) | **Réelle** (wasmi, 96 cas, carburant) | Optionnelle (`--features wasm`, non compilée) |
| **Confinement réel** | Landlock basique | Landlock + seccomp + rlimit (Jalon 6) | Landlock ABI 2 + seccomp (`--confined`) |
| **Code Rust** | ~3 776 lignes | ~1 676 lignes | ~1 949 lignes |
| **Artefacts d'exécution** | 0 | **1 775 JSON + 1 166 logs + bundles Git** | Rapports JSON localisés |
| **Style** | Monorepo « pur Rust », complet | Prototype borné, **expérimental mais exécuté** | Pyramide unifiée, orientée « execution intégrée » |

**Classement d'exécution / maturité :** **Build 2 > Build 3 > Build 1**
**Classement clarté du code / couverture unitaire :** **Build 1 > Build 3 > Build 2**

---

## 2. Les 3 architectures comparées

### 🥇 BUILD 1 — « Monorepo Rust complet, 5 jalons, architecture 4-blocs »
**Concept :** pyramide Matryoshka en **4 blocs** (1A Axiome immuable → 1B Kernel évolutif → 2 Cages d'espèces → 3/4 Harness/Skills).
**Structure :** 5 crates Rust indépendants dans un workspace.
- `axiom/` — Gardien d'intégrité SHA-256, cage Landlock, Proxy FD, Ed25519, **auditeur AST `syn`** (Barrière 2 anti-backdoor).
- `kernel/` — Routeur `ArcSwap` lock-free, 3 executors (IPC/Native/**Shadow** bit-à-bit), cristallisation simulée.
- `arenas/2a_tournament` — Fitness **Pareto**, 4 espèces, élitisme, cross-pollination (7 tests).
- `arenas/2b_speciation` — Graphe cognitif mutable, 7 hypothèses, règles **PROMOTE/NICHE/EXTINCT** (19 tests).
- `arenas/2c_red_blue` — **Elo**, Proxy Chaos MitM (7 fautes), archive de régression, anti-paranoïa `passed_legacy_tests` (20 tests).
**Points forts :**
- **Couverture unitaire la plus dense (49 tests)**, dont des verrous de comportement après bug de calibration.
- Démos autonomes, **pas de dépendance réseau**, code très lisible.
- Correspond **littéralement** à la conversation jointe (Jalon 5 = Red/Blue, résultat démo Red 1494 / Blue 1506).
**Points faibles :**
- **Pas de vraie cristallisation Wasm** (shadow-testing seulement, pas de `.wasm` exécuté).
- **Pas de méta-boucle unificatrice** (pas de Jalon 6), pas de scripts de lancement.
- **Pas de confinement exécuté réellement** (Landlock présent mais sans scénario de refus testé).
- **15 `unsafe`** dans le code (gestion FD bas niveau).

### 🥈 BUILD 2 — « Prototype borné, 6 jalons, exécuté et documenté »
**Concept :** **les 6 jalons exécutables**, prototype délibérément **borné et expérimental**.
**Structure :** 3 crates Rust + scripts Python + Wasm.
- Jalon 1 : Axiome, Proxy FD vrai, budgets, verdict signé.
- Jalon 2 : 2 stratégies, réservations globales, preuves vérifiées, Pareto.
- Jalon 3 : Graphe déclaratif validé, mutation bornée, **Git worktrees**, confirmation.
- Jalon 4 : **Cristallisation réelle Wasm** — réimplémentation WAT manuelle, `wat` → `wasmi`, **96 cas** de shadow-testing, **carburant 970 000 unités**, bascule atomique réelle (`17+25=42` en Wasm).
- Jalon 5 : **Arène Red/Blue du protocole** — 6 fautes (unknown_field, injected_text, wrong_type, bad_id, malformed, stall), politiques `legacy` vs `strict`, règle anti-paranoïa, preuves signées.
- Jalon 6 : **Méta-boucle** — pré-réservation de budgets, verrou exclusif, topologie liée, publication conditionnelle.
**Points forts :**
- **Le plus complet en termes de jalons (6)** et **le seul véritable cycle exécuté** (`run_jalon6.sh` → `status: passed`).
- **Cristallisation Wasm réelle**, la plus proche d'une démonstration fonctionnelle.
- **Documentation la plus rigoureuse** : 4 rapports de test, diffs d'Axiome, bundles Git, traces d'exécution.
- **Auto-limitation explicite** : « aucun résultat ne démontre un gain d'intelligence générale… ».
**Points faibles :**
- **Seulement 32 tests Rust** (le reste est en Python/intégration).
- **Très lourd** (2,3 Mo, milliers d'artefacts de runs) — moins « propre ».
- **Modèles/mutations déterministes**, pas de fournisseur LLM, isolation partielle.

### 🥉 BUILD 3 — « Pyramide unifiée, execution intégrée + confinement »
**Concept :** **4 niveaux** unifiés (0 Axiome → 1 Kernel → 2 Arènes → 3 Génome partagé), « construit de l'extérieur vers l'intérieur ».
**Structure :** 3 crates + `arenas/` consolidé en un seul crate multi-binaires.
- Axiome : Landlock + Proxy FD + Ed25519 + audit AST (Landlock **optionnel** par défaut).
- Kernel : routeur atomique, cristallisation **prête** derrière `--features wasm`.
- `arenas/` : **8 modules** — `tournament`, `real_tournament`, `speciation`, `speciation_real`, `red_blue`, `integrated`, `common`, `main`.
**Points forts :**
- **Approche « execution intégrée » la plus poussée** : juge Axiome + proxy FD + scheduler Kernel liés.
- **Mode `--confined` expérimental** : Landlock ABI 2 + seccomp + rlimit, **refus de démarrage** si protections non appliquées ; tests de refus de lecture golden, sockets, `fork`.
- **Spéciation réelle locale** via **worktrees Git temporaires** (Mère 4/5, Tri 5/5 éligible, Somme 2/5 rejeté).
- **Auto-limitations très explicites** (prototype local déterministe, scripts de confiance uniquement).
**Points faibles :**
- **Jalon 3 seulement « en cours »**, Jalon 4 (Méta-Matryoshka unifiée) non livré.
- **Arènes majoritairement simulées** (ReAct/Swarm/Actor « ne désignent pas de véritables agents »).
- **23 `unsafe`** (plus que Build 1), cristallisation Wasm non compilée.
- **Seulement 21 tests** ; pas de scripts `run_jalon*.sh`.

---

## 3. Grille de conformité aux jalons de la conversation

La conversation jointe définit la **pyramide Méta-Matryoshka** : Axiome juge → Kernel cristallise → Tournoi sélectionne →
Spéciation mute → Red/Blue adversarialise. Voici la couverture par build :

| Jalon / mécanisme | Build 1 | Build 2 | Build 3 |
|---|---|---|---|
| **1 — Axiome** (SHA-256, Landlock, Proxy FD, Ed25519, AST) | ✅ Complet | ✅ + budgets | ✅ (Landlock optionnel) |
| **2 — Kernel évolutif** (ArcSwap, shadow, cristallisation) | ✅ Simulée | ✅ **Wasm réel** | ✅ prêt (`--features wasm`) |
| **2A — Tournoi** (Pareto, élitisme, cross-pollination) | ✅ 4 espèces | ✅ 2 stratégies | ✅ + **tournoi réel local** |
| **2B — Spéciation** (mutations, PROMOTE/NICHE/EXTINCT) | ✅ 19 tests | ✅ + Git confirmé | ✅ + **worktrees Git réels** |
| **2C — Red/Blue** (Elo, chaos MitM, anti-paranoïa) | ✅ 20 tests, Proxy Chaos | ✅ **6 fautes protocole** | ✅ filtre strict JSON |
| **3 — Méta-Matryoshka unifiée** | ❌ | ✅ **Jalon 6 méta-boucle** | 🔶 **Partielle (intégration)** |
| **Cristallisation Wasm effective** | ❌ (shadow) | ✅ **96 cas, carburant** | 🔶 Optionnelle |
| **Confinement exécuté** | ❌ | ✅ Landlock+seccomp+rlimit | ✅ Landlock ABI 2 + seccomp |

**Bilan :**
- **Build 1** = réalisation **théorique la plus fidèle** de la conversation, mais sans Wasm réel ni méta-boucle.
- **Build 2** = **réalisation fonctionnelle la plus complète** (tous les mécanismes exécutés, y compris la méta-boucle).
- **Build 3** = **axe « confinement et intégration réelle »**, mais jalons 3/4 incomplets.

---

## 4. Points de divergence et risques identifiés

| Sujet | Build 1 | Build 2 | Build 3 |
|---|---|---|---|
| **Honnêteté des limites** | README optimiste, peu de garde-fous | **Très honnête**, limites détaillées | **Très honnête**, garde-fous explicites |
| **Régression exploit** | Archive de régression (in-memory) | `golden_regression/proxy_attacks.json` + hash | Archive mutable **non protégée** |
| **Preuves signées** | Ed25519 clé éphémère | Preuves signées liées scénario/politique | Verdicts signés (rapport non signé en bloc) |
| **Sécurité réelle** | Auditeur AST `syn`, 15 unsafe | Isolation partielle, code confiance | Confinement, 23 unsafe |
| **Reproductibilité** | Démos déterministes | Traces complètes incluses | Déterministe, rapports remis à zéro |

**Risques communs aux 3 :**
- Aucun ne démontre un **gain d'intelligence générale** ou une **amélioration autonome d'un LLM**.
- Isolation **partielle** : none est une cage de production.
- Les « agents » des arènes 2A/2B sont majoritairement **synthétiques/déterministes**.

---

## 5. Recommandation

- **Pour valider la vision architecturale complète et exécuter un vrai cycle Matryoshka** → **Build 2** (6 jalons, Wasm réel, méta-boucle, documentation exhaustive). C'est le build **le plus mature et le plus testé en exécution**.
- **Pour un code de base propre, bien testé unitairement, fidèle à la conversation** → **Build 1** (49 tests, architecture claire, mais sans Wasm réel).
- **Pour l'axe « confinement/sécurité exécuté et intégration progressive »** → **Build 3** (mode `--confined`, spéciation Git réelle, mais jalons incomplets).

**Combinaison idéale :** prendre la **cristallisation Wasm et la méta-boucle du Build 2**, les **tests unitaires et l'audit AST du Build 1**, et le **mode confiné/spéciation Git du Build 3**.

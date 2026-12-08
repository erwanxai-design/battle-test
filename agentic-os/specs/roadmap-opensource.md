# Roadmap open-source — 6 axes d'intégration
### État du dépôt, priorités, cibles dans le code et étapes d'implémentation

**Contexte** : cette roadmap consolide les 6 axes open-source proposés durant la session de
développement de l'agentic OS. Chaque axe est **priorisé**, son **état actuel dans le dépôt** est
précisé (beaucoup sont des propositions issues de recherches web, pas encore tracées dans le code),
et la **cible** (crate / sous-système concerné) est identifiée.

**Rappel — phases RSI déjà livrées et fusionnées dans `main` :**

| Phase | Crate | Éléments RSI | État |
|-------|-------|--------------|------|
| 0 | `specs/rsi-5-elements/` | specs & design | ✅ fusionnée |
| 1 | `trace/` | ① Journal append-only | ✅ fusionnée (PR #3) |
| 2 | `rsi/` | ②③④⑤ Reward / Feedback / Éval / Sandbox | ✅ fusionnée (PR #5) |
| 3 | `control/` | C1/C3/C4/B1/D5 (politiques méta) | ✅ fusionnée |
| Axe 1 | `telemetry/` | Observabilité structurée (tracing + OTel) | ✅ fusionnée (PR #7) |

Les 6 axes ci-dessous sont les **intégrations open-source à venir**.

---

## §1 — Priorisation globale

```
priorité 1 ──► tracing + OTel          ✅ DONE (telemetry/, PR #7)
priorité 2 ──► Merkle (trace/)         ✅ DONE (trace/merkle.rs)
priorité 3 ──► durable-agent (rsi/)    ⬜ À FAIRE
priorité 4 ──► Sandlock (axiom/)       ⬜ À FAIRE
priorité 5 ──► Wasmtime (kernel/)      ⬜ À FAIRE
priorité 6 ──► promptfoo (CI/périph.)  ⬜ À FAIRE
```

| # | Axe | Librairies candidates | Cible | Statut dans le dépôt |
|---|-----|-----------------------|-------|----------------------|
| 1 | `tracing` + OTel | `tracing`, `opentelemetry_sdk`, `opentelemetry-appender-tracing` | `telemetry/` | ✅ **Implémenté + fusionné** |
| 2 | **Merkle** | `ct-merkle`, `malt`, `rs-merkle-tree` | `trace/` | ✅ **Implémenté** (RFC 9162 §2.1, zéro dépendance) |
| 3 | **durable-agent** | `durable-agent`, `rusty` | `rsi/feedback` + `kernel/` | ⚠️ 1 mention (`spec_meta_systeme_plan.md`) |
| 4 | **Sandlock** | `sandlock` (Landlock + seccomp-bpf) | `axiom/` + `rsi/sandbox` | ⚠️ Confinement Landlock+seccomp existant |
| 5 | **Wasmtime** | `wasmtime` (alternative à `wasmi`) | `kernel/crystallizer` | ⚠️ `wasmi` déjà utilisé |
| 6 | **promptfoo** | `promptfoo` (CLI, MIT) | Périphérie / CI | ✅ 1 mention (`mission_rsi_5_elements.md`) |

---

## §2 — Axe 2 : Merkle — arbre Merkle pour `trace/`

**Objectif** : ancrer l'**intégrité cryptographique** du journal append-only (`trace/`①) dans un
arbre Merkle vérifiable, pour prouver qu'aucune ligne n'a été altérée ou supprimée.

**Librairies candidates** (RFC 6962 / RFC 9162) :
- `ct-merkle` — arbre Merkle RFC 6962, preuves d'inclusion + de cohérence, `serde`.
- `malt` — Merkle Append-Only Log Tree (RFC 9162 §2.1), **zéro dépendance**, très léger.
- `rs-merkle-tree` — store pluggable, preuves constantes, stockage persistant.

**Cible dans le code** : `agentic-os/trace/`
- `trace/journal.rs` — journal append-only existant → y ancrer un arbre Merkle.
- `trace/invariants.rs` — invariants d'intégrité existants → les renforcer avec la preuve Merkle.
- Nouveau module `trace/merkle.rs` (ou `trace/proof.rs`) : insertion + preuve d'inclusion.

**État actuel** : ✅ **livré** dans `trace/src/merkle.rs` (+ ~350 lignes,
17 tests) et ancré dans `trace/src/journal.rs` (`tree_head()`,
`inclusion_proof()`, `extends()`).

**Décision d'implémentation** : écrit à la main plutôt que via `ct-merkle` ou
`malt`. Raisons : (1) `sha2` est déjà une dépendance de `trace`, donc l'ajout
coûte zéro octet de dépendance transitive ; (2) le format exact des lignes du
journal est un contrat interne — une bibliothèque imposerait sa sérialisation ;
(3) ~250 lignes auditable d'un coup d'œil, avec un test de vecteurs de
référence calculés indépendamment. `malt` reste une option si le besoin d'une
API éprouvée se présente.

**Ce que ça apporte concrètement** : `verify_chain()` valide un journal réécrit
de zéro (mêmes longueurs, clés d'idempotence neuves) car la chaîne est alors
reconstruite proprement. `TraceJournal::extends(ancienne_tete)` détecte ce cas —
c'est le trou que la chaîne `prev_hash` laissait ouvert.

**Étapes proposées** :
1. Nouvelle branche `feat/trace-merkle`.
2. Crate `merkle/` ou module dans `trace/` : arbre Merkle append-only (RFC 6962).
3. Tests : insertion séquentielle, preuve d'inclusion valide, preuve invalide après altération,
   cohérence après insertion (preuve de cohérence).
4. Intégrer la preuve Merkle dans `EventEnvelope` (champ `merkle_root` ou `merkle_path`).
5. CI : Clippy → Build → Test (même workflow).

**Risques** : gestion de la croissance de l'arbre (recalcul de la racine) ; performance si le
journal est très volumineux. `malt` (zéro dépendance) est le plus léger pour un premier jet.

---

## §3 — Axe 3 : durable-agent — agents durables pour `rsi/`

**Objectif** : rendre **durables** les agents d'amélioration (②③④⑤) — état long-vie,
**checkpoint / replay** transactionnel, fenêtrage `at-least-once`, résilience aux pannes.

**Librairies candidates** :
- `durable-agent` — journal fenêtré `step_started` / `step_done`, `at-least-once`, state long-vie.
- `rusty` — runtime agent durable style LangGraph, **super-steps transactionnelles** + checkpoint.

**Cible dans le code** :
- `agentic-os/rsi/feedback.rs` — boucle de feedback → y intégrer le checkpoint / replay.
- `agentic-os/kernel/` — méta-boucle → super-steps transactionnelles.
- Nouveau module `rsi/durable.rs` (ou crate `durable/`) : journal fenêtré + checkpoint.

**État actuel** : 1 mention dans `specs/rsi-5-elements/spec_meta_systeme_plan.md:108`
(`disler/durable-pi` pour « multi-device durable agents »). Pas d'implémentation.

**Étapes proposées** :
1. Nouvelle branche `feat/rsi-durable`.
2. Journal fenêtré (`step_started` / `step_done`) + checkpoint transactionnel.
3. Tests : replay d'un checkpoint, détection de duplicate (`at-least-once`), résilience.
4. Intégrer le checkpoint dans la boucle `rsi::feedback`.
5. CI.

**Risques** : complexité du fenêtrage et de la déduplication ; cohérence transactionnelle.

---

## §4 — Axe 4 : Sandlock — confinement renforcé pour `axiom/`

**Objectif** : **remplacer / refondre** le confinement Landlock+seccomp existant dans `axiom/`
sur la base du crate **`sandlock`** (Landlock + seccomp-bpf + user notification), plus robuste et
maintenu.

**Librairies candidates** :
- `sandlock` — Landlock + seccomp-bpf + user notification, ~6 ms, Apache 2.0, Landlock ABI 6
  (Linux 6.12+).

**Cible dans le code** :
- `agentic-os/axiom/` — cage Landlock ABI 2 + seccomp existante (`arena_confinement.rs`,
  mode `--confined`).
- `agentic-os/rsi/sandbox.rs` — sandbox d'évaluation.
- Refonte du confinement existant → utiliser `sandlock`.

**État actuel** : **le confinement existe déjà** (Landlock ABI 2 + seccomp) dans `axiom/` et
`arenas/`. **Sandlock** n'est pas mentionné — c'est une **refonte** pour gagner en robustesse
(Landlock ABI 6, user notification, ~6 ms).

**Étapes proposées** :
1. Nouvelle branche `feat/sandlock-confinement`.
2. Intégrer `sandlock` (avec fallback sur le confinement existant si ABI < 6).
3. Refonte `axiom` pour utiliser `sandlock` comme backend principal.
4. Tests : refus de lecture / sockets / `fork` via `sandlock` (reprendre les scénarios
   existants).
5. CI.

**Risques** : dépendance à **Linux 6.12+** pour Landlock ABI 6 ; nécessite une fallback pour les
environnements plus anciens. La migration doit être progressive (backend configurable).

---

## §5 — Axe 5 : Wasmtime — backend Wasm alternatif pour `kernel/`

**Objectif** : remplacer **`wasmi`** (interpréteur, ~2.2× plus lent) par **`wasmtime`**
(compilateur, **2.41× native**) dans la **cristallisation Wasm** du `kernel/`.

**Librairies candidates** :
- `wasmtime` — compilateur Wasm, 2.41× native (vs `wasmi` interpréteur ~2.2× plus lent).
- `wasmi` — interpréteur, adapté embedded/`no_std` (déjà utilisé).

**Cible dans le code** :
- `agentic-os/kernel/` — **cristallisation Wasm** existante via `wasmi` + `wat`, 96 cas de
  shadow-testing, carburant.
- Remplacer `wasmi` par `wasmtime` comme backend (optionnel, bascule par feature).

**État actuel** : **`wasmi` est déjà utilisé** dans `kernel/` (cristallisation Wasm réelle,
`--features wasm`). **Wasmtime** n'est pas mentionné — c'est une **alternative plus rapide**.

**Étapes proposées** :
1. Nouvelle branche `feat/kernel-wasmtime`.
2. Intégrer `wasmtime` comme backend optionnel (feature `wasm-wasmtime`).
3. Bascule par feature : `wasmi` (défaut, embedded) vs `wasmtime` (production, rapide).
4. Tests : reprendre les 96 cas de shadow-testing avec `wasmtime`.
5. CI.

**Risques** : taille de la dépendance (`wasmtime` est plus lourd que `wasmi`) ; la bascule par
feature permet de garder `wasmi` pour les builds légers.

---

## §6 — Axe 6 : promptfoo — évaluation + red-team (périphérie / CI)

**Objectif** : ajouter une **périphérie d'évaluation** déterministe + **red-team** pour les
prompts / agents, en s'appuyant sur **`promptfoo`** (CLI MIT, 60+ providers, assertions
déterministes + LLM-judge).

**Librairies candidates** :
- `promptfoo` — CLI MIT, 60+ providers, ~40 assertions déterministes, LLM-judge, red-team,
  **acquis par OpenAI (mars 2026), reste open-source**. Trajectoire via OTel traces.

**Cible dans le code** :
- **Périphérie / CI** — pas un crate Rust. Créer une config `promptfoo.yaml` + runner.
- `agentic-os/` — éval des agents / prompts (complète `rsi/evaluator.rs`).

**État actuel** : 1 mention dans
`specs/rsi-5-elements/mission_rsi_5_elements.md:85` (« `promptfoo` ★27 895 (tests + red teaming) »).
Pas d'implémentation.

**Étapes proposées** :
1. Nouvelle branche `feat/promptfoo-eval`.
2. Créer `agentic-os/promptfoo.yaml` (providers, assertions, LLM-judge).
3. Runner CI : `promptfoo eval` sur les prompts / agents.
4. Red-team : scénarios d'attaque.
5. Intégrer les résultats dans le rapport d'évaluation.

**Risques** : dépendance à une CLI Node (pas du Rust) ; nécessite Node.js dans le CI. La
trajectoire OTel peut être jointe au pipeline `telemetry/`.

---

## §7 — Planning recommandé

```
Axe 1  tracing+OTel    ✅ DONE
Axe 2  Merkle          ► trace/          — prochain prioritaire (renforce ①)
Axe 3  durable-agent   ► rsi/ + kernel/  — résilience du flywheel
Axe 4  Sandlock        ► axiom/          — refonte confinement
Axe 5  Wasmtime        ► kernel/         — performance Wasm
Axe 6  promptfoo       ► CI / périph.    — éval + red-team
```

**Recommandation** : commencer par **l'axe 2 (Merkle)** — il renforce directement l'élément ①
(`trace/`), est isolé, léger (`malt` zéro-dépendance), et à faible risque. Ensuite **l'axe 3
(durable-agent)** pour la résilience du flywheel, puis **l'axe 4 (Sandlock)**, **l'axe 5
(Wasmtime)**, et enfin **l'axe 6 (promptfoo)** en périphérie.

Chaque axe suit le même schéma : branche dédiée → implémentation → tests → CI → PR → fusion.

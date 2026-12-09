# 📥 Inventaire de l'inbox — 15 archives, état au 2026-12-07

> **Mise à jour 2026-12-09** : l'archive #8 `superfounder-global.zip` et
> `icor-for-life-vault-3.0.3.zip` (arrivée postérieure à cet inventaire) ont été
> consommées pour livrer **vault v0.1** (le vault Obsidian de l'OS) — intégré dans
> `agentic-os/vault/` (voir `legacy/INTEGRATIONS.md`). Les deux archives restent
> dans `inbox/`, intactes.

**Branche :** `arena/9ee7968c-battle-test` · **Base :** `2946bcd` · **Méthode :** extraction de chaque ZIP
dans un répertoire temporaire, lecture des README/manifests, comptage des fichiers, vérification des
dépendances d'exécution disponibles dans le sandbox (Python 3.11 ✅ · Node 22 ✅ · Rust ❌).

> ⚠️ `rustc`/`cargo` sont **absents** du sandbox et `static.rust-lang.org`, `sh.rustup.rs`, `crates.io`
> sont **inaccessibles par le réseau**. Les projets Rust ne peuvent donc être validés que par la CI
> GitHub (qui compile et teste `agentic-os` en « Rust stable » — 5 runs verts). Les projets
> Python/Node/docs sont eux **exécutables ici**.

---

## 1. Tableau de bord

| # | Archive | Nature | Langage/Stack | Volume | Exécutable ici ? | Lien avec `agentic-os` |
|---|---|---|---|---|---|---|
| 1 | `pack_construction_metafactory.zip` (+ `_en`) | **Design système complet** « l'usine des usines » (META : radar/kernel/hmi/book) + kit 1 529 fichiers | docs + Python + mjs/ts | 6,8 Mo · 1 857 fichiers | ✅ partiellement (Python) | ⭐ **FOURNIT les specs des 5 éléments RSI + trace/budgets/autonomie déjà implémentés** |
| 2 | `erwanxai-2027-pack-complet.zip` | Spec personnelle ErwanXAI v1.64 + 72 skills + analyse de la conversation Matryoshka | docs | 2,1 Mo · 501 fichiers | n/a (spec) | ⭐⭐ **cadre doctrinal** : valide la vision, liste des motifs (tournoi, spéciation, red/blue, cristallisation) et **met en garde** contre 12 sur-affirmations |
| 3 | `prefect-liaison-bundle.zip` | Orchestration durable Prefect 3 Linux↔Windows (work pools, workers, retries) | Python + PS1 | 160 Ko · 24 fichiers | ⚠️ non testable (2 machines) | 🟡 **candidat #1** pour matérialiser la « durable execution » sous le kernel |
| 4 | `asf-agentic-bundle.zip` | Intégration ASF (software-factory crawler) comme module + standards MCP/A2A 2026 | Python + docs | 43 Ko · 5 fichiers | ⚠️ nécessite le clone ASF + GH API | 🟡 fournit le **pattern 5 ports** (module = contrat d'interface) pour les adapters |
| 5 | `opendevindex_session.zip` | Clone fidèle de devindex.ai : moteur de scoring, watchlist, backend, front Astro | Python + Astro/React | 18 Mo · 396 fichiers | ✅ (102 tests annoncés, `requirements.txt`) | 🟡 **candidat #1** pour matérialiser l'engine **RADAR** (sources → watchlist → site) |
| 6 | `tinyfactory-main.zip` | Usine logicielle agentique opérationnelle (npx, boards GitHub, skills `.claude`) | Node/pnpm + YAML | 1,5 Mo · 870 fichiers | ❌ (nécessite Claude + GitHub runners) | 🟡 **référence d'exécution** la plus proche d'un kernel + boucle de review |
| 7 | `polar-mission-pack.zip` | Reverse engineering complet du frontend polar.sh + starter Next.js | HTML/TS/Next 16 | 2,4 Mo · 527 fichiers | ✅ starter (npm) | ❌ sans lien direct (matière UI) |
| 8 | `superfounder-global.zip` | OS multi-agents : noyau partagé + 13 personas + orchestrateur | Python + skills | 1,9 Mo · 1 622 fichiers | ✅ orchestrateur CLI | 🟡 modèle de **routage multi-agents** (1 noyau, N cerveaux) |
| 9 | `erwanxai-IP-REPUTATION-SPEC-PACK.zip` | Passation privée AIR ONE (155 fichiers source, PR #1, recovery) | docs + Python | 15 Mo · 651 fichiers | ⚠️ privé, données sensibles | ❌ domaine métier différent |
| 10 | `darkfactory-local.zip` | Instantané statique exécutable de darkfactory.dev (1 137 routes) | Python stdlib + HTML | 6,4 Mo · 1 187 fichiers | ✅ `server.py` | ❌ référence externe seulement |
| 11 | `oss-blueprint-bundle.zip` | Matrice universelle d'audit/arbitrage OSS (L0→L9, P1→P7, A1→A12) | docs + Python + JSON schema | 56 Ko · 10 fichiers | ✅ `inspect_github_repo.py` | 🟡 grille de sélection des modules OSS |
| 12 | `takeout-20261202T164254Z-1-001.zip` | Export Chrome (historique, favoris, adresses) | données | 6,2 Mo · 9 fichiers | n/a | ❌ **données personnelles** — hors périmètre technique |
| 13 | `eliott-meunier-catalogue-main.zip` | Page HTML statique — catalogue 251 vidéos | HTML | 366 Ko · 4 fichiers | ✅ (fichier statique) | ❌ sans lien |
| 14 | `pack_construction_metafactory_en.zip` | Miroir anglais du pack #1 | docs | 6,8 Mo | ✅ | ✅ (même contenu, doublon) |
| 15 | `pack-agentic-pi-durable.zip` | Spec « Agentic system on top of pi/pi-durable » + 6 scans de marché (50 frameworks) | docs | 82 Ko · 15 fichiers | n/a (spec) | ⭐ **annexe technique du #1** : il fournit les briques (durable-pi, mission-control, dashboard-engine) que le metafactory nomme sans les citer |

**Légende :** ⭐ = directement consommable par `agentic-os` · 🟡 = utile dans une phase ultérieure · ❌ = hors périmètre.

---

## 2. Familles identifiées

### A. Le socle système (`agentic-os`) — déjà implémenté
`agentic-os/` est un workspace Rust de **6 crates** (~5 560 lignes, 97 tests, CI verte) qui incarne la
**Méta-Matryoshka** : `axiom` (juge signé, confinement) → `kernel` (cristallisation Wasm réelle, méta-boucle)
→ `arenas`/`arenas_evo` (tournoi, spéciation, red/blue) → `trace` + `rsi` (les **5 éléments RSI** du
metafactory : télémétrie, reward, feedback, évaluateurs, sandbox).
Il embarque déjà `specs/rsi-5-elements/` (issu du pack metafactory : `design_trace`, `design_budgets`,
`design_autonomie`, `spec_api_systeme`…).

### B. Les specs « usine des usines » (packs #1, #15, #2)
Trois couches de spécification **complémentaires** de la même vision :
- **#1 metafactory** = le *design détaillé* du kit META (12 `design_*.md`, 25 lacunes → 6/6 bouclées,
  API 15 routes, MCP 4 serveurs/14 tools, budgets, autonomie A0→A4, journal/SQLite, mailbox, DR).
- **#15 pi-durable** = le *marché* et les briques d'exécution durable (durable-pi, mission-control,
  dashboard-engine, 50 frameworks scannés, 0/50 avec le trio complet).
- **#2 erwanxai-2027** = la *doctrine* personnelle d'Erwan + l'analyse critique de la conversation
  Matryoshka. Il liste les mécanismes à considérer (tournoi, spéciation, red/blue, cristallisation,
  métafactory/backport) et **12 vérifications à mener** avant de promettre quoi que ce soit.

### C. Les projets exécutables autonomes (packs #5, #3, #6, #8)
- **#5 OpenDevIndex** — moteur de scoring + watchlist + backend + front, **102 tests**, fidélité 100 %
  sur 809 outils. → futur **RADAR**.
- **#3 Prefect liaison** — orchestration durable 2 machines, retries, cache, serveur auto-hébergé.
  → futur **scheduler durable** sous le kernel.
- **#6 tinyfactory** — usine agentique complète sur GitHub (skills → workflows → board). → **référence
  de boucle** (script avant agent, sandbox par agent, 3 rounds de fix max).
- **#8 Superfounder** — 1 noyau + 13 personas + orchestrateur. → modèle de **routage**.

### D. Matière et données (packs #7, #9, #10, #11, #12, #13, #14)
UI polar, passation privée AIR ONE, snapshot darkfactory, grille OSS, export Chrome, catalogue vidéo,
miroir EN. Aucun n'a de rôle architectural direct ; #11 (grille OSS) servira pour arbitrer les dépendances
externes, #12 sera laissé **hors dépôt** (données personnelles).

---

## 3. Sélection pour la prochaine phase

### 🎯 Projet choisi : **`pack_construction_metafactory` — META « l'usine des usines »**

**Pourquoi lui ?**
1. **C'est le seul pack qui fournit un corpus de design complet, déjà dans le vocabulaire d'`agentic-os`**
   (trace = journal + index, budgets, autonomie, Team Ask, cycle de vie des usines, mailbox, DoD/drills).
2. **Il est déjà la source cachée d'une partie du code livré** : `trace/` et `rsi/` implémentent les
   `design_*.md` de ce pack — mais seulement les **types** ; les **politiques** (seuils 80/100 %, matrice
   A0→A4 × 9 classes, promotion/dégradation, top-up HTL) ne sont pas encore dans le code.
3. **Il ouvre une province nouvelle sans casser l'existant** : le kernel actuel n'a **aucun adapter
   LLM** (modèles/mutations déterministes, cf. `BATTLE_TEST_RESULTAT.md`). Le pack fournit précisément
   les 4 engines (radar/kernel/hmi/book), 15 routes API et 14 tools MCP qui manquent.
4. **Il est exécutable par morceaux** dans ce sandbox (Python + JSON schemas), contrairement aux packs
   Rust.
5. **Les autres gros candidats sont soit des doublons** (#14 = miroir EN), **soit des dettes**
   (#5/#3/#6 demandent des runtimes/services externes), **soit hors périmètre** (#9/#12).

### 🔜 Prochaines phases prévues (dans l'ordre)
| Phase | Contenu | Pack source |
|---|---|---|
| **3 (cette branche)** ✅ | Matérialiser les **politiques** du corpus META dans `agentic-os` : crate `control` (budgets 5 comptes, autonomie A0→A4 × 9 classes, Team Ask/ledger, cycle de vie usines) + contrat de persistance `trace-index` (journal→index reconstruisible, conformément à D5) — **livré, CI verte** | #1 |
| 4 | Le **RADAR** : ingestion sources → watchlist → classification → tickets, en s'appuyant sur le moteur OpenDevIndex (scoring déterministe) et le funnel ASF (5 ports) | #5 + #4 |
| 5 | L'**exécution durable** : Prefect (2 pools, retries, cache) comme premier backend de scheduler derrière le kernel, avec preuve de reprise après crash | #3 |
| 6 | La **boucle agentique réelle** : skills → workflows → review, inspirée de tinyfactory, branchée sur les preuves `axiom` + `trace` | #6 + #8 |
| 7 | La **doctrine** : intégrer les 12 vérifications d'erwanxai-2027 dans les golden tasks (pas de sur-promesse, preuves falsifiables) | #2 |

---

## 3.1 État de la Phase 3 (livrée)

Le crate **`control`** (5 modules, 60 tests) implémente les politiques du corpus :

| Politique | Design | Preuve |
|---|---|---|
| Budgets 5 comptes, précédence, fail-closed 80/100 %, chorégraphie de dépassement | C4 | `control::budget` (14 tests) |
| Matrice 9 classes × 5 niveaux, budget ⇒ A2, promotions/dégradations, pin humain | C1 | `control::autonomy` (17 tests) |
| 10 déclencheurs fermés, Ask default=stop, ledger, SLA/relance/digest | C3 | `control::ask` (15 tests) |
| 5 états d'usine, 3 interdits, registre dérivé, retire tombstone | B1 | `control::factory` (8 tests) |
| Fenêtre glissante 14 jours sans dépendance | C1 §4 | `control::window` (5 tests) |
| Lecture tolérante, rapport de chaîne, rebuild (`doctor --rebuild`) | D5 | `trace::replay` (8 tests) |

Démonstration bout-en-bout : `cargo run -p control --bin meta-control`
(rapport JSON conservé dans `agentic-os/control/evidence/`).
La CI GitHub compile et teste l'espace de travail complet à chaque push (annotations
factorisées en cas d'échec).

## 4. Règles de lecture du corpus

- **Aucun fichier de l'inbox n'est modifié.** Le pack #1 est copié tel quel dans
  `agentic-os/specs/metafactory-design/` (11 `design_*.md` + `spec_api_systeme.md`) ; la provenance et
  le SHA-256 de l'archive sont consignés dans `agentic-os/specs/metafactory-design/SOURCE.md`.
- **Le miroir EN (#14) et les données personnelles (#12) ne sont pas copiés.**
- **Ce qui reste « veto build » dans le pack le reste ici** : les docs de design sont des *contrats à
  implémenter progressivement*, pas des fonctionnalités acquises. Chaque incrément doit porter un test
  déterministe (règle de fer du pack : « une récompense sans test déterministe = TODO »).

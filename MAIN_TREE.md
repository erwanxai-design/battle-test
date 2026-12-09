# Arbre complet de `main` — dossiers + fichiers, avec rôles

**Branche :** `main` @ `2fa8e84` (merge PR #14) · **2 038 fichiers · 928 dossiers** · généré le 2026-12-09

Convention : chaque ligne se termine par `→` + rôle de l'élément. Les dossiers portent `/`.

```
battle-test/ → dépôt GitHub `erwanxai-design/battle-test` — OS : agentic-os (Rust RSI) + vault Obsidian + inbox + legacy
├── .github/ → configuration GitHub Actions du dépôt
│   └── workflows/ → workflows CI/CD
│       └── ci.yml → pipeline CI : clippy + build + tests Rust stable à chaque push (main, arena/**) et PR ouverte
├── agentic-os/ → workspace Rust unifié — Méta-Matryoshka RSI : 11 crates, verdicts signés, RSI out-the-loop + couche vault
│   ├── agents/ → agents de test exécutables
│   │   └── agent.py → agent de test variante utilisé par les benchmarks d'arènes
│   ├── api/ → crate api : serveur HTTP des routes META (décisions, cycle de vie d'usine, config effective)
│   │   ├── src/ → sources du crate api
│   │   │   ├── bin/ → binaires exécutables (compilés)
│   │   │   │   └── meta_api.rs → binaire serveur HTTP (démarrage axum, binding, config)
│   │   │   ├── envelope.rs → enveloppe JSON unifiée des réponses (ok/err + métadonnées)
│   │   │   ├── lib.rs → bibliothèque api : exports des modules
│   │   │   ├── routes.rs → définition des routes v1.1 : décisions, cycle de vie d'usine, config effective
│   │   │   └── server.rs → construction du serveur et montage des routes
│   │   ├── tests/ → tests d'intégration du crate api
│   │   │   └── routes.rs → tests d'intégration des routes HTTP
│   │   ├── Cargo.toml → manifeste du crate api
│   │   └── README.md → doc des routes API v1.1 et de l'enveloppe de réponse
│   ├── arenas/ → crate arenas : démos réelles et confinées (tournoi local, spéciation Git worktrees, red/blue)
│   │   ├── 2a_tournament/ → Arène 2A — tournoi intégré local : configs, agents, benchmarks, rapports
│   │   │   ├── agents/ → agents de base du tournoi
│   │   │   │   ├── incomplete.py → agent « incomplet » volontairement faible (baseline du tournoi)
│   │   │   │   └── reference.py → agent de référence (cible à battre)
│   │   │   ├── agents_integrated/ → agents en mode intégré (confinement actif)
│   │   │   │   ├── confinement_probe.py → sonde de vérification du confinement (Landlock/seccomp)
│   │   │   │   ├── incomplete.py → agent incomplet en mode intégré
│   │   │   │   └── reference.py → agent de référence en mode intégré
│   │   │   ├── benchmarks/ → suite de benchmark locale du tournoi
│   │   │   │   └── local_suite.json → suite de tâches locale du tournoi 2A
│   │   │   ├── config.json → config du tournoi 2A (taille, époques, budgets)
│   │   │   ├── confined_report.json → rapport de tournoi en mode confiné
│   │   │   ├── integrated_report.json → rapport de tournoi en mode intégré
│   │   │   ├── local_report.json → rapport de tournoi local non confiné
│   │   │   └── species.json → espèces issues de la spéciation (graphe cognitif)
│   │   ├── 2b_speciation/ → Arène 2B — spéciation réelle via worktrees Git (branches spec-gen{N})
│   │   │   ├── config.json → config de spéciation 2B (taille population, seuils)
│   │   │   ├── mutations.json → hypothèses/mutations appliquées aux génomes
│   │   │   ├── speciation.bundle → bundle de spéciation (données de run)
│   │   │   └── speciation_report.json → rapport de spéciation (PROMOTE/NICHE/EXTINCT)
│   │   ├── 2c_red_blue/ → Arène 2C — rouge/bleu : exploits, non-régression, archive de régression
│   │   │   ├── config.json → config du duel red/blue 2C
│   │   │   ├── exploits.json → corpus d'exploits de l'attaquant (blue)
│   │   │   └── regressions.json → archive de régression : condition anti-paranoïa (passed_legacy_tests)
│   │   ├── meta/ → méta-configuration des arènes
│   │   │   └── config.json → méta-config d'orchestration des 3 arènes
│   │   ├── src/ → sources du crate arenas
│   │   │   ├── common.rs → types partagés entre les arènes (signatures, verdicts)
│   │   │   ├── integrated.rs → tournoi intégré : agents + juge + rapport
│   │   │   ├── main.rs → binaire principal des arenas (menu des démos)
│   │   │   ├── real_tournament.rs → tournoi réel avec juge signé Ed25519 et confinement optionnel
│   │   │   ├── red_blue.rs → démo red/blue confinée : attaque + défense + rejet
│   │   │   ├── speciation.rs → logique de spéciation (mutations, niches, extinction)
│   │   │   ├── speciation_real.rs → spéciation réelle : worktrees Git isolés + promotion
│   │   │   └── tournament.rs → moteur de tournoi local (paires, Elo, classement)
│   │   ├── Cargo.toml → manifeste du crate arenas
│   │   └── README.md → doc des arènes intégrées/confinées/réelles
│   ├── arenas_evo/ → crate arenas_evo : logique pure testée des 3 arènes (fitness, spéciation DAG, Elo)
│   │   ├── src/ → sources du crate arenas_evo
│   │   │   ├── bin/ → binaires exécutables (compilés)
│   │   │   │   ├── red_blue_demo.rs → démo CLI red/blue (attaque, défense, classement)
│   │   │   │   ├── speciation_demo.rs → démo CLI de spéciation (mutations, niches)
│   │   │   │   └── tournament_demo.rs → démo CLI de tournoi (époques, élitisme)
│   │   │   ├── chaos.rs → proxy de chaos MitM : 7 fautes injectées pour éprouver les agents
│   │   │   ├── elo.rs → classement Elo des agents (mises à jour K-factor)
│   │   │   ├── exploit.rs → détection d'exploits et de failles de l'agent attaqué
│   │   │   ├── fitness.rs → fitness Pareto qualité → coût → latence
│   │   │   ├── genome.rs → génome d'agent (topologie, poids, paramètres mutables)
│   │   │   ├── hypothesis.rs → mutations guidées par hypothèses explicites
│   │   │   ├── lib.rs → bibliothèque arenas_evo : exports des modules
│   │   │   ├── red_blue.rs → logique red/blue pure (attaquant/défenseur, non-régression)
│   │   │   ├── speciation.rs → logique de spéciation : PROMOTE / NICHE / EXTINCT + pénalité anti-bloat
│   │   │   ├── species.rs → graphe cognitif DAG des espèces
│   │   │   └── tournament.rs → moteur de tournoi à époques (élitisme, cross-pollination)
│   │   └── Cargo.toml → manifeste du crate arenas_evo
│   ├── axiom/ → crate axiom — NIVEAU 0 : juge/geôlier immuable (confinement exécuté + verdicts signés)
│   │   ├── src/ → sources du crate axiom
│   │   │   ├── arena_confinement.rs → confinement exécuté : Landlock ABI2 + seccomp + rlimits (blocage sockets, clone, truncate)
│   │   │   ├── arena_judge.rs → juge intégré (arena_judge) : proxy FD, verdict signé, mode confiné
│   │   │   ├── ast_guard.rs → audit AST anti-backdoor des PR Rust (rejet de code suspect)
│   │   │   ├── lib.rs → bibliothèque axiom : gardien SHA-256 du golden benchmark + signatures Ed25519
│   │   │   └── main.rs → binaire axiom : vérification des preuves et des verdicts
│   │   └── Cargo.toml → manifeste du crate axiom
│   ├── contracts/ → contrats partagés entre crates
│   │   └── topology/ → crate contrat de topologie
│   │       ├── src/ → sources du contrat topologie
│   │       │   └── lib.rs → types de topologie signés (budget, chaos, politique) vérifiables par l'Axiome
│   │       └── Cargo.toml → manifeste du crate contracts/topology
│   ├── control/ → crate control — politiques META : budgets, autonomie A0→A4, Team Ask, cycle de vie des usines
│   │   ├── evidence/ → preuves exécutées du crate control (rapports JSON)
│   │   │   └── README.md → note sur les preuves : rapport JSON généré par meta-control
│   │   ├── src/ → sources du crate control
│   │   │   ├── bin/ → binaires exécutables (compilés)
│   │   │   │   └── meta_control.rs → binaire de démonstration bout-en-bout (rapport JSON)
│   │   │   ├── ask.rs → Team Ask : 10 déclencheurs fermés, ask default=stop, ledger, SLA/relance/digest (C3)
│   │   │   ├── autonomy.rs → matrice autonomie 9 classes × 5 niveaux, budget ⇒ A2, promotions/dégradations (C1)
│   │   │   ├── budget.rs → budgets 5 comptes, précédence, fail-closed 80/100 %, chorégraphie de dépassement (C4)
│   │   │   ├── factory.rs → cycle de vie des usines : 5 états, 3 interdits, registre dérivé, retire tombstone (B1)
│   │   │   ├── ids.rs → identifiants typés (usine, ask, décision) + validation
│   │   │   ├── lib.rs → bibliothèque control : exports des politiques
│   │   │   └── window.rs → fenêtre glissante 14 jours sans dépendance (C1 §4)
│   │   ├── Cargo.toml → manifeste du crate control
│   │   └── README.md → doc des politiques implémentées (C1/C3/C4/B1) et de leur démonstration
│   ├── genome/ → actifs du génome : skills, topologies, formes cristallisées
│   │   ├── crystallized/ → skills cristallisés (artefacts Wasm)
│   │   │   └── arithmetic.wat → skill Wasm réel arithmétique (wat, sans imports, sans WASI) — exécuté par wasmi
│   │   ├── skills/ → skills de référence (source de vérité non cristallisée)
│   │   │   ├── arithmetic.py → référence Python de confiance du skill arithmetic (cible du shadow 96 cas)
│   │   │   └── text_normalizer.py → référence Python : normalisation de texte (utilisée en shadow)
│   │   ├── topologies/ → topologies de cerveaux actives
│   │   │   └── active_brain.json → topologie du cerveau actif (routeur ArcSwap)
│   │   └── wit/ → interfaces WIT (WebAssembly Component Model)
│   │       └── skill.wit → définition d'interface WIT d'un skill (interface composant)
│   ├── golden_benchmarks/ → benchmarks dorés — vérité de référence verrouillée par hash
│   │   ├── radar/ → audit golden du moteur RADAR
│   │   │   └── OPENDEVINDEX_AUDIT.md → audit de fidélité OpenDevIndex (809 outils) pour le futur RADAR
│   │   ├── skill_cases.json → 96 cas de shadow Wasm (skill arithmetic vs référence Python)
│   │   └── suite.json → suite golden complète (hash b2e3af… vérifié au démarrage par l'Axiome)
│   ├── golden_regression/ → archive de régression anti-paranoïa
│   │   └── proxy_attacks.json → corpus red/blue : attaques du proxy MitM pour les tests de non-régression
│   ├── kernel/ → crate kernel — NIVEAU 1 : routeur atomique, cristallisation Wasm, scheduler à budgets, méta-boucle
│   │   ├── src/ → sources du crate kernel
│   │   │   ├── bin/ → binaires exécutables du kernel
│   │   │   │   ├── agentic-crystallize.rs → binaire : cristallisation d'un skill Python → Wasm + shadow 96 cas
│   │   │   │   ├── agentic-meta.rs → binaire : méta-boucle conditionnelle (Jalon 6, dispatch des phases)
│   │   │   │   ├── agentic-red-blue.rs → binaire : exécution d'un duel red/blue avec preuves
│   │   │   │   └── agentic-speciation.rs → binaire : spéciation en worktrees Git isolés
│   │   │   ├── arena_scheduler.rs → scheduler à slots d'arènes (40/35/25 % tokens) pour le Niveau 2
│   │   │   ├── crystallizer.rs → cristallisation Wasm réelle : wat/wasmi, fuel, sans imports, comparaison au shadow
│   │   │   ├── evaluator.rs → évaluateur Pareto signés : qualité → coût → latence + vérification des preuves
│   │   │   ├── lib.rs → bibliothèque kernel : exports + chemin d'agent (agent.py racine)
│   │   │   ├── main.rs → binaire principal du kernel
│   │   │   ├── meta.rs → méta-boucle conditionnelle : chaque phase doit explicitement passer (Jalon 6)
│   │   │   ├── red_blue.rs → module red/blue du kernel (attaque, défense, verdict)
│   │   │   ├── router.rs → routeur atomique ArcSwap : promotion/retrait du champion sans lock
│   │   │   ├── runtime.rs → runtime d'exécution : lecture de la suite {tasks}, budget, timeouts
│   │   │   ├── scheduler.rs → scheduler à budgets stricts (Budget) : quotas et arrêt fail-closed
│   │   │   └── speciation.rs → spéciation du kernel : mutations, branches spec-gen{N}, promotion
│   │   └── Cargo.toml → manifeste du crate kernel (wasmi, arc-swap…)
│   ├── radar/ → crate radar — veille : ingestion sources → watchlist → classification → tickets
│   │   ├── src/ → sources du crate radar
│   │   │   ├── bin/ → binaire exécutable du radar
│   │   │   │   └── meta_radar.rs → binaire radar : exécution d'un sweep complet
│   │   │   ├── candidate.rs → modèle de candidat (outil détecté, score, provenance)
│   │   │   ├── cron.rs → planification des sweeps (fenêtres, cron)
│   │   │   ├── dispatcher.rs → dispatch des tickets vers les consommateurs (watchlist, alertes)
│   │   │   ├── emit.rs → émission des tickets/notifications vers la watchlist
│   │   │   ├── intake.rs → entrée des sources brutes (flux, fichiers, API)
│   │   │   ├── lib.rs → bibliothèque radar : exports du pipeline
│   │   │   ├── loop_watcher.rs → veille de boucle : détection d'immobilité/erreur du pipeline
│   │   │   ├── pipeline.rs → orchestration du pipeline : source → scoring → classification → ticket
│   │   │   ├── rank.rs → classement des candidats (score déterministe façon OpenDevIndex)
│   │   │   ├── router.rs → routage des candidats vers les bons consommateurs
│   │   │   ├── source.rs → abstraction de source (registre des flux ingérés)
│   │   │   └── sweep.rs → balayage : collecte + normalisation d'une fenêtre de sources
│   │   ├── tests/ → tests du pipeline radar
│   │   │   └── suite.rs → tests du pipeline radar (intégration)
│   │   ├── Cargo.toml → manifeste du crate radar
│   │   ├── PROMPT_REJEU.md → prompt de rejouabilité : rejouer le radar depuis les sources
│   │   └── README.md → doc du pipeline radar (sources → tickets)
│   ├── rsi/ → crate rsi — les 5 éléments RSI : télémétrie, reward, feedback, évaluateurs, sandbox
│   │   ├── src/ → sources du crate rsi
│   │   │   ├── evaluator.rs → évaluateurs signés des améliorations RSI
│   │   │   ├── feedback.rs → boucle de feedback (retour d'expérience exploitable)
│   │   │   ├── lib.rs → bibliothèque rsi : exports des 5 éléments
│   │   │   ├── reward.rs → calcul de récompense (règle : une reward sans test déterministe = TODO)
│   │   │   └── sandbox.rs → sandbox d'exécution des mutations candidates
│   │   └── Cargo.toml → manifeste du crate rsi
│   ├── specs/ → spécifications du projet (corpus META + RSI + roadmap)
│   │   ├── metafactory-design/ → copie du pack META (source : inbox/pack_construction_metafactory.zip, SHA-256 dans SOURCE.md)
│   │   │   ├── design_autonomie.md → design autonomie A0→A4 × 9 classes (implémenté dans control/autonomy.rs)
│   │   │   ├── design_budgets.md → design budgets 5 comptes + seuils 80/100 % (implémenté dans control/budget.rs)
│   │   │   ├── design_config.md → design du système de configuration effective
│   │   │   ├── design_cycle_usines.md → design du cycle de vie des usines (5 états, 3 interdits)
│   │   │   ├── design_dod_projet.md → design de la DoD de projet (définition de fini)
│   │   │   ├── design_erreurs.md → design de gestion des erreurs et de la chorégraphie de dépassement
│   │   │   ├── design_hygiene.md → design d'hygiène de code et de dépôt
│   │   │   ├── design_mailbox_transport.md → design mailbox/transport des messages inter-usines
│   │   │   ├── design_projection.md → design de projection (journal → index reconstruisible, D5)
│   │   │   ├── design_reste.md → design des éléments restants (annexe)
│   │   │   ├── design_team_ask.md → design Team Ask : déclencheurs, ledger, SLA (implémenté dans control/ask.rs)
│   │   │   ├── design_trace.md → design trace : journal + index (implémenté dans trace/)
│   │   │   ├── ROADMAP.md → roadmap d'implémentation des designs META (lacunes → 6/6 bouclées)
│   │   │   ├── SOURCE.md → provenance : archive source + SHA-256 + date de copie
│   │   │   └── spec_api_systeme.md → spec API système : 15 routes META + 4 serveurs MCP / 14 tools
│   │   ├── rsi-5-elements/ → spec des 5 éléments RSI (télémétrie, reward, feedback, évaluateurs, sandbox)
│   │   │   ├── design_autonomie.md → design autonomie (copie de travail du pack RSI)
│   │   │   ├── design_budgets.md → design budgets (copie de travail du pack RSI)
│   │   │   ├── design_trace.md → design trace (copie de travail du pack RSI)
│   │   │   ├── mission_rsi_5_elements.md → mission des 5 éléments RSI (objectif + critères)
│   │   │   ├── PACK_MANIFEST.md → manifeste du pack 5 éléments (fichiers, checksums)
│   │   │   ├── spec_api_systeme.md → spec API système (copie du pack RSI)
│   │   │   └── spec_meta_systeme_plan.md → plan du système méta (phases, livrables)
│   │   └── roadmap-opensource.md → roadmap d'ouverture en source du projet
│   ├── telemetry/ → crate telemetry : télémétrie et pont d'événements
│   │   ├── src/ → sources du crate telemetry
│   │   │   ├── bridge.rs → pont de télémétrie (export vers trace/et extérieur)
│   │   │   ├── lib.rs → bibliothèque telemetry : exports
│   │   │   └── setup.rs → installation/init de la télémétrie (hooks, niveaux)
│   │   └── Cargo.toml → manifeste du crate telemetry
│   ├── trace/ → crate trace — journal immuable + index reconstruisible (design D5)
│   │   ├── src/ → sources du crate trace
│   │   │   ├── envelope.rs → enveloppe d'événement signé (hash chaîné)
│   │   │   ├── events.rs → types d'événements du journal
│   │   │   ├── index.rs → index dérivé du journal (reconstruisible, lecture tolérante)
│   │   │   ├── invariants.rs → invariants vérifiés à la lecture (intégrité du journal)
│   │   │   ├── journal.rs → journal append-only (source de vérité)
│   │   │   ├── lib.rs → bibliothèque trace : exports
│   │   │   ├── merkle.rs → arbre de Merkle du journal (preuves d'appartenance)
│   │   │   ├── replay.rs → replay : lecture tolérante, rapport de chaîne, rebuild (doctor --rebuild)
│   │   │   └── scorer.rs → scoreur d'événements (qualité/coût des exécutions)
│   │   ├── Cargo.toml → manifeste du crate trace
│   │   └── README.md → doc du journal immuable + index reconstruisible (D5)
│   ├── vault/ → vault Obsidian v0.1 de l'OS : socle ICOR for Life 3.0.3 + module Superfounder 7.0.1 (1 848 fichiers)
│   │   ├── .agents/ → skills au format agent (copie canonique lue par les IA fichiers)
│   │   │   └── skills/ → 14 skills ICOR : capture, new-object, weekly-review, migrate-into-icor…
│   │   │       ├── capture/ → skill ICOR « capture » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « capture » — Decide where something the person wants to keep belongs in their ICOR for Life folder, and put it there. Use…
│   │   │       ├── check-quality/ → skill ICOR « check-quality » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « check-quality » — Check the ICOR for Life folder for notes that connect to nothing, missing or invented fields, values the sche…
│   │   │       ├── find-everything-about/ → skill ICOR « find-everything-about » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « find-everything-about » — Gather everything the ICOR for Life folder holds about one person, project, goal, topic or Key Element by fol…
│   │   │       ├── life-snapshot/ → skill ICOR « life-snapshot » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « life-snapshot » — Show where the person stands in their ICOR for Life folder - their goals, the projects in focus, this week's…
│   │   │       ├── make-artifact/ → skill ICOR « make-artifact » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « make-artifact » — Make an artifact in the ICOR for Life folder - one self-contained page (a dashboard, a small website, a mocku…
│   │   │       ├── migrate-into-icor/ → skill ICOR « migrate-into-icor » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « migrate-into-icor » — Bring knowledge, files and tasks from somewhere else into the ICOR for Life folder as typed objects - a myPKA…
│   │   │       ├── new-object/ → skill ICOR « new-object » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « new-object » — Create one object in the ICOR for Life folder - a project, goal, key element, topic, habit, person, company,…
│   │   │       ├── process-handwriting/ → skill ICOR « process-handwriting » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « process-handwriting » — Help the person process a handwritten note from ICOR Handwriting (type handwriting, waiting in 00 Inbox) - re…
│   │   │       ├── process-outer-world/ → skill ICOR « process-outer-world » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « process-outer-world » — Connect what others made - books, articles, videos, podcasts, posts and papers in the ICOR for Life folder's…
│   │   │       ├── process-scratchpad/ → skill ICOR « process-scratchpad » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « process-scratchpad » — Help the person carry pieces of their Daily Notes (their raw daily notes and quick scratch notes) into the IC…
│   │   │       ├── quarterly-review/ → skill ICOR « quarterly-review » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « quarterly-review » — Run the ICOR quarterly review in the person's ICOR for Life folder - each goal anchored in its Key Element an…
│   │   │       ├── tone-of-voice/ → skill ICOR « tone-of-voice » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « tone-of-voice » — Learn how the person sounds, from text they wrote or said themselves, by counting, not guessing, and write it…
│   │   │       ├── weekly-review/ → skill ICOR « weekly-review » (SKILL.md + assets)
│   │   │       │   └── SKILL.md → skill ICOR « weekly-review » — Run the ICOR weekly review in the person's ICOR for Life folder - leftovers in the inbox and scratchpad, the…
│   │   │       └── write-journal-entry/ → skill ICOR « write-journal-entry » (SKILL.md + assets)
│   │   │           └── SKILL.md → skill ICOR « write-journal-entry » — Write a journal entry in the ICOR for Life folder the ICOR way - one of four types (interaction, note, though…
│   │   ├── .claude/ → configuration Claude Code : permissions + skills (spécule de .agents/skills/)
│   │   │   ├── skills/ → 14 skills ICOR en miroir pour Claude Code
│   │   │   │   ├── capture/ → skill ICOR « capture » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « capture » — Decide where something the person wants to keep belongs in their ICOR for Life folder, and put it there. Use…
│   │   │   │   ├── check-quality/ → skill ICOR « check-quality » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « check-quality » — Check the ICOR for Life folder for notes that connect to nothing, missing or invented fields, values the sche…
│   │   │   │   ├── find-everything-about/ → skill ICOR « find-everything-about » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « find-everything-about » — Gather everything the ICOR for Life folder holds about one person, project, goal, topic or Key Element by fol…
│   │   │   │   ├── life-snapshot/ → skill ICOR « life-snapshot » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « life-snapshot » — Show where the person stands in their ICOR for Life folder - their goals, the projects in focus, this week's…
│   │   │   │   ├── make-artifact/ → skill ICOR « make-artifact » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « make-artifact » — Make an artifact in the ICOR for Life folder - one self-contained page (a dashboard, a small website, a mocku…
│   │   │   │   ├── migrate-into-icor/ → skill ICOR « migrate-into-icor » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « migrate-into-icor » — Bring knowledge, files and tasks from somewhere else into the ICOR for Life folder as typed objects - a myPKA…
│   │   │   │   ├── new-object/ → skill ICOR « new-object » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « new-object » — Create one object in the ICOR for Life folder - a project, goal, key element, topic, habit, person, company,…
│   │   │   │   ├── process-handwriting/ → skill ICOR « process-handwriting » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « process-handwriting » — Help the person process a handwritten note from ICOR Handwriting (type handwriting, waiting in 00 Inbox) - re…
│   │   │   │   ├── process-outer-world/ → skill ICOR « process-outer-world » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « process-outer-world » — Connect what others made - books, articles, videos, podcasts, posts and papers in the ICOR for Life folder's…
│   │   │   │   ├── process-scratchpad/ → skill ICOR « process-scratchpad » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « process-scratchpad » — Help the person carry pieces of their Daily Notes (their raw daily notes and quick scratch notes) into the IC…
│   │   │   │   ├── quarterly-review/ → skill ICOR « quarterly-review » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « quarterly-review » — Run the ICOR quarterly review in the person's ICOR for Life folder - each goal anchored in its Key Element an…
│   │   │   │   ├── tone-of-voice/ → skill ICOR « tone-of-voice » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « tone-of-voice » — Learn how the person sounds, from text they wrote or said themselves, by counting, not guessing, and write it…
│   │   │   │   ├── weekly-review/ → skill ICOR « weekly-review » (SKILL.md + assets)
│   │   │   │   │   └── SKILL.md → skill ICOR « weekly-review » — Run the ICOR weekly review in the person's ICOR for Life folder - leftovers in the inbox and scratchpad, the…
│   │   │   │   └── write-journal-entry/ → skill ICOR « write-journal-entry » (SKILL.md + assets)
│   │   │   │       └── SKILL.md → skill ICOR « write-journal-entry » — Write a journal entry in the ICOR for Life folder the ICOR way - one of four types (interaction, note, though…
│   │   │   └── settings.json → permissions Claude Code (outils allow/deny + hook guard-paths.py)
│   │   ├── .icor-for-life/ → métadonnées ICOR : manifest.json, VERSION, changelog, tiers
│   │   │   ├── CHANGELOG.md → changelog complet d'ICOR for Life
│   │   │   ├── manifest.json → manifeste ICOR for Life (plugins, versions, checksums)
│   │   │   ├── README.md → note de version du paquet ICOR
│   │   │   ├── THIRD-PARTY-NOTICES.md → licences des tiers embarqués
│   │   │   └── VERSION → numéro de version installée
│   │   ├── .obsidian/ → configuration Obsidian : plugins ICOR, thème INKLINE, core plugins
│   │   │   ├── plugins/ → 14 plugins communautaires ICOR for Life
│   │   │   │   ├── icor-for-life-canvases/ → plugin ICOR « icor-for-life-canvases » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-canvases »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-canvases »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-canvases »
│   │   │   │   ├── icor-for-life-chat/ → plugin ICOR « icor-for-life-chat » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-chat »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-chat »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-chat »
│   │   │   │   ├── icor-for-life-connect/ → plugin ICOR « icor-for-life-connect » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-connect »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-connect »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-connect »
│   │   │   │   ├── icor-for-life-focus/ → plugin ICOR « icor-for-life-focus » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-focus »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-focus »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-focus »
│   │   │   │   ├── icor-for-life-ink/ → plugin ICOR « icor-for-life-ink » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-ink »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-ink »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-ink »
│   │   │   │   ├── icor-for-life-interface/ → plugin ICOR « icor-for-life-interface » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-interface »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-interface »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-interface »
│   │   │   │   ├── icor-for-life-journal/ → plugin ICOR « icor-for-life-journal » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-journal »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-journal »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-journal »
│   │   │   │   ├── icor-for-life-objects/ → plugin ICOR « icor-for-life-objects » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-objects »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-objects »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-objects »
│   │   │   │   ├── icor-for-life-outliner/ → plugin ICOR « icor-for-life-outliner » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-outliner »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-outliner »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-outliner »
│   │   │   │   ├── icor-for-life-pdf-annotation/ → plugin ICOR « icor-for-life-pdf-annotation » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-pdf-annotation »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-pdf-annotation »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-pdf-annotation »
│   │   │   │   ├── icor-for-life-planner/ → plugin ICOR « icor-for-life-planner » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-planner »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-planner »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-planner »
│   │   │   │   ├── icor-for-life-scratchpad/ → plugin ICOR « icor-for-life-scratchpad » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-scratchpad »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-scratchpad »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-scratchpad »
│   │   │   │   ├── icor-for-life-sqlite-viewer/ → plugin ICOR « icor-for-life-sqlite-viewer » (objects, journal, planner, interface…)
│   │   │   │   │   ├── main.js → bundle JS exécutable du plugin « icor-for-life-sqlite-viewer »
│   │   │   │   │   ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-sqlite-viewer »
│   │   │   │   │   └── styles.css → feuille de styles du plugin « icor-for-life-sqlite-viewer »
│   │   │   │   └── icor-for-life-terminal/ → plugin ICOR « icor-for-life-terminal » (objects, journal, planner, interface…)
│   │   │   │       ├── main.js → bundle JS exécutable du plugin « icor-for-life-terminal »
│   │   │   │       ├── manifest.json → manifeste (id, version, minAppVersion) « icor-for-life-terminal »
│   │   │   │       └── styles.css → feuille de styles du plugin « icor-for-life-terminal »
│   │   │   ├── themes/ → thèmes (INKLINE)
│   │   │   │   └── ICOR for Life - INKLINE/ → thème INKLINE : couleurs des stages ICOR (Input bleu, Control vert, Output rose, Refine orange)
│   │   │   │       ├── manifest.json → manifeste du thème « ICOR for Life - INKLINE » (nom, version)
│   │   │   │       └── theme.css → feuille de styles « theme.css »
│   │   │   ├── app.json → préférences Obsidian (comportement d'édition, liens)
│   │   │   ├── appearance.json → apparence : thème clair/sombre, zoom
│   │   │   ├── community-plugins.json → liste des 14 plugins communautaires activés
│   │   │   ├── core-plugins.json → plugins natifs d'Obsidian activés (Daily notes, Templates, Properties, Bases…)
│   │   │   ├── daily-notes.json → config des notes quotidiennes (dossier, format de date)
│   │   │   ├── graph.json → paramètres du graphe de liens
│   │   │   ├── hotkeys.json → raccourcis clavier personnalisés
│   │   │   ├── templates.json → dossier et format des templates
│   │   │   ├── types.json → types de propriétés (frontmatter properties)
│   │   │   ├── webviewer.json → config du viewer web intégré
│   │   │   ├── workspace.json → mise en page de l'onglet (état UI, non significatif)
│   │   │   └── zk-prefixer.json → préfixe de titres pour notes à zéro lien (zettelkasten)
│   │   ├── 00 Inbox/ → Input : tout ce qui n'est pas encore trié (scans, imports)
│   │   │   ├── Scanner Inbox/ → scans (PDF/ images) en attente de tri
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   └── README.md → documentation de « 00 Inbox »
│   │   ├── 01 Daily Notes/ → Input : le post-it quotidien — une note par jour, délibérément brouillon (jamais édité par l'IA)
│   │   │   └── README.md → documentation de « 01 Daily Notes »
│   │   ├── 02 Journal/ → Input : journal intime daté (ICOR Journal)
│   │   │   ├── 2026/ → entrées de l'année 2026
│   │   │   │   ├── 08/ → entrées du mois 08 (journal daté)
│   │   │   │   │   └── 2026-08-27_perfect-for-my-knowledge-system.md → note « 2026-08-27_perfect-for-my-knowledge-system » (type : journal, 08)
│   │   │   │   └── 11/ → entrées du mois 11 (journal daté)
│   │   │   │       ├── 2026-11-17_first-twenty-kilometres.md → note « 2026-11-17_first-twenty-kilometres » (type : journal, 11)
│   │   │   │       ├── 2026-11-18_the-scratchpad-is-my-inbox.md → note « 2026-11-18_the-scratchpad-is-my-inbox » (type : journal, 11)
│   │   │   │       └── 2026-11-19_call-with-alex-about-the-launch.md → note « 2026-11-19_call-with-alex-about-the-launch » (type : journal, 11)
│   │   │   └── README.md → documentation de « 02 Journal »
│   │   ├── 03 My Life/ → Control : la carte de la vie — Key Elements, Goals, Projects, Topics, Habits
│   │   │   ├── Goals/ → objectifs atteignables (type : goal)
│   │   │   │   ├── Enjoy real family time.md → note « Enjoy real family time » (type : goal, Goals)
│   │   │   │   ├── Goals.base → table Obsidian Bases « Goals » (une vue par type)
│   │   │   │   └── Run a marathon.md → note « Run a marathon » (type : goal, Goals)
│   │   │   ├── Habits/ → habitudes + check-ins quotidiens (type : habit)
│   │   │   │   ├── Daily Scratchpad writing.md → note « Daily Scratchpad writing » (type : habit, Habits)
│   │   │   │   └── Habits.base → table Obsidian Bases « Habits » (une vue par type)
│   │   │   ├── Key Elements/ → grands secteurs de vie (type : key-element)
│   │   │   │   ├── Health.md → note « Health » (type : key-element, Key Elements)
│   │   │   │   └── Key Elements.base → table Obsidian Bases « Key Elements » (une vue par type)
│   │   │   ├── Projects/ → projets au service d'un but (type : project)
│   │   │   │   ├── Projects.base → table Obsidian Bases « Projects » (une vue par type)
│   │   │   │   ├── Spain Holidays.md → note « Spain Holidays » (type : project, Projects)
│   │   │   │   └── Train for the spring marathon.md → note « Train for the spring marathon » (type : project, Projects)
│   │   │   ├── Topics/ → sujets suivis (type : topic)
│   │   │   │   ├── Knowledge Management.md → note « Knowledge Management » (type : topic, Topics)
│   │   │   │   └── Topics.base → table Obsidian Bases « Topics » (une vue par type)
│   │   │   └── README.md → documentation de « 03 My Life »
│   │   ├── 04 Notes/ → Control : connaissances — idées, plans, drafts, documents, meetings, highlights, artifacts
│   │   │   ├── Artifacts/ → artefacts produits (type : artifact)
│   │   │   │   └── Artifacts.base → table Obsidian Bases « Artifacts » (une vue par type)
│   │   │   ├── Handwriting/ → notes manuscrites reconnues (ink → texte)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── Highlights/ → sURLignés et passages marqués (type : highlight)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── ICOR Journey Notes/ → notes du parcours ICOR (méthode apprise)
│   │   │   │   └── README.md → documentation de « ICOR Journey Notes »
│   │   │   ├── Meetings/ → notes de meeting (type : meeting)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── Videos/ → notes vidéo (type : video)
│   │   │   │   └── Videos.base → table Obsidian Bases « Videos » (une vue par type)
│   │   │   ├── Documents.base → table Obsidian Bases « Documents » (une vue par type)
│   │   │   ├── Example Invoice.md → note « Example Invoice » (type : document, 04 Notes)
│   │   │   ├── Notes.base → table Obsidian Bases « Notes » (une vue par type)
│   │   │   ├── README.md → documentation de « 04 Notes »
│   │   │   └── Why I keep a Daily Scratchpad.md → note « Why I keep a Daily Scratchpad » (type : note, 04 Notes)
│   │   ├── 05 Contacts/ → Control : People et Companies
│   │   │   ├── Companies/ → fiches entreprises (type : company)
│   │   │   │   ├── Acme Corp.md → note « Acme Corp » (type : company, Companies)
│   │   │   │   └── Companies.base → table Obsidian Bases « Companies » (une vue par type)
│   │   │   ├── People/ → fiches personnes (type : person)
│   │   │   │   ├── Alex Rivera.md → note « Alex Rivera » (type : person, People)
│   │   │   │   └── People.base → table Obsidian Bases « People » (une vue par type)
│   │   │   └── README.md → documentation de « 05 Contacts »
│   │   ├── 06 Sources/ → Outer World : ce que d'autres ont fait (livres, articles, vidéos, podcasts) + highlights
│   │   │   ├── Readwise/ → import Readwise (highlights de livres/articles)
│   │   │   │   └── README.md → documentation de « Readwise »
│   │   │   ├── How to Take Smart Notes.md → note « How to Take Smart Notes » (type : source, 06 Sources)
│   │   │   ├── README.md → documentation de « 06 Sources »
│   │   │   ├── Sources.base → table Obsidian Bases « Sources » (une vue par type)
│   │   │   ├── Web Clipper template.json → template Web Clipper (bookmarklet de clipping)
│   │   │   └── Why your notes need a home.md → note « Why your notes need a home » (type : source, 06 Sources)
│   │   ├── 07 Planner/ → Output : tâches synchronisées par le plugin ICOR Planner (pas éditées à la main)
│   │   │   ├── README.md → documentation de « 07 Planner »
│   │   │   └── Tasks.base → table Obsidian Bases « Tasks » (une vue par type)
│   │   ├── 08 Workbench/ → Output : où l'on travaille — un dossier daté par chantier, vide volontairement, Done/ en fin
│   │   │   ├── Done/ → chantiers terminés (archivés tels quels)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   └── README.md → documentation de « 08 Workbench »
│   │   ├── 09 AI/ → Refine : dossier de l'IA — Skills, Routines, Bots, Conversations, Memory, Decisions, Log, Reviews
│   │   │   ├── Bots/ → bots de l'IA (dossier chacun)
│   │   │   │   ├── Holista/ → bot nommé « Holista » (configuration, mémoire, conversations)
│   │   │   │   │   ├── Holista memory.md → note « Holista memory » (Holista)
│   │   │   │   │   └── Holista.md → note « Holista » (type : bot, Holista)
│   │   │   │   ├── Bots.base → table Obsidian Bases « Bots » (une vue par type)
│   │   │   │   └── README.md → documentation de « Bots »
│   │   │   ├── Conversations/ → conversations IA archivées par mois
│   │   │   │   └── Conversations.base → table Obsidian Bases « Conversations » (une vue par type)
│   │   │   ├── Log/ → journal des actions de l'IA (un fichier par jour, jamais réécrit)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── Reviews/ → revues hebdomadaires (weekly reviews)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── Routines/ → routines récurrentes (tri inbox, weekly, quarterly) — proposées, jamais lancées sans accord
│   │   │   │   ├── Daily inbox sort.md → note « Daily inbox sort » (Routines)
│   │   │   │   ├── Quarterly review.md → note « Quarterly review » (Routines)
│   │   │   │   ├── README.md → documentation de « Routines »
│   │   │   │   └── Weekly review.md → note « Weekly review » (Routines)
│   │   │   ├── Skills/ → 14 skills ICOR (source : affichés par ICOR Interface)
│   │   │   │   ├── capture/ → skill ICOR « capture » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « capture » — Decide where something the person wants to keep belongs in their ICOR for Life folder, and put it there. Use…
│   │   │   │   ├── check-quality/ → skill ICOR « check-quality » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « check-quality » — Check the ICOR for Life folder for notes that connect to nothing, missing or invented fields, values the sche…
│   │   │   │   ├── find-everything-about/ → skill ICOR « find-everything-about » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « find-everything-about » — Gather everything the ICOR for Life folder holds about one person, project, goal, topic or Key Element by fol…
│   │   │   │   ├── life-snapshot/ → skill ICOR « life-snapshot » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « life-snapshot » — Show where the person stands in their ICOR for Life folder - their goals, the projects in focus, this week's…
│   │   │   │   ├── make-artifact/ → skill ICOR « make-artifact » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « make-artifact » — Make an artifact in the ICOR for Life folder - one self-contained page (a dashboard, a small website, a mocku…
│   │   │   │   ├── migrate-into-icor/ → skill ICOR « migrate-into-icor » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « migrate-into-icor » — Bring knowledge, files and tasks from somewhere else into the ICOR for Life folder as typed objects - a myPKA…
│   │   │   │   ├── new-object/ → skill ICOR « new-object » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « new-object » — Create one object in the ICOR for Life folder - a project, goal, key element, topic, habit, person, company,…
│   │   │   │   ├── process-handwriting/ → skill ICOR « process-handwriting » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « process-handwriting » — Help the person process a handwritten note from ICOR Handwriting (type handwriting, waiting in 00 Inbox) - re…
│   │   │   │   ├── process-outer-world/ → skill ICOR « process-outer-world » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « process-outer-world » — Connect what others made - books, articles, videos, podcasts, posts and papers in the ICOR for Life folder's…
│   │   │   │   ├── process-scratchpad/ → skill ICOR « process-scratchpad » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « process-scratchpad » — Help the person carry pieces of their Daily Notes (their raw daily notes and quick scratch notes) into the IC…
│   │   │   │   ├── quarterly-review/ → skill ICOR « quarterly-review » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « quarterly-review » — Run the ICOR quarterly review in the person's ICOR for Life folder - each goal anchored in its Key Element an…
│   │   │   │   ├── tone-of-voice/ → skill ICOR « tone-of-voice » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « tone-of-voice » — Learn how the person sounds, from text they wrote or said themselves, by counting, not guessing, and write it…
│   │   │   │   ├── weekly-review/ → skill ICOR « weekly-review » (source affichée par ICOR Interface)
│   │   │   │   │   └── SKILL.md → skill « weekly-review » — Run the ICOR weekly review in the person's ICOR for Life folder - leftovers in the inbox and scratchpad, the…
│   │   │   │   └── write-journal-entry/ → skill ICOR « write-journal-entry » (source affichée par ICOR Interface)
│   │   │   │       └── SKILL.md → skill « write-journal-entry » — Write a journal entry in the ICOR for Life folder the ICOR way - one of four types (interaction, note, though…
│   │   │   ├── Decisions.md → décisions durables (une décision datée l'emporte sur une instruction)
│   │   │   ├── Memory.md → mémoire durable de l'IA : préférences apprises de la personne
│   │   │   └── README.md → mode d'emploi du dossier 09 AI
│   │   ├── 10 Files/ → médias : Images, Videos, Audio, Documents (jamais de notes ici)
│   │   │   ├── Audio/ → fichiers audio
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   ├── Documents/ → documents (PDF…) à embarquer
│   │   │   │   ├── Example Invoice.pdf → document PDF
│   │   │   │   └── Why your notes need a home.pdf → document PDF
│   │   │   ├── Images/ → images (médias à embarquer dans les notes)
│   │   │   │   ├── .gitkeep → gardien de dossier vide (git)
│   │   │   │   └── example-notebook.jpg → image jpg (asset)
│   │   │   ├── Videos/ → notes vidéo (type : video)
│   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   └── README.md → documentation de « 10 Files »
│   │   ├── 11 Databases/ → tables : Objects.base (chaque objet, une vue par type) + SQLite locales (health, finance)
│   │   │   ├── Finance.sqlite → base SQLite locale « Finance.sqlite » (données tabulaires, jamais dans une note)
│   │   │   ├── Health.sqlite → base SQLite locale « Health.sqlite » (données tabulaires, jamais dans une note)
│   │   │   ├── Objects.base → table Obsidian Bases « Objects » (une vue par type)
│   │   │   └── README.md → documentation de « 11 Databases »
│   │   ├── 12 Superfounder/ → module Superfounder Global OS 7.0.1 intégral : noyau + 13 personas + orchestrateur (1 622 fichiers)
│   │   │   ├── 00_Inbox/ → inbox de référence du noyau Superfounder (templates)
│   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── _log.md → doc « Log - Inbox »
│   │   │   │   └── Inbox.md → doc « Inbox »
│   │   │   ├── 03_Branding/ → branding partagé du noyau (charte visuelle)
│   │   │   │   ├── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── _log.md → doc « Log - Branding »
│   │   │   │   ├── Branding.md → doc « Branding »
│   │   │   │   └── charte-visuelle.md → doc « Charte visuelle »
│   │   │   ├── 04_Projets/ → projets de référence du noyau
│   │   │   │   ├── _log.md → doc « Log - Projets »
│   │   │   │   └── Projets.md → doc « Projets »
│   │   │   ├── 06_Clients/ → clients de référence du noyau
│   │   │   │   ├── _log.md → doc « Log - Produit-Client »
│   │   │   │   └── Clients.md → doc « Clients »
│   │   │   ├── 07_Meeting/ → modèles de meeting (Prospects, Clients, Interne, Autres)
│   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── _log.md → doc « Log - Meeting »
│   │   │   │   └── Meeting.md → doc « Meeting »
│   │   │   ├── 08_Ressources/ → ressources du noyau : veille, templates journal/projet/client
│   │   │   │   ├── templates/ → templates markdown du noyau (journal-jour, projet, client)
│   │   │   │   │   ├── client.md → doc « {{Nom du client}} »
│   │   │   │   │   ├── departement.md → doc « {{Nom du département}} »
│   │   │   │   │   ├── journal-jour.md → doc « {{date}} »
│   │   │   │   │   ├── journal-semaine.md → doc « AAAA-Wxx (JJ-JJ mois) »
│   │   │   │   │   ├── livrable.md → doc « {{Titre du livrable}} »
│   │   │   │   │   ├── projet.md → doc « {{Nom du projet}} »
│   │   │   │   │   └── reflexion.md → doc « {{Titre de la réflexion}} »
│   │   │   │   ├── Veille/ → moteur de veille (INDEX, LOG, sources)
│   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git)
│   │   │   │   │   ├── _log.md → doc « Log - Veille »
│   │   │   │   │   ├── INDEX.md → doc « Index du wiki »
│   │   │   │   │   ├── LOG.md → doc « Journal du wiki »
│   │   │   │   │   └── Veille.md → doc « Veille »
│   │   │   │   └── Ressources.md → doc « Ressources »
│   │   │   ├── 09_Journal/ → journal du noyau Superfounder
│   │   │   │   ├── .gitkeep → gardien de dossier vide (git)
│   │   │   │   ├── _log.md → doc « Log - Journal »
│   │   │   │   └── Journal.md → doc « Journal »
│   │   │   ├── 10_Skills/ → NOYAU partagé : 44 skills (second cerveau, GTM, contenu, prospection, orchestrateur)
│   │   │   │   ├── _commun/ → skill Superfounder « _commun » (SKILL.md + scripts)
│   │   │   │   │   ├── apify_run.py → script exécutable du skill « _commun »
│   │   │   │   │   ├── content-brain.md → Le Content Brain : structure et formats (skill _commun)
│   │   │   │   │   └── gtm_common.py → script exécutable du skill « _commun »
│   │   │   │   ├── clean-content/ → skill Superfounder « clean-content » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « clean-content » : « scripts »
│   │   │   │   │   │   ├── reconstruire.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── releve_posts.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « clean-content » — >
│   │   │   │   ├── cold-call/ → skill Superfounder « cold-call » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « cold-call » : « ressources »
│   │   │   │   │   │   ├── objections-france.md → Les objections en France et la réponse (skill ressources)
│   │   │   │   │   │   ├── posture.md → La posture au téléphone (skill ressources)
│   │   │   │   │   │   ├── scripts-par-signal.md → Un script d'ouverture par signal (skill ressources)
│   │   │   │   │   │   └── sequence-multicanal.md → La séquence multicanal : LinkedIn, email, email, LinkedIn, téléphone (skill ressources)
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « cold-call » : « sous-skills »
│   │   │   │   │   │   ├── brief-avant-appel/ → sous-partie du skill « cold-call » : « sous-skills/brief-avant-appel »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « brief-avant-appel » — >
│   │   │   │   │   │   ├── debrief-apres-appel/ → sous-partie du skill « cold-call » : « sous-skills/debrief-apres-appel »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « debrief-apres-appel » — >
│   │   │   │   │   │   ├── no-show/ → sous-partie du skill « cold-call » : « sous-skills/no-show »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « no-show » — >
│   │   │   │   │   │   ├── objections/ → sous-partie du skill « cold-call » : « sous-skills/objections »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « objections » — >
│   │   │   │   │   │   └── script-appel/ → sous-partie du skill « cold-call » : « sous-skills/script-appel »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « script-appel » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « cold-call » — >
│   │   │   │   ├── cold-email/ → skill Superfounder « cold-email » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « cold-email » : « ressources »
│   │   │   │   │   │   ├── brief-strategie.md → Le brief de stratégie, avant tout email (skill ressources)
│   │   │   │   │   │   ├── delivrabilite.md → Délivrabilité, rebonds, conformité (skill ressources)
│   │   │   │   │   │   ├── exemplaires.md → Exemplaires : de bons emails, annotés (skill ressources)
│   │   │   │   │   │   ├── frameworks-13.md → Les 13 frameworks de cold email (skill ressources)
│   │   │   │   │   │   ├── infra-email-guide.md → Guide complet de l'infrastructure email (skill ressources)
│   │   │   │   │   │   ├── linkedin-messages.md → Messages LinkedIn : les principes du cold email, adaptés (skill ressources)
│   │   │   │   │   │   ├── metriques-benchmarks.md → Métriques et repères (skill ressources)
│   │   │   │   │   │   ├── ouvertures-personnalisees.md → L'ouverture personnalisée : la liste est le message (skill ressources)
│   │   │   │   │   │   ├── principes-copywriting.md → Principes de copywriting du cold email (skill ressources)
│   │   │   │   │   │   ├── prompts-personnalisation.md → Prompts de personnalisation (skill ressources)
│   │   │   │   │   │   ├── registre-audience.md → Le registre selon l'audience (skill ressources)
│   │   │   │   │   │   ├── regles-copy.md → Règles de copy (skill ressources)
│   │   │   │   │   │   ├── relecteurs.md → Les quatre relecteurs, puis le contrôle final (skill ressources)
│   │   │   │   │   │   ├── reponses.md → Répondre aux réponses (skill ressources)
│   │   │   │   │   │   ├── seaux-personnalisation.md → Les 6 seaux de personnalisation, les hooks, les playbooks (skill ressources)
│   │   │   │   │   │   ├── sequences.md → Séquences : structures, timing, séquences prêtes (skill ressources)
│   │   │   │   │   │   ├── templates-34.md → Bibliothèque des 34 templates de cold email (skill ressources)
│   │   │   │   │   │   └── variations-email-1.md → Les 7 variantes de l'email 1, plus les emails 2 et 3 (skill ressources)
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « cold-email » : « sous-skills »
│   │   │   │   │   │   ├── frameworks-copywriting/ → sous-partie du skill « cold-email » : « sous-skills/frameworks-copywriting »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « frameworks-copywriting » — >
│   │   │   │   │   │   ├── infra-email/ → sous-partie du skill « cold-email » : « sous-skills/infra-email »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « infra-email » — >
│   │   │   │   │   │   ├── message-atl/ → sous-partie du skill « cold-email » : « sous-skills/message-atl »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « message-atl » — >
│   │   │   │   │   │   ├── message-btl/ → sous-partie du skill « cold-email » : « sous-skills/message-btl »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « message-btl » — >
│   │   │   │   │   │   ├── objets/ → sous-partie du skill « cold-email » : « sous-skills/objets »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « objets » — >
│   │   │   │   │   │   ├── personnalisation/ → sous-partie du skill « cold-email » : « sous-skills/personnalisation »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « personnalisation » — >
│   │   │   │   │   │   ├── premier-contact/ → sous-partie du skill « cold-email » : « sous-skills/premier-contact »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « premier-contact » — >
│   │   │   │   │   │   ├── reengagement/ → sous-partie du skill « cold-email » : « sous-skills/reengagement »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « reengagement » — >
│   │   │   │   │   │   └── relance/ → sous-partie du skill « cold-email » : « sous-skills/relance »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « relance » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « cold-email » — >
│   │   │   │   ├── connect-mcp/ → skill Superfounder « connect-mcp » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « connect-mcp » — Installer un serveur MCP au niveau utilisateur (Claude Code, Claude Desktop, OpenCode). Utiliser pour "ajoute…
│   │   │   │   ├── connecter-outils/ → skill Superfounder « connecter-outils » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « connecter-outils » : « scripts »
│   │   │   │   │   │   ├── rafraichir_cookies_linkedin.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── verifier_connexions.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « connecter-outils » — >
│   │   │   │   ├── construire-liste/ → skill Superfounder « construire-liste » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « construire-liste » : « ressources »
│   │   │   │   │   │   ├── conseils-list-building.md → Conseils de construction de liste (skill ressources)
│   │   │   │   │   │   ├── gates-qualification.md → Les portes de qualification (skill ressources)
│   │   │   │   │   │   ├── hygiene-liste.md → Hygiène d'une liste (skill ressources)
│   │   │   │   │   │   ├── icp-3-couches.md → L'ICP en trois couches et son score sur 100 (skill ressources)
│   │   │   │   │   │   ├── personas-comite-achat.md → Personas et comité d'achat (skill ressources)
│   │   │   │   │   │   ├── prospeo-recherche.md → Prospeo : la base de contacts comme couche de données (skill ressources)
│   │   │   │   │   │   ├── regles-dedup.md → Règles de dédoublonnage (skill ressources)
│   │   │   │   │   │   ├── scoring-tam.md → Scorer un marché adressable (skill ressources)
│   │   │   │   │   │   └── sources-par-besoin.md → Sources par besoin (skill ressources)
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « construire-liste » : « sous-skills »
│   │   │   │   │   │   ├── cartographier-personas/ → sous-partie du skill « construire-liste » : « sous-skills/cartographier-personas »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « cartographier-personas » — >
│   │   │   │   │   │   ├── dedoublonner-liste/ → sous-partie du skill « construire-liste » : « sous-skills/dedoublonner-liste »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « dedoublonner-liste » — >
│   │   │   │   │   │   ├── definir-icp/ → sous-partie du skill « construire-liste » : « sous-skills/definir-icp »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « definir-icp » — >
│   │   │   │   │   │   ├── nettoyer-verifier/ → sous-partie du skill « construire-liste » : « sous-skills/nettoyer-verifier »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « nettoyer-verifier » — >
│   │   │   │   │   │   ├── qualifier-comptes/ → sous-partie du skill « construire-liste » : « sous-skills/qualifier-comptes »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « qualifier-comptes » — >
│   │   │   │   │   │   ├── selectionner-comptes/ → sous-partie du skill « construire-liste » : « sous-skills/selectionner-comptes »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « selectionner-comptes » — >
│   │   │   │   │   │   ├── sourcer-entreprises/ → sous-partie du skill « construire-liste » : « sous-skills/sourcer-entreprises »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « sourcer-entreprises » — >
│   │   │   │   │   │   └── sourcer-personnes/ → sous-partie du skill « construire-liste » : « sous-skills/sourcer-personnes »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « sourcer-personnes » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « construire-liste » — >
│   │   │   │   ├── construire-requete-salesnav/ → skill Superfounder « construire-requete-salesnav » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « construire-requete-salesnav » : « scripts »
│   │   │   │   │   │   └── construire_requete_salesnav.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « construire-requete-salesnav » — >
│   │   │   │   ├── create-skill/ → skill Superfounder « create-skill » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « create-skill » — "Transformer une tâche faite au moins trois fois à la main en skill réutilisable dans 10_Skills/ : cadrage du…
│   │   │   │   ├── crm/ → skill Superfounder « crm » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « crm » : « scripts »
│   │   │   │   │   │   └── crm.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « crm » — >
│   │   │   │   ├── daily-review/ → skill Superfounder « daily-review » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « daily-review » — Reflexion quotidienne guidee : energie, wins, frictions, apprentissage, focus du lendemain. Ecrit dans le Dai…
│   │   │   │   ├── dedoublonner/ → skill Superfounder « dedoublonner » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « dedoublonner » : « scripts »
│   │   │   │   │   │   └── dedoublonner.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « dedoublonner » — >
│   │   │   │   ├── detecter-signaux/ → skill Superfounder « detecter-signaux » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « detecter-signaux » : « ressources »
│   │   │   │   │   │   ├── bareme-signaux.md → Barème des signaux (skill ressources)
│   │   │   │   │   │   ├── detection-par-signal.md → Détection par signal : les 33 déclencheurs principaux (skill ressources)
│   │   │   │   │   │   ├── execution-signaux.md → Exécution : le script des signaux (verbe detecter_signal, trois sources) (skill ressources)
│   │   │   │   │   │   ├── fenetres-fraicheur.md → Fenêtres de fraîcheur par signal (skill ressources)
│   │   │   │   │   │   ├── plays-signaux.md → Les 11 plays : du signal à la campagne (skill ressources)
│   │   │   │   │   │   ├── signaux-6-coeur.md → Les 6 signaux de cœur, classés par corrélation d'achat (skill ressources)
│   │   │   │   │   │   ├── taxonomie-declencheurs.md → Taxonomie des déclencheurs : 137 raisons d'écrire à quelqu'un (skill ressources)
│   │   │   │   │   │   └── test-et-alors.md → Le test "et alors ?" (skill ressources)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « detecter-signaux » : « scripts »
│   │   │   │   │   │   └── detecter_signal.py → script exécutable du skill « scripts »
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « detecter-signaux » : « sous-skills »
│   │   │   │   │   │   ├── a-publie/ → sous-partie du skill « detecter-signaux » : « sous-skills/a-publie »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « a-publie » — >
│   │   │   │   │   │   ├── abonnes-entreprise/ → sous-partie du skill « detecter-signaux » : « sous-skills/abonnes-entreprise »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « abonnes-entreprise » — >
│   │   │   │   │   │   ├── changement-poste/ → sous-partie du skill « detecter-signaux » : « sous-skills/changement-poste »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « changement-poste » — >
│   │   │   │   │   │   ├── changement-techno/ → sous-partie du skill « detecter-signaux » : « sous-skills/changement-techno »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « changement-techno » — >
│   │   │   │   │   │   ├── engagement-contenu/ → sous-partie du skill « detecter-signaux » : « sous-skills/engagement-contenu »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « engagement-contenu » — >
│   │   │   │   │   │   ├── evenements-entreprise/ → sous-partie du skill « detecter-signaux » : « sous-skills/evenements-entreprise »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « evenements-entreprise » — >
│   │   │   │   │   │   ├── levee-fonds/ → sous-partie du skill « detecter-signaux » : « sous-skills/levee-fonds »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « levee-fonds » — >
│   │   │   │   │   │   ├── multi-signaux/ → sous-partie du skill « detecter-signaux » : « sous-skills/multi-signaux »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « multi-signaux » — >
│   │   │   │   │   │   ├── recrutement/ → sous-partie du skill « detecter-signaux » : « sous-skills/recrutement »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « recrutement » — >
│   │   │   │   │   │   ├── signaux-concurrents/ → sous-partie du skill « detecter-signaux » : « sous-skills/signaux-concurrents »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « signaux-concurrents » — >
│   │   │   │   │   │   └── visite-profil/ → sous-partie du skill « detecter-signaux » : « sous-skills/visite-profil »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « visite-profil » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « detecter-signaux » — >
│   │   │   │   ├── done/ → skill Superfounder « done » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « done » — "Fin de session : extraction des décisions, faits, préférences, contradictions et ressources, puis ruissellem…
│   │   │   │   ├── enrichir-entreprise/ → skill Superfounder « enrichir-entreprise » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « enrichir-entreprise » : « scripts »
│   │   │   │   │   │   ├── detecter_techno.py → script exécutable du skill « scripts »
│   │   │   │   │   │   ├── enrichir_entreprise.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── scraper_pubs.py → script exécutable du skill « scripts »
│   │   │   │   │   ├── pubs.md → Option pubs : les pubs actives d'une entreprise (verbe scraper_pubs) (skill enrichir-entreprise)
│   │   │   │   │   ├── SKILL.md → skill Superfounder « enrichir-entreprise » — >
│   │   │   │   │   └── techno.md → Option techno : la stack technique d'un domaine (verbe detecter_techno) (skill enrichir-entreprise)
│   │   │   │   ├── enrichir-personne/ → skill Superfounder « enrichir-personne » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « enrichir-personne » : « scripts »
│   │   │   │   │   │   └── enrichir_personne.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « enrichir-personne » — >
│   │   │   │   ├── envoyer-sequence/ → skill Superfounder « envoyer-sequence » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « envoyer-sequence » : « scripts »
│   │   │   │   │   │   ├── envoyer_lemlist.py → script exécutable du skill « scripts »
│   │   │   │   │   │   ├── envoyer_linkedin.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── preparer_import_lemlist.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « envoyer-sequence » — >
│   │   │   │   ├── exporter-salesnav/ → skill Superfounder « exporter-salesnav » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « exporter-salesnav » — >
│   │   │   │   ├── find-skills/ → skill Superfounder « find-skills » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « find-skills » — Helps users discover and install agent skills when they ask questions like "how do I do X", "find a skill for…
│   │   │   │   ├── import/ → skill Superfounder « import » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « import » — "Importer un gros lot (notes, exports de conversations ChatGPT ou Claude, PDF, dossier déposé) dans le second…
│   │   │   │   ├── inbox-processor/ → skill Superfounder « inbox-processor » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « inbox-processor » — "Vider 00_Inbox/ : chaque item est lu, typé, puis routé vers un projet, un département, un client, 08_Ressour…
│   │   │   │   ├── infographie/ → skill Superfounder « infographie » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « infographie » : « ressources »
│   │   │   │   │   │   ├── bibliotheque-structures.md → La bibliothèque des structures (skill ressources)
│   │   │   │   │   │   ├── copywriting-visuel.md → Le copywriting visuel (skill ressources)
│   │   │   │   │   │   ├── format-donnees.md → Le format de data.json et les huit gabarits (skill ressources)
│   │   │   │   │   │   ├── lecture-charte.md → Lire la charte avant de designer (skill ressources)
│   │   │   │   │   │   └── prompt-generation.md → Le prompt de génération, et les moteurs (skill ressources)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « infographie » : « scripts »
│   │   │   │   │   │   ├── gabarits_html.py → script exécutable du skill « scripts »
│   │   │   │   │   │   ├── generer_image.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── rendre_infographie.py → script exécutable du skill « scripts »
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « infographie » : « sous-skills »
│   │   │   │   │   │   ├── brief-visuel/ → sous-partie du skill « infographie » : « sous-skills/brief-visuel »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « brief-visuel » — >
│   │   │   │   │   │   ├── carnet-manuscrit/ → sous-partie du skill « infographie » : « sous-skills/carnet-manuscrit »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « carnet-manuscrit » — >
│   │   │   │   │   │   ├── infographie-editoriale/ → sous-partie du skill « infographie » : « sous-skills/infographie-editoriale »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « infographie-editoriale » — >
│   │   │   │   │   │   ├── reprise/ → sous-partie du skill « infographie » : « sous-skills/reprise »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « reprise » — >
│   │   │   │   │   │   └── sketchnote-tableau-blanc/ → sous-partie du skill « infographie » : « sous-skills/sketchnote-tableau-blanc »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « sketchnote-tableau-blanc » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « infographie » — >
│   │   │   │   ├── installer-contenu/ → skill Superfounder « installer-contenu » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « installer-contenu » — >
│   │   │   │   ├── installer-gtm/ → skill Superfounder « installer-gtm » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « installer-gtm » — >
│   │   │   │   ├── installer-second-cerveau/ → skill Superfounder « installer-second-cerveau » (SKILL.md + scripts)
│   │   │   │   │   ├── references/ → sous-partie du skill « installer-second-cerveau » : « references »
│   │   │   │   │   │   └── guide-complet.md → Guide : Construire votre infrastructure Claude (skill references)
│   │   │   │   │   └── SKILL.md → skill Superfounder « installer-second-cerveau » — Construit le second cerveau de l'utilisateur, le socle que tous les autres skills lisent avant d'agir : 01_Ab…
│   │   │   │   ├── linkedin/ → skill Superfounder « linkedin » (SKILL.md + scripts)
│   │   │   │   │   ├── ressources/ → sous-partie du skill « linkedin » : « ressources »
│   │   │   │   │   │   ├── algorithme.md → Comment le fil LinkedIn distribue un post (skill ressources)
│   │   │   │   │   │   ├── analyse-performance.md → Analyser ses propres posts (skill ressources)
│   │   │   │   │   │   ├── checklist-qualite.md → Checklist qualite - Posts LinkedIn (skill ressources)
│   │   │   │   │   │   ├── exemples-educatif.md → Exemples de posts Educatifs/Actionnables performants (skill ressources)
│   │   │   │   │   │   ├── exemples-hot-take.md → Exemples de posts Opinion / Hot Take performants (skill ressources)
│   │   │   │   │   │   ├── exemples-lead-magnet.md → Exemples de posts Lead Magnet performants (skill ressources)
│   │   │   │   │   │   ├── exemples-storytelling.md → Exemples de posts Aspirational / Storytelling performants (skill ressources)
│   │   │   │   │   │   ├── formules-de-hooks.md → Bibliotheque de Hooks LinkedIn (skill ressources)
│   │   │   │   │   │   ├── frameworks-narratifs.md → Frameworks narratifs pour le corps d'un post (skill ressources)
│   │   │   │   │   │   ├── frameworks-strategie.md → Frameworks de formation - Reference strategie contenu LinkedIn (skill ressources)
│   │   │   │   │   │   ├── profil.md → Le profil comme page de conversion (skill ressources)
│   │   │   │   │   │   ├── structures-de-post.md → Templates de posts LinkedIn (skill ressources)
│   │   │   │   │   │   ├── veines-et-questions.md → Les 8 veines universelles + banque de questions d'amorce (skill ressources)
│   │   │   │   │   │   └── voix.md → Guide de voix - Calibrage de ta voix LinkedIn (skill ressources)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « linkedin » : « scripts »
│   │   │   │   │   │   ├── abonnes.py → script exécutable du skill « scripts »
│   │   │   │   │   │   ├── veille.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── veille_createurs.py → script exécutable du skill « scripts »
│   │   │   │   │   ├── sous-skills/ → sous-partie du skill « linkedin » : « sous-skills »
│   │   │   │   │   │   ├── cta/ → sous-partie du skill « linkedin » : « sous-skills/cta »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « cta » — >
│   │   │   │   │   │   ├── educatif/ → sous-partie du skill « linkedin » : « sous-skills/educatif »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « educatif » — >
│   │   │   │   │   │   ├── engagement/ → sous-partie du skill « linkedin » : « sous-skills/engagement »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « engagement » — >
│   │   │   │   │   │   ├── formats/ → sous-partie du skill « linkedin » : « sous-skills/formats »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « formats » — >
│   │   │   │   │   │   ├── hooks/ → sous-partie du skill « linkedin » : « sous-skills/hooks »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « hooks » — >
│   │   │   │   │   │   ├── hot-take/ → sous-partie du skill « linkedin » : « sous-skills/hot-take »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « hot-take » — >
│   │   │   │   │   │   ├── ideation/ → sous-partie du skill « linkedin » : « sous-skills/ideation »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « ideation » — >
│   │   │   │   │   │   ├── interview/ → sous-partie du skill « linkedin » : « sous-skills/interview »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « interview » — >
│   │   │   │   │   │   ├── lead-magnet/ → sous-partie du skill « linkedin » : « sous-skills/lead-magnet »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « lead-magnet » — >
│   │   │   │   │   │   ├── optimiser/ → sous-partie du skill « linkedin » : « sous-skills/optimiser »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « optimiser » — >
│   │   │   │   │   │   ├── performance/ → sous-partie du skill « linkedin » : « sous-skills/performance »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « performance » — >
│   │   │   │   │   │   ├── profil/ → sous-partie du skill « linkedin » : « sous-skills/profil »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « profil » — >
│   │   │   │   │   │   ├── publier/ → sous-partie du skill « linkedin » : « sous-skills/publier »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « publier » — >
│   │   │   │   │   │   ├── recycler/ → sous-partie du skill « linkedin » : « sous-skills/recycler »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « recycler » — >
│   │   │   │   │   │   ├── storytelling/ → sous-partie du skill « linkedin » : « sous-skills/storytelling »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « storytelling » — >
│   │   │   │   │   │   ├── veille/ → sous-partie du skill « linkedin » : « sous-skills/veille »
│   │   │   │   │   │   │   └── SKILL.md → skill Superfounder « veille » — >
│   │   │   │   │   │   └── veille-createurs/ → sous-partie du skill « linkedin » : « sous-skills/veille-createurs »
│   │   │   │   │   │       └── SKILL.md → skill Superfounder « veille-createurs » — >
│   │   │   │   │   └── SKILL.md → skill Superfounder « linkedin » — >
│   │   │   │   ├── lint/ → skill Superfounder « lint » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « lint » — "Audit de santé du workspace ou d'un seul dossier : notes manquantes, sections Où on en est périmées, contrad…
│   │   │   │   ├── map-process/ → skill Superfounder « map-process » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « map-process » — Cartographier tous les process recurrents (perso et pro) par frequence, et reflechir a leur optimisation avec…
│   │   │   │   ├── notes-permanentes/ → skill Superfounder « notes-permanentes » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « notes-permanentes » — Transformer des sources (highlights, transcripts, articles, livres) en pages de connaissance integrees au wik…
│   │   │   │   ├── orchestrator/ → skill Superfounder « orchestrator » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « orchestrator » — Route une demande vers le bon agent persona, charge son second cerveau, délègue aux skills du noyau. À utilis…
│   │   │   │   ├── planifier-post/ → skill Superfounder « planifier-post » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « planifier-post » : « scripts »
│   │   │   │   │   │   └── planifier_post.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « planifier-post » — >
│   │   │   │   ├── publications-entreprise/ → skill Superfounder « publications-entreprise » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « publications-entreprise » : « scripts »
│   │   │   │   │   │   └── client.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « publications-entreprise » — >
│   │   │   │   ├── qualifier-liste/ → skill Superfounder « qualifier-liste » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « qualifier-liste » : « scripts »
│   │   │   │   │   │   ├── finaliser_qualification.py → script exécutable du skill « scripts »
│   │   │   │   │   │   └── pre_qualifier.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « qualifier-liste » — >
│   │   │   │   ├── repondre-commentaires/ → skill Superfounder « repondre-commentaires » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « repondre-commentaires » : « scripts »
│   │   │   │   │   │   └── client.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « repondre-commentaires » — >
│   │   │   │   ├── scraper-engagement/ → skill Superfounder « scraper-engagement » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « scraper-engagement » : « scripts »
│   │   │   │   │   │   └── scraper_engagement.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « scraper-engagement » — >
│   │   │   │   ├── scraper-offres-emploi/ → skill Superfounder « scraper-offres-emploi » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « scraper-offres-emploi » : « scripts »
│   │   │   │   │   │   ├── intermediaires-exclus.csv → tableur du skill « scripts »
│   │   │   │   │   │   └── scraper_offres_emploi.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « scraper-offres-emploi » — >
│   │   │   │   ├── strategie-contenu/ → skill Superfounder « strategie-contenu » (SKILL.md + scripts)
│   │   │   │   │   └── SKILL.md → skill Superfounder « strategie-contenu » — >
│   │   │   │   ├── trouver-email/ → skill Superfounder « trouver-email » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-email » : « scripts »
│   │   │   │   │   │   └── trouver_email.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-email » — >
│   │   │   │   ├── trouver-entreprises/ → skill Superfounder « trouver-entreprises » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-entreprises » : « scripts »
│   │   │   │   │   │   └── trouver_entreprises.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-entreprises » — >
│   │   │   │   ├── trouver-lookalikes/ → skill Superfounder « trouver-lookalikes » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-lookalikes » : « scripts »
│   │   │   │   │   │   └── trouver_lookalikes.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-lookalikes » — >
│   │   │   │   ├── trouver-personnes/ → skill Superfounder « trouver-personnes » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-personnes » : « scripts »
│   │   │   │   │   │   └── trouver_personnes.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-personnes » — >
│   │   │   │   ├── trouver-telephone/ → skill Superfounder « trouver-telephone » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-telephone » : « scripts »
│   │   │   │   │   │   └── trouver_telephone.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-telephone » — >
│   │   │   │   ├── trouver-url-linkedin/ → skill Superfounder « trouver-url-linkedin » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « trouver-url-linkedin » : « scripts »
│   │   │   │   │   │   └── trouver_url_linkedin.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « trouver-url-linkedin » — >
│   │   │   │   ├── verifier-reponses/ → skill Superfounder « verifier-reponses » (SKILL.md + scripts)
│   │   │   │   │   ├── scripts/ → sous-partie du skill « verifier-reponses » : « scripts »
│   │   │   │   │   │   └── verifier_reponses.py → script exécutable du skill « scripts »
│   │   │   │   │   └── SKILL.md → skill Superfounder « verifier-reponses » — >
│   │   │   │   └── weekly-review/ → skill Superfounder « weekly-review » (SKILL.md + scripts)
│   │   │   │       └── SKILL.md → skill Superfounder « weekly-review » — "Bilan de la semaine écoulée, report des tâches non cochées, intentions transverses, plan de la semaine suiva…
│   │   │   ├── 11_Archives/ → archives du noyau Superfounder
│   │   │   │   └── Archives.md → doc « Archives »
│   │   │   ├── cross-persona/ → synergies et livrables multi-agents (jamais dans le dossier d'un agent)
│   │   │   │   ├── matrice-comparative.md → matrice comparative des agents (secteurs, offres, cibles)
│   │   │   │   └── synergies.md → synergies identifiées entre les 13 agents
│   │   │   ├── docs/ → docs du noyau : second cerveau, prospection, contenu
│   │   │   │   ├── contenu.md → doc « Le contenu : mode d'emploi »
│   │   │   │   ├── conventions-gtm.md → doc « Conventions de construction du module GTM »
│   │   │   │   ├── prospection.md → doc « Le module GTM : mode d'emploi »
│   │   │   │   └── second-cerveau.md → doc « Le second cerveau »
│   │   │   ├── personas/ → les 13 agents (un slug = un dirigeant) + _template
│   │   │   │   ├── _template/ → squelette vide pour créer un nouvel agent
│   │   │   │   │   ├── persona.json → données « persona » du persona _template
│   │   │   │   │   └── README.md → Template nouvel agent — persona _template
│   │   │   │   ├── alexandre-uzan/ → agent : Alexandre Uzan — Actiom / EZRA Formation — formation pro Qualiopi/CPF/OPCO
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona alexandre-uzan
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona alexandre-uzan)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona alexandre-uzan)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona alexandre-uzan)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona alexandre-uzan
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona alexandre-uzan
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona alexandre-uzan
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona alexandre-uzan
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona alexandre-uzan
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona alexandre-uzan
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona alexandre-uzan
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   ├── Branding.md → Branding — persona alexandre-uzan
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona alexandre-uzan)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Projets.md → Projets — persona alexandre-uzan
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona alexandre-uzan
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona alexandre-uzan
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : Actiom Formation — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona alexandre-uzan
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona alexandre-uzan
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona alexandre-uzan
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona alexandre-uzan
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona alexandre-uzan
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona alexandre-uzan
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona alexandre-uzan
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona alexandre-uzan
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona alexandre-uzan
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona alexandre-uzan
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona alexandre-uzan
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona alexandre-uzan
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona alexandre-uzan
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona alexandre-uzan
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Departements.md → Départements — persona alexandre-uzan
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Clients.md → Clients — persona alexandre-uzan
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona alexandre-uzan
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona alexandre-uzan
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona alexandre-uzan
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona alexandre-uzan
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona alexandre-uzan
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona alexandre-uzan
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona alexandre-uzan
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona alexandre-uzan
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona alexandre-uzan
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona alexandre-uzan
│   │   │   │   │   │   │   └── Veille.md → Veille — persona alexandre-uzan
│   │   │   │   │   │   └── Ressources.md → Ressources — persona alexandre-uzan
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona alexandre-uzan)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona alexandre-uzan)
│   │   │   │   │   │   └── Journal.md → Journal — persona alexandre-uzan
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona alexandre-uzan
│   │   │   │   │   ├── .source-repo → .source-repo (persona alexandre-uzan)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Alexandre Uzan (slug, entreprise, socle, départements)
│   │   │   │   ├── amelle-elkhabli/ → agent : Amelle Elkhabli — OpenCertif — certifications IT (Certiport, Pearson VUE)
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona amelle-elkhabli
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona amelle-elkhabli)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona amelle-elkhabli)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona amelle-elkhabli)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona amelle-elkhabli
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona amelle-elkhabli
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona amelle-elkhabli
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona amelle-elkhabli
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona amelle-elkhabli
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona amelle-elkhabli
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona amelle-elkhabli
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── Branding.md → Branding — persona amelle-elkhabli
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona amelle-elkhabli)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Projets.md → Projets — persona amelle-elkhabli
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona amelle-elkhabli
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona amelle-elkhabli
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : écoles et organismes de formation — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona amelle-elkhabli
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona amelle-elkhabli
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona amelle-elkhabli
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona amelle-elkhabli
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona amelle-elkhabli
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona amelle-elkhabli
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona amelle-elkhabli
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona amelle-elkhabli
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona amelle-elkhabli
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona amelle-elkhabli
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Departements.md → Départements — persona amelle-elkhabli
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Clients.md → Clients — persona amelle-elkhabli
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona amelle-elkhabli
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona amelle-elkhabli
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona amelle-elkhabli
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona amelle-elkhabli
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona amelle-elkhabli
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona amelle-elkhabli
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona amelle-elkhabli
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona amelle-elkhabli
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona amelle-elkhabli
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona amelle-elkhabli
│   │   │   │   │   │   │   └── Veille.md → Veille — persona amelle-elkhabli
│   │   │   │   │   │   └── Ressources.md → Ressources — persona amelle-elkhabli
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona amelle-elkhabli)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona amelle-elkhabli)
│   │   │   │   │   │   └── Journal.md → Journal — persona amelle-elkhabli
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona amelle-elkhabli
│   │   │   │   │   ├── .source-repo → .source-repo (persona amelle-elkhabli)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Amelle Elkhabli (slug, entreprise, socle, départements)
│   │   │   │   ├── antony-frandsen/ → agent : Antony Frandsen — La Villa Vape — boutiques vape / franchise
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona antony-frandsen
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona antony-frandsen)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona antony-frandsen)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona antony-frandsen)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona antony-frandsen
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona antony-frandsen
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona antony-frandsen
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona antony-frandsen
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona antony-frandsen
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona antony-frandsen
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona antony-frandsen
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   ├── Branding.md → Branding — persona antony-frandsen
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona antony-frandsen)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Projets.md → Projets — persona antony-frandsen
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona antony-frandsen
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona antony-frandsen
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona antony-frandsen
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona antony-frandsen
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona antony-frandsen
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-23.md → Premiers messages : La Villa Vape — persona antony-frandsen
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona antony-frandsen
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona antony-frandsen
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona antony-frandsen
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona antony-frandsen
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona antony-frandsen
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona antony-frandsen
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona antony-frandsen
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona antony-frandsen
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona antony-frandsen
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona antony-frandsen
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona antony-frandsen
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona antony-frandsen
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona antony-frandsen
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona antony-frandsen
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona antony-frandsen
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona antony-frandsen
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona antony-frandsen
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona antony-frandsen
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Departements.md → Départements — persona antony-frandsen
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Clients.md → Clients — persona antony-frandsen
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona antony-frandsen
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona antony-frandsen
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona antony-frandsen
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona antony-frandsen
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona antony-frandsen
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona antony-frandsen
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona antony-frandsen
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona antony-frandsen
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona antony-frandsen
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona antony-frandsen
│   │   │   │   │   │   │   └── Veille.md → Veille — persona antony-frandsen
│   │   │   │   │   │   └── Ressources.md → Ressources — persona antony-frandsen
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona antony-frandsen)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona antony-frandsen)
│   │   │   │   │   │   └── Journal.md → Journal — persona antony-frandsen
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona antony-frandsen
│   │   │   │   │   ├── .source-repo → .source-repo (persona antony-frandsen)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Antony Frandsen (slug, entreprise, socle, départements)
│   │   │   │   ├── aymar-destremau/ → agent : Aymar Destremau — Banger ! — agence vidéo pub (Meta, TikTok)
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona aymar-destremau
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona aymar-destremau)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona aymar-destremau)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona aymar-destremau)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona aymar-destremau
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona aymar-destremau
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona aymar-destremau
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona aymar-destremau
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona aymar-destremau
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona aymar-destremau
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona aymar-destremau
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   ├── Branding.md → Branding — persona aymar-destremau
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona aymar-destremau)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Projets.md → Projets — persona aymar-destremau
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona aymar-destremau
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona aymar-destremau
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona aymar-destremau
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona aymar-destremau
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona aymar-destremau
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-25.md → Premiers messages : marques e-commerce qui achètent de la pub vidéo — persona aymar-destremau
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona aymar-destremau
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona aymar-destremau
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona aymar-destremau
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona aymar-destremau
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── Content-Brain/ → cerveau de contenu (base de connaissances + calendrier éditorial)
│   │   │   │   │   │   │   │   ├── 01_Strategie/ → étape 1 — stratégie
│   │   │   │   │   │   │   │   │   ├── Posts-de-reference.md → Posts de référence — persona aymar-destremau
│   │   │   │   │   │   │   │   │   └── Strategie-contenu.md → Stratégie de contenu — persona aymar-destremau
│   │   │   │   │   │   │   │   ├── 02_Veille/ → étape 2 — veille
│   │   │   │   │   │   │   │   │   ├── Inspirations/ → inspirations
│   │   │   │   │   │   │   │   │   │   └── Inspirations.md → Inspirations — persona aymar-destremau
│   │   │   │   │   │   │   │   │   ├── Marche/ → marché (études, tendances)
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   └── Sources-veille.json → données « Sources-veille » du persona aymar-destremau
│   │   │   │   │   │   │   │   ├── 03_Base-de-connaissances/ → étape 3 — base de connaissances (Sources : posts, newsletters, docs, calls)
│   │   │   │   │   │   │   │   │   ├── Enseignements/ → enseignements tirés
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── Histoires/ → histoires et études de cas
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── Methodes/ → méthodes et process
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── Preuves/ → preuves (captures, résultats)
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   └── Sources/ → sources importées (posts, newsletters, docs, calls)
│   │   │   │   │   │   │   │   │       ├── Calls/ → archives d'appels (transcripts)
│   │   │   │   │   │   │   │   │       │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │       ├── Docs/ → archives de documents
│   │   │   │   │   │   │   │   │       │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │       ├── Newsletters/ → archives de newsletters
│   │   │   │   │   │   │   │   │       │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │       └── Posts/ → archives de posts
│   │   │   │   │   │   │   │   │           └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── 04_Idees/ → étape 4 — idées de contenu
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── 05_Calendrier-editorial/ → étape 5 — calendrier éditorial (Recycles)
│   │   │   │   │   │   │   │   │   ├── Brouillons/ → brouillons
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── Publies/ → contenus déjà publiés
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   ├── Recycles/ → contenus recyclés (rediffusion)
│   │   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   │   └── Calendrier.md → Calendrier éditorial — persona aymar-destremau
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Content-Brain.md → Content Brain — persona aymar-destremau
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── LinkedIn.md → LinkedIn — persona aymar-destremau
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona aymar-destremau
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona aymar-destremau
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona aymar-destremau
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona aymar-destremau
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona aymar-destremau
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona aymar-destremau
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona aymar-destremau
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona aymar-destremau
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona aymar-destremau
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Departements.md → Départements — persona aymar-destremau
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Clients.md → Clients — persona aymar-destremau
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona aymar-destremau
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona aymar-destremau
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona aymar-destremau
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona aymar-destremau
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona aymar-destremau
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona aymar-destremau
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona aymar-destremau
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona aymar-destremau
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona aymar-destremau
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona aymar-destremau
│   │   │   │   │   │   │   └── Veille.md → Veille — persona aymar-destremau
│   │   │   │   │   │   └── Ressources.md → Ressources — persona aymar-destremau
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona aymar-destremau)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona aymar-destremau)
│   │   │   │   │   │   └── Journal.md → Journal — persona aymar-destremau
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona aymar-destremau
│   │   │   │   │   ├── .source-repo → .source-repo (persona aymar-destremau)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Aymar Destremau (slug, entreprise, socle, départements)
│   │   │   │   ├── jean-yves-pelicier/ → agent : Jean-Yves Pélicier — INOVAFI — aides publiques / innovation
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona jean-yves-pelicier
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona jean-yves-pelicier)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona jean-yves-pelicier
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona jean-yves-pelicier
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── Branding.md → Branding — persona jean-yves-pelicier
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona jean-yves-pelicier)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Projets.md → Projets — persona jean-yves-pelicier
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona jean-yves-pelicier
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : DG et DAF de PME industrielles — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona jean-yves-pelicier
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona jean-yves-pelicier
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona jean-yves-pelicier
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona jean-yves-pelicier
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona jean-yves-pelicier
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona jean-yves-pelicier
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona jean-yves-pelicier
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Departements.md → Départements — persona jean-yves-pelicier
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Clients.md → Clients — persona jean-yves-pelicier
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona jean-yves-pelicier
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona jean-yves-pelicier
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona jean-yves-pelicier
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona jean-yves-pelicier
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona jean-yves-pelicier
│   │   │   │   │   │   │   └── Veille.md → Veille — persona jean-yves-pelicier
│   │   │   │   │   │   └── Ressources.md → Ressources — persona jean-yves-pelicier
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona jean-yves-pelicier)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona jean-yves-pelicier)
│   │   │   │   │   │   └── Journal.md → Journal — persona jean-yves-pelicier
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona jean-yves-pelicier
│   │   │   │   │   ├── .source-repo → .source-repo (persona jean-yves-pelicier)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Jean-Yves Pélicier (slug, entreprise, socle, départements)
│   │   │   │   ├── laurent-dasnois/ → agent : Laurent Dasnois — Gallys — transmission de PME
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona laurent-dasnois
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona laurent-dasnois)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona laurent-dasnois)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona laurent-dasnois)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona laurent-dasnois
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona laurent-dasnois
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona laurent-dasnois
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona laurent-dasnois
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona laurent-dasnois
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona laurent-dasnois
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona laurent-dasnois
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   ├── Branding.md → Branding — persona laurent-dasnois
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona laurent-dasnois)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Projets.md → Projets — persona laurent-dasnois
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona laurent-dasnois
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona laurent-dasnois
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-23.md → Premiers messages : Gallys — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona laurent-dasnois
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona laurent-dasnois
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona laurent-dasnois
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona laurent-dasnois
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona laurent-dasnois
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona laurent-dasnois
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona laurent-dasnois
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona laurent-dasnois
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona laurent-dasnois
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona laurent-dasnois
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona laurent-dasnois
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona laurent-dasnois
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona laurent-dasnois
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona laurent-dasnois
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Departements.md → Départements — persona laurent-dasnois
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Clients.md → Clients — persona laurent-dasnois
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona laurent-dasnois
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona laurent-dasnois
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona laurent-dasnois
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona laurent-dasnois
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona laurent-dasnois
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona laurent-dasnois
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona laurent-dasnois
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona laurent-dasnois
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona laurent-dasnois
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona laurent-dasnois
│   │   │   │   │   │   │   └── Veille.md → Veille — persona laurent-dasnois
│   │   │   │   │   │   └── Ressources.md → Ressources — persona laurent-dasnois
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona laurent-dasnois)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona laurent-dasnois)
│   │   │   │   │   │   └── Journal.md → Journal — persona laurent-dasnois
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona laurent-dasnois
│   │   │   │   │   ├── .source-repo → .source-repo (persona laurent-dasnois)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Laurent Dasnois (slug, entreprise, socle, départements)
│   │   │   │   ├── leonard-azria/ → agent : Leonard Azria — AccessMedia — contenus éditoriaux (Figaro)
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona leonard-azria
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona leonard-azria)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona leonard-azria)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona leonard-azria)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona leonard-azria
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona leonard-azria
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona leonard-azria
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona leonard-azria
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona leonard-azria
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona leonard-azria
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona leonard-azria
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   ├── Branding.md → Branding — persona leonard-azria
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona leonard-azria)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Projets.md → Projets — persona leonard-azria
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona leonard-azria
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona leonard-azria
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona leonard-azria
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona leonard-azria
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona leonard-azria
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : AccessMedia — persona leonard-azria
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona leonard-azria
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona leonard-azria
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona leonard-azria
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona leonard-azria
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona leonard-azria
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona leonard-azria
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona leonard-azria
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona leonard-azria
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona leonard-azria
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona leonard-azria
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona leonard-azria
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona leonard-azria
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona leonard-azria
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona leonard-azria
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona leonard-azria
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona leonard-azria
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona leonard-azria
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona leonard-azria
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Departements.md → Départements — persona leonard-azria
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Clients.md → Clients — persona leonard-azria
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona leonard-azria
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona leonard-azria
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona leonard-azria
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona leonard-azria
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona leonard-azria
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona leonard-azria
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona leonard-azria
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona leonard-azria
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona leonard-azria
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona leonard-azria
│   │   │   │   │   │   │   └── Veille.md → Veille — persona leonard-azria
│   │   │   │   │   │   └── Ressources.md → Ressources — persona leonard-azria
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona leonard-azria)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona leonard-azria)
│   │   │   │   │   │   └── Journal.md → Journal — persona leonard-azria
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona leonard-azria
│   │   │   │   │   ├── .source-repo → .source-repo (persona leonard-azria)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Leonard Azria (slug, entreprise, socle, départements)
│   │   │   │   ├── marc-merzoug/ → agent : Marc Merzoug — Cleversign — IA pour l'hôtellerie
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona marc-merzoug
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona marc-merzoug)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona marc-merzoug)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona marc-merzoug)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona marc-merzoug
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona marc-merzoug
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona marc-merzoug
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona marc-merzoug
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona marc-merzoug
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona marc-merzoug
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona marc-merzoug
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   ├── Branding.md → Branding — persona marc-merzoug
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona marc-merzoug)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Projets.md → Projets — persona marc-merzoug
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona marc-merzoug
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona marc-merzoug
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona marc-merzoug
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona marc-merzoug
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona marc-merzoug
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : formation IA pour l'hôtellerie — persona marc-merzoug
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona marc-merzoug
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona marc-merzoug
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona marc-merzoug
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona marc-merzoug
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona marc-merzoug
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona marc-merzoug
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona marc-merzoug
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona marc-merzoug
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona marc-merzoug
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona marc-merzoug
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona marc-merzoug
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona marc-merzoug
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona marc-merzoug
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona marc-merzoug
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona marc-merzoug
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona marc-merzoug
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona marc-merzoug
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona marc-merzoug
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Departements.md → Départements — persona marc-merzoug
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Clients.md → Clients — persona marc-merzoug
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona marc-merzoug
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona marc-merzoug
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona marc-merzoug
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona marc-merzoug
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona marc-merzoug
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona marc-merzoug
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona marc-merzoug
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona marc-merzoug
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona marc-merzoug
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona marc-merzoug
│   │   │   │   │   │   │   └── Veille.md → Veille — persona marc-merzoug
│   │   │   │   │   │   └── Ressources.md → Ressources — persona marc-merzoug
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona marc-merzoug)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona marc-merzoug)
│   │   │   │   │   │   └── Journal.md → Journal — persona marc-merzoug
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona marc-merzoug
│   │   │   │   │   ├── .source-repo → .source-repo (persona marc-merzoug)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Marc Merzoug (slug, entreprise, socle, départements)
│   │   │   │   ├── olivier-melina/ → agent : Olivier Melina — BZH Groupe Immobilier — immobilier d'entreprise
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona olivier-melina
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona olivier-melina)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona olivier-melina)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona olivier-melina)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona olivier-melina
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona olivier-melina
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona olivier-melina
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona olivier-melina
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona olivier-melina
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona olivier-melina
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona olivier-melina
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   ├── Branding.md → Branding — persona olivier-melina
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona olivier-melina)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Projets.md → Projets — persona olivier-melina
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona olivier-melina
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona olivier-melina
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona olivier-melina
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona olivier-melina
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona olivier-melina
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : dirigeants de TPE et PME du pays de Lorient — persona olivier-melina
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona olivier-melina
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona olivier-melina
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona olivier-melina
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona olivier-melina
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona olivier-melina
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona olivier-melina
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona olivier-melina
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona olivier-melina
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona olivier-melina
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona olivier-melina
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona olivier-melina
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona olivier-melina
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona olivier-melina
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona olivier-melina
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona olivier-melina
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona olivier-melina
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona olivier-melina
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona olivier-melina
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Departements.md → Départements — persona olivier-melina
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Clients.md → Clients — persona olivier-melina
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona olivier-melina
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona olivier-melina
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona olivier-melina
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona olivier-melina
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona olivier-melina
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona olivier-melina
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona olivier-melina
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona olivier-melina
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona olivier-melina
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona olivier-melina
│   │   │   │   │   │   │   └── Veille.md → Veille — persona olivier-melina
│   │   │   │   │   │   └── Ressources.md → Ressources — persona olivier-melina
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona olivier-melina)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona olivier-melina)
│   │   │   │   │   │   └── Journal.md → Journal — persona olivier-melina
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona olivier-melina
│   │   │   │   │   ├── .source-repo → .source-repo (persona olivier-melina)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Olivier Melina (slug, entreprise, socle, départements)
│   │   │   │   ├── patrick-lorrain/ → agent : Patrick Lorrain — Auto Marquage — flocage véhicules pro
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona patrick-lorrain
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona patrick-lorrain)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona patrick-lorrain)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona patrick-lorrain)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona patrick-lorrain
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona patrick-lorrain
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona patrick-lorrain
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona patrick-lorrain
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona patrick-lorrain
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona patrick-lorrain
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona patrick-lorrain
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   ├── Branding.md → Branding — persona patrick-lorrain
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona patrick-lorrain)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Projets.md → Projets — persona patrick-lorrain
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona patrick-lorrain
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona patrick-lorrain
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : Auto Marquage — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona patrick-lorrain
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona patrick-lorrain
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona patrick-lorrain
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona patrick-lorrain
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona patrick-lorrain
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona patrick-lorrain
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona patrick-lorrain
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona patrick-lorrain
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona patrick-lorrain
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona patrick-lorrain
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona patrick-lorrain
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona patrick-lorrain
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona patrick-lorrain
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona patrick-lorrain
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Departements.md → Départements — persona patrick-lorrain
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Clients.md → Clients — persona patrick-lorrain
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona patrick-lorrain
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona patrick-lorrain
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona patrick-lorrain
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona patrick-lorrain
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona patrick-lorrain
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona patrick-lorrain
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona patrick-lorrain
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona patrick-lorrain
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona patrick-lorrain
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona patrick-lorrain
│   │   │   │   │   │   │   └── Veille.md → Veille — persona patrick-lorrain
│   │   │   │   │   │   └── Ressources.md → Ressources — persona patrick-lorrain
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona patrick-lorrain)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona patrick-lorrain)
│   │   │   │   │   │   └── Journal.md → Journal — persona patrick-lorrain
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona patrick-lorrain
│   │   │   │   │   ├── .source-repo → .source-repo (persona patrick-lorrain)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Patrick Lorrain (slug, entreprise, socle, départements)
│   │   │   │   ├── polia-todorova/ → agent : Polia Todorova — Print and Pack EU — imprimerie / packaging
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona polia-todorova
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona polia-todorova)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona polia-todorova)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona polia-todorova)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona polia-todorova
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona polia-todorova
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona polia-todorova
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona polia-todorova
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona polia-todorova
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona polia-todorova
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona polia-todorova
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   ├── Branding.md → Branding — persona polia-todorova
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona polia-todorova)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Projets.md → Projets — persona polia-todorova
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona polia-todorova
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona polia-todorova
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona polia-todorova
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona polia-todorova
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona polia-todorova
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : Print and Pack EU — persona polia-todorova
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona polia-todorova
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona polia-todorova
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona polia-todorova
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona polia-todorova
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona polia-todorova
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona polia-todorova
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona polia-todorova
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona polia-todorova
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona polia-todorova
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona polia-todorova
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona polia-todorova
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona polia-todorova
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona polia-todorova
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona polia-todorova
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona polia-todorova
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona polia-todorova
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona polia-todorova
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona polia-todorova
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Departements.md → Départements — persona polia-todorova
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Clients.md → Clients — persona polia-todorova
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona polia-todorova
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona polia-todorova
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona polia-todorova
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona polia-todorova
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona polia-todorova
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona polia-todorova
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona polia-todorova
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona polia-todorova
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona polia-todorova
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona polia-todorova
│   │   │   │   │   │   │   └── Veille.md → Veille — persona polia-todorova
│   │   │   │   │   │   └── Ressources.md → Ressources — persona polia-todorova
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona polia-todorova)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona polia-todorova)
│   │   │   │   │   │   └── Journal.md → Journal — persona polia-todorova
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona polia-todorova
│   │   │   │   │   ├── .source-repo → .source-repo (persona polia-todorova)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Polia Todorova (slug, entreprise, socle, départements)
│   │   │   │   ├── thomas-lejeune/ → agent : Thomas Lejeune — Webdeclic — agence WordPress
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona thomas-lejeune
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona thomas-lejeune)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona thomas-lejeune)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona thomas-lejeune)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona thomas-lejeune
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona thomas-lejeune
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona thomas-lejeune
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona thomas-lejeune
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona thomas-lejeune
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona thomas-lejeune
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona thomas-lejeune
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   ├── Branding.md → Branding — persona thomas-lejeune
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona thomas-lejeune)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Projets.md → Projets — persona thomas-lejeune
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona thomas-lejeune
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona thomas-lejeune
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages de prospection — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona thomas-lejeune
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona thomas-lejeune
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona thomas-lejeune
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona thomas-lejeune
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona thomas-lejeune
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona thomas-lejeune
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona thomas-lejeune
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona thomas-lejeune
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona thomas-lejeune
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona thomas-lejeune
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona thomas-lejeune
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona thomas-lejeune
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona thomas-lejeune
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona thomas-lejeune
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Departements.md → Départements — persona thomas-lejeune
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Clients.md → Clients — persona thomas-lejeune
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona thomas-lejeune
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona thomas-lejeune
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona thomas-lejeune
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona thomas-lejeune
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona thomas-lejeune
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona thomas-lejeune
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona thomas-lejeune
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona thomas-lejeune
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona thomas-lejeune
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona thomas-lejeune
│   │   │   │   │   │   │   └── Veille.md → Veille — persona thomas-lejeune
│   │   │   │   │   │   └── Ressources.md → Ressources — persona thomas-lejeune
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona thomas-lejeune)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona thomas-lejeune)
│   │   │   │   │   │   └── Journal.md → Journal — persona thomas-lejeune
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona thomas-lejeune
│   │   │   │   │   ├── .source-repo → .source-repo (persona thomas-lejeune)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Thomas Lejeune (slug, entreprise, socle, départements)
│   │   │   │   ├── vincent-richet/ → agent : Vincent Richet — Groupe One XPerience — événementiel / transformation
│   │   │   │   │   ├── 00_Inbox/ → inbox du persona (entrées non triées)
│   │   │   │   │   │   ├── _import/ → fichiers importés en attente (déposés ici)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Inbox.md → Inbox — persona vincent-richet
│   │   │   │   │   ├── 01_About-Me/ → identité de l'agent (about-me, my-company, anti-ai-voice)
│   │   │   │   │   │   ├── about-me.md → identité de l'agent : qui il est, comment il écrit (persona vincent-richet)
│   │   │   │   │   │   ├── anti-ai-voice.md → voix interdite : comment NE PAS écrire (anti-IA détectable) (persona vincent-richet)
│   │   │   │   │   │   └── my-company.md → fiche entreprise de l'agent (offre, marché, preuves) (persona vincent-richet)
│   │   │   │   │   ├── 02_Contexte/ → contexte métier et historique de l'agent
│   │   │   │   │   │   ├── Clients-Problems-and-Messages.md → Clients, problèmes et messages — persona vincent-richet
│   │   │   │   │   │   ├── Constitution-Identity.md → Constitution et identité — persona vincent-richet
│   │   │   │   │   │   ├── Expertise-Standards-and-Landmines.md → Expertise, standards et pièges — persona vincent-richet
│   │   │   │   │   │   ├── Goals-and-Direction.md → Objectifs et direction — persona vincent-richet
│   │   │   │   │   │   ├── Life-and-Work-Reality.md → Réalité de vie et de travail — persona vincent-richet
│   │   │   │   │   │   ├── Offer-Positioning.md → Offre et positionnement — persona vincent-richet
│   │   │   │   │   │   └── Tone-and-Voice.md → Ton et voix — persona vincent-richet
│   │   │   │   │   ├── 03_Branding/ → branding du persona (charte, ton)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   ├── Branding.md → Branding — persona vincent-richet
│   │   │   │   │   │   └── charte-visuelle.md → charte visuelle de l'agent (couleurs, logo, style) (persona vincent-richet)
│   │   │   │   │   ├── 04_Projets/ → projets du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Projets.md → Projets — persona vincent-richet
│   │   │   │   │   ├── 05_Departements/ → départements de l'agent (GTM, Marketing, Vente, Produit, Finance-Compta, Strategie)
│   │   │   │   │   │   ├── Finance-Compta/ → module Finance-Compta
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   └── Finance-Compta.md → Finance-Compta — persona vincent-richet
│   │   │   │   │   │   ├── Go-to-Market/ → module Go-to-Market (prospection, listes, mailing, messages)
│   │   │   │   │   │   │   ├── Ciblage/ → ciblage / listes cibles
│   │   │   │   │   │   │   │   └── Ciblage.md → Ciblage : le niveau opérationnel de l'ICP — persona vincent-richet
│   │   │   │   │   │   │   ├── Listes-prospection/ → listes de prospection ciblées
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Listes-prospection.md → Listes-prospection — persona vincent-richet
│   │   │   │   │   │   │   ├── Mailing/ → campagnes de mailing
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Mailing.md → Mailing — persona vincent-richet
│   │   │   │   │   │   │   ├── Messages/ → messages types (séquences, relances, DM)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── Messages.md → Messages — persona vincent-richet
│   │   │   │   │   │   │   │   └── Premiers-messages_2026-11-19.md → Premiers messages : Groupe One XPerience — persona vincent-richet
│   │   │   │   │   │   │   ├── Signaux/ → signaux détectés (veille concurrentielle)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   ├── contexte.md → contexte.md : comment vous prospectez — persona vincent-richet
│   │   │   │   │   │   │   ├── GARDE-FOUS.md → GARDE-FOUS.md : ce qui protège votre compte, votre réputation et vos prospects — persona vincent-richet
│   │   │   │   │   │   │   ├── Go-to-Market.md → Go-to-Market — persona vincent-richet
│   │   │   │   │   │   │   └── OUTILS.md → OUTILS.md : quel outil fait quoi — persona vincent-richet
│   │   │   │   │   │   ├── Marketing/ → module Marketing (LinkedIn, vidéo, slides, newsletter, Content Brain)
│   │   │   │   │   │   │   ├── LinkedIn/ → contenus LinkedIn (formats, hooks, interviews, lead-magnets)
│   │   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── LinkedIn.md → LinkedIn — persona vincent-richet
│   │   │   │   │   │   │   │   ├── posts-de-reference.md → Posts de référence — persona vincent-richet
│   │   │   │   │   │   │   │   ├── sources-veille.json → données « sources-veille » du persona vincent-richet
│   │   │   │   │   │   │   │   ├── strategie-contenu.md → Stratégie de contenu — persona vincent-richet
│   │   │   │   │   │   │   │   └── swipe-file.md → Swipe file — persona vincent-richet
│   │   │   │   │   │   │   ├── Newsletter/ → newsletters
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Newsletter.md → Newsletter — persona vincent-richet
│   │   │   │   │   │   │   ├── Slides/ → contenus slides
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Slides.md → Slides — persona vincent-richet
│   │   │   │   │   │   │   ├── Video/ → contenus vidéo (briefs, scripts)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Video.md → Video — persona vincent-richet
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   └── Marketing.md → Marketing — persona vincent-richet
│   │   │   │   │   │   ├── Produit/ → module Produit
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   └── Produit.md → Produit — persona vincent-richet
│   │   │   │   │   │   ├── Strategie/ → module Stratégie
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   └── Strategie.md → Strategie — persona vincent-richet
│   │   │   │   │   │   ├── Vente/ → module Vente (pipeline, propositions)
│   │   │   │   │   │   │   ├── Pipeline/ → pipeline commercial (étapes, deals)
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Pipeline.md → Pipeline — persona vincent-richet
│   │   │   │   │   │   │   ├── Propositions/ → propositions commerciales
│   │   │   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── Propositions.md → Propositions — persona vincent-richet
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   └── Vente.md → Vente — persona vincent-richet
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Departements.md → Départements — persona vincent-richet
│   │   │   │   │   ├── 06_Clients/ → clients du persona
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Clients.md → Clients — persona vincent-richet
│   │   │   │   │   ├── 07_Meeting/ → meetings du persona (Prospects, Clients, Interne, Autres)
│   │   │   │   │   │   ├── Autres/ → autres éléments
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── Clients/ → clients du persona (fiches, suivis, ciblage)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── Interne/ → notes internes
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── Prospects/ → prospects (cibles de prospection)
│   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Meeting.md → Meeting — persona vincent-richet
│   │   │   │   │   ├── 08_Ressources/ → ressources du persona (veille, templates)
│   │   │   │   │   │   ├── templates/ → templates de notes du module
│   │   │   │   │   │   │   ├── client.md → template « client » du persona vincent-richet
│   │   │   │   │   │   │   ├── departement.md → template « departement » du persona vincent-richet
│   │   │   │   │   │   │   ├── journal-jour.md → template « journal-jour » du persona vincent-richet
│   │   │   │   │   │   │   ├── journal-semaine.md → template « journal-semaine » du persona vincent-richet
│   │   │   │   │   │   │   ├── livrable.md → template « livrable » du persona vincent-richet
│   │   │   │   │   │   │   ├── projet.md → template « projet » du persona vincent-richet
│   │   │   │   │   │   │   └── reflexion.md → template « reflexion » du persona vincent-richet
│   │   │   │   │   │   ├── Veille/ → module Veille (wiki de connaissances, sources, INDEX/LOG)
│   │   │   │   │   │   │   ├── sources/ → sources importées (veille)
│   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   ├── wiki/ → wiki de connaissances
│   │   │   │   │   │   │   │   ├── companies/ → wiki : entreprises
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── concepts/ → wiki : concepts
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   ├── patterns/ → wiki : patterns
│   │   │   │   │   │   │   │   │   └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   │   └── people/ → wiki : personnes
│   │   │   │   │   │   │   │       └── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   │   ├── INDEX.md → Index du wiki — persona vincent-richet
│   │   │   │   │   │   │   ├── LOG.md → Journal du wiki — persona vincent-richet
│   │   │   │   │   │   │   └── Veille.md → Veille — persona vincent-richet
│   │   │   │   │   │   └── Ressources.md → Ressources — persona vincent-richet
│   │   │   │   │   ├── 09_Journal/ → journal de bord de l'agent (journalisation /done)
│   │   │   │   │   │   ├── .gitkeep → gardien de dossier vide (git) (persona vincent-richet)
│   │   │   │   │   │   ├── _log.md → journal append-only du dossier (historique des écritures) (persona vincent-richet)
│   │   │   │   │   │   └── Journal.md → Journal — persona vincent-richet
│   │   │   │   │   ├── 11_Archives/ → archives du persona
│   │   │   │   │   │   └── Archives.md → Archives — persona vincent-richet
│   │   │   │   │   ├── .source-repo → .source-repo (persona vincent-richet)
│   │   │   │   │   └── persona.json → métadonnées de l'agent Vincent Richet (slug, entreprise, socle, départements)
│   │   │   │   └── README.md → Personas (agents) — persona README.md
│   │   │   ├── scripts/ → scripts du noyau + orchestrator.py (CLI : list/show/switch/validate/compare)
│   │   │   │   ├── pack-contenu/ → pack de contenu (scripts de migration et de mise à jour)
│   │   │   │   │   ├── migrer.py → migration du contenu vers la structure pack
│   │   │   │   │   ├── MISE-A-JOUR.md → procédure de mise à jour du pack contenu
│   │   │   │   │   └── README.md → doc du pack de contenu
│   │   │   │   ├── construire_pack.py → construction du pack de contenu
│   │   │   │   ├── orchestrator.py → CLI d'orchestration : list/show/switch/validate/compare des 13 agents (ROOT = parent.parent)
│   │   │   │   ├── validate_skills.py → validation structurelle des skills (frontmatter, description)
│   │   │   │   └── valider_gtm.py → validation du module Go-to-Market
│   │   │   ├── .env.example → modèle de clés API (Apify, Unipile, LinkedIn, Crustdata…) — jamais rempli ici
│   │   │   ├── .gitignore → exclusions : .env, cookies, compteurs de prospection, caches veille
│   │   │   ├── AGENTS-kernel.md → AGENTS du noyau d'origine (archive de référence, ne pas éditer)
│   │   │   ├── AGENTS.md → orchestrateur des 13 personas (routage, isolation, cross-persona) — version module
│   │   │   ├── CHANGELOG.md → historique des versions du noyau (7.0.1)
│   │   │   ├── CLAUDE-kernel.md → CLAUDE du noyau d'origine (archive de référence)
│   │   │   ├── CLAUDE.md → carte du système global : noyau partagé, personas, protocole de routage (lu par Claude Code ouvert ici)
│   │   │   ├── install.sh → script d'installation du noyau (copie skills/scripts)
│   │   │   ├── LICENSE → licence du noyau Superfounder
│   │   │   ├── opencode.json → config OpenCode (fournisseur, modèles)
│   │   │   ├── README-kernel.md → README du noyau d'origine (archive de référence)
│   │   │   ├── README.md → README Superfounder : problème résolu, les 13 agents, architecture, démarrage
│   │   │   ├── registry.json → SOURCE DE VÉRITÉ : les 13 agents (slug, dirigeant, entreprise, socle, repo source)
│   │   │   └── SOURCE.md → PROVENANCE : SHA-256 des 2 archives, règles de fusion, règles inbox (lu en premier)
│   │   ├── _System/ → structure cachée du vault : schema.json, Templates, Tools Python, parts.json (core/optional)
│   │   │   ├── Databases/ → générateurs de bases SQLite (health, finance)
│   │   │   │   ├── finance.sql → script SQL de création « finance »
│   │   │   │   └── health.sql → script SQL de création « health »
│   │   │   ├── Templates/ → templates de notes par type de note
│   │   │   │   ├── artifact.md → template de note ICOR « artifact » (champs vides à remplir)
│   │   │   │   ├── company.md → template de note ICOR « company » (champs vides à remplir)
│   │   │   │   ├── document.md → template de note ICOR « document » (champs vides à remplir)
│   │   │   │   ├── goal.md → template de note ICOR « goal » (champs vides à remplir)
│   │   │   │   ├── habit.md → template de note ICOR « habit » (champs vides à remplir)
│   │   │   │   ├── handwriting.md → template de note ICOR « handwriting » (champs vides à remplir)
│   │   │   │   ├── idea.md → template de note ICOR « idea » (champs vides à remplir)
│   │   │   │   ├── journal.md → template de note ICOR « journal » (champs vides à remplir)
│   │   │   │   ├── key-element.md → template de note ICOR « key-element » (champs vides à remplir)
│   │   │   │   ├── meeting.md → template de note ICOR « meeting » (champs vides à remplir)
│   │   │   │   ├── note.md → template de note ICOR « note » (champs vides à remplir)
│   │   │   │   ├── person.md → template de note ICOR « person » (champs vides à remplir)
│   │   │   │   ├── project.md → template de note ICOR « project » (champs vides à remplir)
│   │   │   │   ├── source.md → template de note ICOR « source » (champs vides à remplir)
│   │   │   │   ├── topic.md → template de note ICOR « topic » (champs vides à remplir)
│   │   │   │   └── video.md → template de note ICOR « video » (champs vides à remplir)
│   │   │   ├── Tools/ → outils Python du vault (find-entity, guard-paths, ai-log, in-obsidian…)
│   │   │   │   ├── ai-log.py → outil Python du vault « ai log » (autorisé en lecture seule)
│   │   │   │   ├── bases-shipped.json → liste des bases livrées avec le vault (Objects.base, views)
│   │   │   │   ├── check-quality.py → outil Python du vault « check quality » (autorisé en lecture seule)
│   │   │   │   ├── descriptive-names.py → outil Python du vault « descriptive names » (autorisé en lecture seule)
│   │   │   │   ├── find-entity.py → outil Python du vault « find entity » (autorisé en lecture seule)
│   │   │   │   ├── guard-paths.py → outil Python du vault « guard paths » (autorisé en lecture seule)
│   │   │   │   ├── habit-checkins.py → outil Python du vault « habit checkins » (autorisé en lecture seule)
│   │   │   │   ├── in-obsidian.py → outil Python du vault « in obsidian » (autorisé en lecture seule)
│   │   │   │   ├── LICENSE → licence du composant
│   │   │   │   ├── life-snapshot.py → outil Python du vault « life snapshot » (autorisé en lecture seule)
│   │   │   │   ├── link-dates-to-daily-notes.py → outil Python du vault « link dates to daily notes » (autorisé en lecture seule)
│   │   │   │   ├── migrate-to-3.py → outil Python du vault « migrate to 3 » (autorisé en lecture seule)
│   │   │   │   ├── new-base.py → outil Python du vault « new base » (autorisé en lecture seule)
│   │   │   │   ├── new-database.py → outil Python du vault « new database » (autorisé en lecture seule)
│   │   │   │   ├── new-entity.py → outil Python du vault « new entity » (autorisé en lecture seule)
│   │   │   │   ├── new-journal-entry.py → outil Python du vault « new journal entry » (autorisé en lecture seule)
│   │   │   │   ├── noteio-icor.py → outil Python du vault « noteio icor » (autorisé en lecture seule)
│   │   │   │   ├── open-in-obsidian.py → outil Python du vault « open in obsidian » (autorisé en lecture seule)
│   │   │   │   ├── planner-week.py → outil Python du vault « planner week » (autorisé en lecture seule)
│   │   │   │   ├── README.md → documentation de « Tools »
│   │   │   │   ├── set-property.py → outil Python du vault « set property » (autorisé en lecture seule)
│   │   │   │   ├── stamp-processed.py → outil Python du vault « stamp processed » (autorisé en lecture seule)
│   │   │   │   └── tidy-markdown.py → outil Python du vault « tidy markdown » (autorisé en lecture seule)
│   │   │   ├── parts.json → inventaire core/optional du vault (ce qu'on peut retirer sans casser)
│   │   │   ├── README.md → doc du système : schema, templates, outils
│   │   │   └── schema.json → LA LOI : chaque type de note, son dossier, ses champs, ses liens autorisés
│   │   ├── AboutMe.md → fiche de la personne (identité, ton, croyances) — lue par chaque IA, read-only
│   │   ├── AGENTS.md → règles du vault pour les IA (principes ICOR, permissions) + section « Vault v0.1 » (routage vie perso ↔ business)
│   │   ├── CLAUDE.md → point d'entrée mince Claude Code : lit AGENTS.md → vie perso (ICOR) ou business (12 Superfounder/)
│   │   ├── LICENSE.md → licence du socle ICOR for Life
│   │   └── README.md → README du socle ICOR (méthode, dossiers par stage, core/optional) + encart Vault v0.1
│   ├── .gitignore → exclusions git du workspace (target/, .env, artefacts Python)
│   ├── agent.py → agent de test minimal — cible des bins agentic-* et des budgets token
│   ├── Cargo.toml → manifeste du workspace : 11 crates membres (axiom, kernel, arenas, arenas_evo, trace, rsi, telemetry, control, radar, api, contracts/topology)
│   └── README.md → documentation du projet : architecture 4 niveaux, table des crates, usage, variables d'env, section couche de vie vault/
├── inbox/ → archives sources brutes — lues, jamais modifiées (règle du dépôt)
│   ├── asf-agentic-bundle.zip → intégration ASF (software-factory crawler) + standards MCP/A2A 2026 — pattern 5 ports
│   ├── darkfactory-local.zip → instantané statique exécutable de darkfactory.dev (1 137 routes, server.py stdlib)
│   ├── eliott-meunier-catalogue-main.zip → catalogue HTML statique de 251 vidéos (hors périmètre)
│   ├── erwanxai-2027-pack-complet.zip → spec personnelle ErwanXAI v1.64 + 72 skills + doctrine (12 vérifications, anti-sur-promesse)
│   ├── ERWANxAI-IP-REPUTATION-SPEC-PACK-2026-12-03.zip → passation privée AIR ONE (155 fichiers source, PR #1, recovery) — données sensibles, hors périmètre
│   ├── icor-for-life-vault-3.0.3.zip → ICOR for Life 3.0.3 : vault Obsidian complet (dossiers ICOR, plugins, skills) → socle de agentic-os/vault/
│   ├── opendevindex_session.zip → clone devindex.ai : moteur de scoring + watchlist + backend Python + front Astro (102 tests) — candidat RADAR
│   ├── oss-blueprint-bundle.zip → matrice d'audit/arbitrage OSS (L0→L9, P1→P7, A1→A12) + inspect_github_repo.py
│   ├── pack-agentic-pi-durable.zip → spec « Agentic system on top of pi-durable » + scan de 50 frameworks — annexe technique du pack META
│   ├── pack_construction_metafactory.zip → pack META « l'usine des usines » : 11 design_*.md + specs API/MCP → copié dans agentic-os/specs/metafactory-design/
│   ├── pack_construction_metafactory_en.zip → miroir anglais du pack metafactory (dougon, non copié)
│   ├── polar-mission-pack.zip → reverse engineering frontend polar.sh + starter Next.js 16 (hors périmètre système)
│   ├── prefect-liaison-bundle.zip → orchestration durable Prefect 3 Linux↔Windows (work pools, workers, retries) — candidat scheduler
│   ├── superfounder-global.zip → Superfounder Global OS 7.0.1 : noyau + 13 personas + orchestrateur → intégré dans agentic-os/vault/12 Superfounder/
│   ├── takeout-20261202T164254Z-1-001.zip → export Chrome (historique, favoris, adresses) — données personnelles, hors périmètre
│   └── tinyfactory-main.zip → usine logicielle agentique (npx, GitHub boards, skills .claude) — référence de boucle de review
├── legacy/ → archives des 3 builds testés + tracker des intégrations
│   ├── build-1/ → Build 1 os-test-1 : logique pure dense et testée (49 tests : fitness Pareto, DAG, Elo, chaos MitM)
│   │   ├── OS test 1.md → spécifications écrites du build 1
│   │   └── os-test-1.zip → archive source complète du build 1
│   ├── build-2/ → Build 2 os-test-2 : kernel exécutable (cristallisation Wasm wasmi, routeur ArcSwap, méta-boucle)
│   │   ├── OS test 2.md → spécifications écrites du build 2
│   │   └── os-test-2.zip → archive source complète du build 2 (2,3 Mo)
│   ├── build-3/ → Build 3 os-test-3 : confinement exécuté (Landlock ABI2 + seccomp) + preuves Ed25519 + démos réelles
│   │   ├── OS test 3.md → spécifications écrites du build 3
│   │   └── os-test-3.zip → archive source complète du build 3
│   ├── INTEGRATIONS.md → tracker exhaustif : état d'intégration de chaque élément (emplacement cible, session/PR) — point d'entrée des sessions
│   └── README.md → README des archives legacy (contexte des 3 builds)
├── BATTLE_TEST_RESULTAT.md → rapport comparatif des 3 builds os-test-1/2/3 (maturité, clarté, tests) — base de décision de la fusion
├── FUSION_RAPPORT.md → rapport de fusion des 3 builds → agentic-os unifié : architecture 4 niveaux, choix par composant, orientation RSI out-the-loop
└── INBOX_INVENTAIRE.md → inventaire des archives inbox (nature, stack, exécutable ou non, lien avec agentic-os) + sélection de phase
```

---

**Légende des zones** :

| Zone | Rôle |
|---|---|
| `.github/` | CI GitHub Actions (clippy + build + tests Rust) |
| `agentic-os/` | workspace Rust : 11 crates (axiom → kernel → arenas → rsi) + specs + genome |
| `agentic-os/vault/` | vault Obsidian v0.1 : socle ICOR 3.0.3 + module Superfounder 7.0.1 (`12 Superfounder/`) |
| `inbox/` | 16 archives sources brutes (jamais modifiées) |
| `legacy/` | archives des 3 builds testés + tracker `INTEGRATIONS.md` |
| racine `*.md` | rapports de session (bataille, fusion, inventaire) |

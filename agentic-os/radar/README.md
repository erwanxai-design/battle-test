# `radar` — Phase 4 : le moteur de perception proactif

> *Sweep proactif du monde → tickets typés vers le Kernel.*
>
> Spec : `specs/rsi-5-elements/spec_meta_systeme_plan.md` §2 ·
> Roadmap : `specs/metafactory-design/ROADMAP.md` (Phase 4).

## Ce que ce crate fait (et ne fait pas)

Le RADAR est l'organe de **perception** de l'Agentic OS. Il observe des sources
(GitHub, Hacker News, listes awesome, RSS, dépôts `inbox.jsonl`, boards Jira…),
déduplique ce qu'il voit, le trie, le **type** (`/bug`, `/chore`, `/feature`,
`/research`) et dépose des **tickets** dans le journal que le Kernel consomme.

Ce crate **ne fait aucun I/O réseau** : les capteurs sont derrière le trait
`Sensor`. C'est ce qui rend le moteur rejouable et testable hors-ligne, et
remplaçable par les vraies sources quand elles seront branchées.

## Les 5 modules du corpus

| Module du corpus | Fichier | Preuve d'origine |
|---|---|---|
| `dispatcher` — poll 20 s, classification | `src/dispatcher.rs` | tac-master `orchestrator/dispatcher.py` |
| `cron-sweeper` — news, drop-zones | `src/cron.rs` | `disler/pi-durable-news-agent` |
| `router` — Jira → projet | `src/router.rs` | `alexlayton/tinyfactory` |
| `intake` — issue → spec | `src/intake.rs` | `utpalsinghdev/tiny-software-factory` |
| `loop-watcher` — issues du radar → auto-run | `src/loop_watcher.rs` | tac-master (« issues filed on **this** repo ») |

Le cœur (capteurs → candidats → tri → tickets) est dans `source.rs`,
`candidate.rs`, `rank.rs`, `sweep.rs` ; la boucle et la vue radar dans
`pipeline.rs` ; l'émission vers `trace` dans `emit.rs`.

## Flux

```text
 capteurs (Sensor) ─┐
 inbox.jsonl        ├─► Signal ─► clé canonique ─► Candidat ─► priorité
 issues             │                                  │
 cron / dispatcher ─┘                                  ▼
                                              Ticket typé (/bug, /chore…)
                                                        │
                                          ┌─────────────┴──────────────┐
                                          ▼                            ▼
                                  router → projet          emit → trace (ticket.filed,
                                                                     radar.swept)
```

## Décisions de conception

1. **La déduplication est une fonction de l'URL**, pas d'un LLM : dépôt GitHub →
   `gh:owner/repo` (casse et query ignorées) ; sinon `web:hôte/chemin` sans
   query ni slash final. Deux sources qui voient le même outil produisent **un**
   candidat avec deux provenances (corroboration = +priorité).
2. **Le tri est déterministe** : `log10(étoiles) × 3 + 1.5 × (sources−1) +
   bonus GitHub + fraîcheur − pénalité de panne`, borné `[0, 10]`. À entrées
   égales, l'ordre ne dépend pas du lot.
3. **Un refus est un résultat, pas une exception.** Projet gelé, saturé, en
   rodage, ou aucun projet : `Refusal` porte le motif. Rien ne disparaît en
   silence.
4. **L'auto-amélioration est gardée.** Une issue sur le dépôt du radar devient
   un run auto *seulement* si : pas d'étiquette `question`/`blocked`/`rfc`…
   (préséance humaine), l'intake a produit une spec avec au moins un critère,
   la nature est dans `allowed_kinds`, et le plafond de runs de la fenêtre
   n'est pas atteint.
5. **Le cron ne produit pas de tempête de rattrapage.** Après une panne, un
   seul run rattrape le retard ; le rendez-vous suivant repart de `now`.
6. **L'émission est idempotente** : `idempotencyKey = radar:<id ticket>` et
   `radar:sweep:<n>`. Un rejeu (crash, restart) n'écrit rien de plus.
7. **Le plafond de tickets par sweep ne perd rien** : les tickets non routés
   restent dans `Radar::pending()` et sont routés au tour suivant.

## Contrat d'événements (`trace`)

Deux événements, préfixe `sys` (kinds ajoutés à `trace::EventKind`) :

| événement | clé d'idempotence | payload |
|---|---|---|
| `ticket.filed` | `radar:T-…` | `ticket_id`, `candidate_id`, `kind`, `command`, `title`, `url`, `summary`, `priority`, `sources`, `labels`, `phase: 4`, `schema_version` |
| `radar.swept` | `radar:sweep:<n>` | tout le `SweepReport` (compteurs, `per_sensor`, `dedup_rate`) |

`CONTRACT_VERSION` (dans `lib.rs`) garde le schéma : un consommateur refuse un
`schema_version` supérieur au sien.

## Démonstration

```bash
cd agentic-os
cargo run -p radar --bin meta-radar          # 3 tours + vue radar + preuve d'idempotence
cargo run -p radar --bin meta-radar -- --json # rapport structuré
```

La démo simule 4 capteurs (dont un en panne), 2 issues radar, écrit un journal
`trace` temporaire, affiche la vue radar (file d'attente, captures par source,
grille cron) et rejoue le dernier sweep pour prouver l'idempotence.

## Tests

**98 tests** déterministes (`cargo test -p radar`), sans réseau ni horloge
murale : 89 tests unitaires et 9 tests d'intégration (`tests/suite.rs`).

| Fichier | n | Ce qui est verrouillé |
|---|---|---|
| `candidate.rs` | 9 | clé canonique, dédup multi-sources, ordre indépendant, filtrage des domaines non-outils |
| `rank.rs` | 10 | bornes de priorité, classification (commande > étiquettes > mots-clés), id de ticket stable |
| `sweep.rs` | 9 | sweep complet, idempotence, blackout total, plafond + reliquat, `pending`/`mark_routed` |
| `dispatcher.rs` | 5 | cadence 20 s, premier tick immédiat, budget de sweeps, déterminisme |
| `cron.rs` | 7 | cadences du corpus, échéances indépendantes, pas de tempête, retard rapporté |
| `router.rs` | 10 | motifs, gelé/saturé/rodage, refus motivés, relais au projet suivant, occupation |
| `intake.rs` | 11 | commande obligatoire, critères extraits (cases + listes), idempotence par critères |
| `loop_watcher.rs` | 8 | préséance humaine, plafond de fenêtre, pas de double run, plafond libéré |
| `pipeline.rs` | 10 | boucle complète signal→route, rejeu, reliquat routé, vue HMI, cron sans tempête |
| `emit.rs` | 5 | `ticket.filed` unique, `radar.swept`, reprise après crash, erreur d'écriture remontée |
| `source.rs` | 5 | 9 capteurs, domaines non-outils, URL GitHub, inbox JSONL tolérant |
| `tests/suite.rs` | 9 | API publique seule : compteur anti-régression, contrat, boucle, cron, émission disque |

Compteur global (convention Phase 3, crates du plan) : control 60 · trace 27
(26 + `kinds_radar`) · rsi 27 · **radar 98** = **212**.

La garde `le_nombre_de_tests_unitaire_ne_baisse_pas` recompte les `#[test]`
dans `src/` et échoue si le crate descend sous 89 : un test supprimé par
inadvertance casse la CI.

## Preuve d'exécution

CI GitHub (`cargo build/test --workspace`, Rust stable) **verte** sur le commit
`fix(radar): import du trait Sensor dans les tests de emit` — run
[47906721885](https://github.com/erwanxai-design/battle-test/actions/runs/47906721885) :
Clippy ✅, Build ✅, Test ✅.

## Limites assumées

- **Aucun capteur réseau n'est implémenté.** `StaticSensor` est le seul capteur
  du crate ; la démo et les tests l'utilisent. Brancher les vraies sources
  (search GitHub, RSS, HN) est un travail d'implémentation du trait `Sensor`,
  sans changement du cœur.
- **Pas de persistance de la watchlist** : `Watchlist` est en mémoire. La
  reprise s'appuie sur le journal (`filed` se reconstruirait depuis
  `ticket.filed`) ; ce rebuild n'est pas encore codé.
- **Le loop-watcher ne lit pas GitHub** : il décide sur des `Issue` fournies
  par l'appelant (le poll est un capteur à brancher).
- **La latence ticket→run (< 60 s, KPI P2)** n'est pas mesurable ici : le run
  appartient au Kernel. Le RADAR garantit seulement que le ticket est déposé
  dans le même tour que la découverte.

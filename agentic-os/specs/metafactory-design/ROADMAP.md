# Feuille de route — projet « META / metafactory » adossé à `agentic-os`

**Décision :** 2026-12-07 · **Source :** `inbox/pack_construction_metafactory.zip`
**Corpus de référence :** [`SOURCE.md`](SOURCE.md) (13 documents, empreintes vérifiées)
**État du destinataire :** `agentic-os` = 6 crates, 97 tests, CI verte (Rust stable).

---

## 1. Constat de départ

`agentic-os` implémente **les types** des 5 éléments RSI (`trace/`, `rsi/`) avec leurs invariants
de journal (append-only, chaînage SHA-256, idempotencyKey, un seul writer). Il **n'implémente pas
les politiques** décrites par le corpus META :

| Politique du corpus | Fichier de design | État dans `agentic-os` |
|---|---|---|
| Budgets 5 comptes + ledger + fail-closed 80/100 % | `design_budgets.md` (C4) | ❌ absent |
| Autonomie A0→A4 × 9 classes d'action | `design_autonomie.md` (C1) | ❌ absent |
| Team Ask : 10 déclencheurs, decision ledger | `design_team_ask.md` (C3) | ❌ absent (le `rsi::feedback` écrit `decision.answered`, sans politique) |
| Cycle de vie des usines (5 états) | `design_cycle_usines.md` (B1) | ❌ absent |
| Index reconstruisible du journal (D5) | `design_trace.md` (A1/D5) | ⚠️ partiel : `TraceIndex` en mémoire, pas de reconstruction vérifiée ni de tolérance aux lignes tronquées |
| API 15 routes + 4 serveurs MCP | `spec_api_systeme.md` | ❌ absent |
| 5 portes P0→P4 + 6 drills | `design_dod_projet.md` (C8) | ❌ absent |

**Conséquence :** le système mesure et récompense, mais il ne **borne** ni ne **gouverne** encore :
rien n'empêche une boucle de dépasser un budget, de s'auto-promouvoir en A3/A4, ou de retirer une
usine sans trace. C'est exactement le trou que le corpus META comble.

---

## 2. Principe directeur

> **« Le design n'est pas livré parce qu'il est écrit ; il est livré quand un test déterministe le
> couvre. »** (règle de fer du pack : *une récompense sans test déterministe = TODO*)

Chaque incrément suit la même boucle :

1. **Contrat pur** (aucune I/O, aucune dépendance nouvelle hors `serde`/`serde_json`/`sha2`/`trace`) ;
2. **Tests déterministes** couvrant les DoD de la section correspondante du design ;
3. **Branchement** sur le journal `trace/` (l'état se lit toujours dans la trace, jamais dans un
   compteur volatil) ;
4. **CI verte** avant tout élargissement de périmètre.

---

## 3. Phases

### Phase 3 — `control` : budgets, autonomie, Team Ask, cycle de vie *(livrée — cette branche)*

| Livrable | Design | Critères d'acceptation (extraits du DoD) |
|---|---|---|
| Crate `control::budget` | C4 | 5 comptes ; précédence `defaults < meta.toml < env < CLI < Team Ask` ; 80 % = lamp, 100 % = stop ; écriture ledger échouée ⇒ pas d'appel (fail-closed) ; dépassement ⇒ incident + `−1` niveau ; chorégraphie stop→receipt→level→ask→blocked testable en simulation |
| Crate `control::autonomy` | C1 | Matrice **9 classes × 5 niveaux** complète (aucune case « à définir ») ; promotions calculables depuis la trace (fenêtre 14 j, seuils 10/20 tâches…) ; toute dégradation plus rapide que toute promotion ; A3 sans budget impossible ; pin humain non levable par l'agent |
| Crate `control::ask` | C3 | **10 déclencheurs** en liste fermée ; format unique d'Ask (id, tâche, question, options, échéance, risque, preuve) ; decision ledger append-only ; Ask expiré ⇒ tâche `blocked` + digest, **zéro action sensible** |
| Crate `control::factory` | B1 | 5 états MINTED/RUNNING/PAUSED/RETIRED/FAILED ; interdits testés (pas de DELETE dur, RETIRED→RUNNING impossible, MINTED→RUNNING sans `configure` refusé) ; registre = projection du journal |
| `control::index` (contrat D5) | A1/D5 | Index **100 % reconstruisible** : drop + rebuild = mêmes réponses ; ligne tronquée ignorée + warning ; chaîne cassée détectée ; tables au schéma §5 (en mémoire, backend SQLite en Phase 5) |
| Bin `meta-control` | — | Démonstration bout-en-bout : une tâche dépasse 100 % ⇒ la séquence exacte `budget.exhausted → level.change → decision.asked → task.blocked` est écrite dans un journal |

**État Phase 3 (livré — CI GitHub verte, build + tests + clippy) :**

| Livrable | Module | Tests | Statut |
|---|---|---|---|
| 5 comptes + précédence 6 couches + ledger + fail-closed 80/100 % | `control::budget` | 14 | ✅ |
| matrice 9×5 + promotions calculables + dégradations + pin | `control::autonomy` | 17 | ✅ |
| 10 déclencheurs + Ask (options/effets, default=stop) + ledger + SLA/digest | `control::ask` | 15 | ✅ |
| 5 états + 3 interdits + registre dérivé + retire tombstone | `control::factory` | 8 | ✅ |
| fenêtre glissante 14 j sans dépendance | `control::window` | 5 | ✅ |
| lecture tolérante + rapport de chaîne + rebuild (D5) | `trace::replay`, `TraceIndex::rebuild_from_file` | 8 | ✅ |
| démonstration bout-en-bout + preuve JSON | `control` bin `meta-control` | 1 run | ✅ |
| README du crate (contrat, usage, limites) | `control/README.md` | — | ✅ |

**Divergences assumées vs le design** (à documenter au corpus, cf. SOURCE.md règle 4) :

1. **A1 « write-claimed »** : le design laisse la proposition en file ; la matrice la
   code en `Deny` **dans la cible** (la file de proposition n'est pas ce crate — même
   sémantique, support différent). `tests::a0_lecture_seule` verrouille le comportement.
2. **Expiration d'Ask** : décidée par le propriétaire à `2 × SLA` ; le tracker ne
   l'anticipe pas (sinon une relance et une expiration pourraient sortir au même tick).
3. **Budget de session** : la session consomme ses parents (`factory:day`, etc.) —
   un dispatch coûte à l'usine, conformément à §4 du design.

**Hors périmètre de la Phase 3 :** HTTP/MCP (Phase 4), mailbox transport (Phase 5), projection/backport
(Phase 6), golden tasks P0–P4 (Phase 7 — elles exigent un moteur d'exécution).

**Risque identifié :** `cargo` est indisponible dans ce sandbox. La validation se fait par la CI GitHub
(`cargo build/test --workspace`, Rust stable) ; un échec de compilation est corrigé au tour suivant.

### Phase 4 — `radar` + API

**Livré (crates `radar` 98 tests + `api` 59 tests)** — le moteur de perception §2 du
plan RSI, puis sa dorsale HTTP v1.

| Livrable | Module | Tests | Statut |
|---|---|---|---|
| capteurs injectables + 9 sources du corpus + inbox JSONL tolérant | `radar::source` | 5 | ✅ |
| clé canonique + dédup multi-sources + filtrage domaines non-outils | `radar::candidate` | 9 | ✅ |
| priorité bornée `[0,10]` + classification `/bug` `/chore` `/feature` `/research` | `radar::rank` | 10 | ✅ |
| sweep ↔ tickets typés + `pending`/`mark_routed` + plafond sans perte | `radar::sweep` | 9 | ✅ |
| **dispatcher** 20 s + budget de sweeps + premier tick immédiat | `radar::dispatcher` | 5 | ✅ |
| **cron-sweeper** news/drop-zones/github + pas de tempête de rattrapage | `radar::cron` | 7 | ✅ |
| **router** Jira → projet + gelé/saturé/rodage + refus motivés | `radar::router` | 10 | ✅ |
| **intake** issue → spec + critères extraits + commande obligatoire | `radar::intake` | 11 | ✅ |
| **loop-watcher** issues radar → auto-run + plafond + préséance humaine | `radar::loop_watcher` | 8 | ✅ |
| boucle complète + vue radar (HMI) + cron sans tempête | `radar::pipeline` | 10 | ✅ |
| `ticket.filed` / `radar.swept` idempotents dans `trace` | `radar::emit`, `trace::events` | 6 | ✅ |
| API publique + garde anti-régression du compteur | `radar/tests/suite.rs` | 9 | ✅ |
| démonstration bout-en-bout (4 capteurs dont 1 KO, preuve d'idempotence) | `radar` bin `meta-radar` | 1 run | ✅ |

**Livré (crate `api`, 59 tests)** — les **14 routes HTTP v1** de
`spec_api_systeme.md` §3, en projections pures des autres crates :

| Livrable | Module | Tests | Statut |
|---|---|---|---|
| enveloppe unique `{ok,value,meta}` / `{ok:false,warning{code,message,fix}}` + 10 codes `E_*` | `api::envelope` | 8 | ✅ |
| serveur stdlib : 1 Mio max, timeout 5 s, thread/connexion, port éphémère | `api::server` | 12 | ✅ |
| `doctor` (5 checks réels, 503 si un échoue) · `status` (journal+budgets+autonomie+usines+radar+rsi+décisions) | `api::routes` | 22 | ✅ |
| factories/ports/prompts/jury/receipts/verify/mailbox/openapi (405 ≠ 404, auth avant routage) | `api::routes` | — | ✅ |
| exécutable `meta-api` (`--journal`, `--addr`, `--token`) | `api/src/bin` | — | ✅ |
| contrat payload `factory.minted` verrouillé côté route **et** projection | `tests/routes.rs` | 16 | ✅ |

**Correctif de fond trouvé par cette phase** : `trace::replay::validate_envelope`
lisait le préfixe d'événement par `split('.')`, donc rejetait `radar.swept` et
`ticket.filed` (événements de préfixe **`sys`**, cf. §4 de `design_trace.md`).
La ligne était écartée à la relecture → `issues` non vide, chaîne « rompue »,
`doctor` 503 et `jury` *contested* sur tout journal radar réel. Corrigé par
`trace::events::is_known_event_name` / `prefix_of`, avec 1 test de taxonomie et
1 test de bout en bout (`trace::replay`). **29 tests `trace`.**

**Reste de la phase (non livré)** : capteurs réseau réels (GitHub search/trending, HN,
RSS), persistance/rebuild de la watchlist, `WS /ws` (spec §6 étape 4), 4 serveurs MCP /
14 tools. La spec 15 routes est désormais **exécutable** ; reste au harnais
`engines/book/benchmarks/evals/` à fournir les premiers golden tasks.

**Hors périmètre :** aucun capteur ne fait d'I/O réseau ; le trait `Sensor` est le
point d'injection. Le KPI « latence ticket→run < 60 s » appartient au Kernel (le RADAR
dépose le ticket dans le même tour que la découverte).

### Phase 5 — exécution durable
Prefect (#3) comme premier backend de scheduler derrière le kernel ; drills C8 §3 : crash mid-task,
DB corrompue, sync multi-machines (le ledger `idempotencyKey` assure la déduplication).

### Phase 6 — boucle agentique réelle
Skills → workflows → board → review, inspiré de tinyfactory (#6) ; routage multi-persona (#8) ;
cristallisation des skills validés en Wasm (déjà dans `kernel`).

### Phase 7 — gouvernance et doctrine
Intégrer les **12 vérifications** d'`erwanxai-2027` (#2) comme golden tasks : chaque sur-affirmation
du corpus (« isolation absolue », « 100 % de réussite = sécurité », « hot-swap sans coupure ») devient
un test négatif ou une note de limite dans la doc.

---

## 4. Traçabilité

- **Aucune archive de l'inbox n'est modifiée** ; seuls les 13 documents de `specs/metafactory-design/`
  sont copiés (empreintes dans `SOURCE.md`).
- **Veto build honoré** : chaque phase ci-dessus est une *proposition ordonnée* ; une phase ne démarre
  qu'une fois la précédente verte en CI **et** ses DoD couverts par des tests.
- **Miroir EN (#14) exclu**, **export Chrome (#12) exclu** (données personnelles).

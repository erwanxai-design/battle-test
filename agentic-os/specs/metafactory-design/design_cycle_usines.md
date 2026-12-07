# B1 — Cycle de vie des usines (CRUD réel, L4)
### *Quatre modèles vierges + une flotte vivante : états, transitions, ce qui persiste*

**Statut** : design (veto build). **Dépend de** : `design_trace.md` (événements
`factory.*`) · `NIVEAUX_TSF.md` (4 gabarits, canon) · `metafactory/` (templates, existant) ·
`bin/mint.mjs` (clone réel, déjà là) · `design_budgets.md` (auto-pause) ·
`design_autonomie.md` (plafond d'autonomie par usine) · `design_dod_projet.md`
(ce qui reste HTL : retire, upgrade).
**S'appuie sur** : awsF (`lifecycle/`, `registry/`) · agentum (registres + leases) ·
cleo (sessions durables) · canon L4 (*CRUD + backport + mailbox*).

---

## §1 — Les états (5, pas 4, pas 20)

```
                 mint (template TSFn copié)
                          │
                          ▼
                     ┌─────────┐   configure + specialize   ┌─────────┐
                     │ MINTED  │ ─────────────────────────▶ │ RUNNING │◀────────┐
                     └─────────┘   (rosters, adapters,      └────┬────┘         │
                          │        cible — /tsf 2·3)            │              │
                          │ retire            pause ◀───────────┤              │ resume
                          ▼            (owner / budget 100%)    │              │
                     ┌─────────┐◀──────────────────────────────┘              │
                     │ PAUSED  │  re-mint? non : resume                       │
                     └────┬────┘──────────────────────────────────────────────┘
                          │ retire (HTL)            ┌──────────┐
                          ▼                         │ RETIRED  │  tombstone :
                     (également) ─────────────────▶ │ (fin)    │  ports libérés,
                                                    └──────────┘  archive tracée,
                     ┌──────────┐                                     jamais de
                     │ FAILED   │  incident non récupéré (drill)        delete dur
                     └──────────┘  → resume ou retire (HTL)
```

| État | Signification | Ce qui vit |
|---|---|---|
| **MINTED** | template copié, **pas encore lancé** (init fait, configure en cours) | dossier usine, ports réservés (optionnel au mint) |
| **RUNNING** | active : cron, agents, mailbox | trace, outbox, comptes budget actifs |
| **PAUSED** | arrêt propre (volontaire ou **auto-pause budget**) | trace gelée, ports **tenus**, inbox continue de recevoir (le hub stocke) |
| **RETIRED** | fin de vie | ports `--release`, dossier archivé (move `archive/`, pas de rm), décisions **restent** dans le ledger projet |
| **FAILED** | incident non résolu | comme paused + `sys.incident` ; sortie = resume (drill vert) ou retire |

**Interdits** : pas de `DELETE` physique (toujours RETIRED-tombstone) · pas de retour
RETIRED→RUNNING (une usine retirée est un archive, on **re-mint** un neuve = le template
est la vraie source) · MINTED→RUNNING ne saute jamais `configure` (sinon usine vide en
production).

## §2 — CRUD ↔ événements ↔ commandes

| CRUD | Transition | Événement trace | Surface (existe / future) |
|---|---|---|---|
| **C**reate | mint | `factory.minted` | `bin/mint.mjs --template TSFn` ✅ · `POST /v1/factories` (spec route 3) |
| **R**ead | — | — | `GET /v1/factories` (route 2) · `bin/meta status` · **registre §3** |
| **U**pdate | configure / specialize / resume / pause | `factory.configured · specialized · started · paused · resumed` | `/tsf configure` `/tsf specialize` (commandes ✅, corps 🟡) · route future |
| **D**elete | retire | `factory.retired` | **toujours HTL** (Ask classe `backport`/`level` → nouveau : classe `retire`) · route future |

Le **registre** (§3) est la vue Read ; la **trace** reste la vérité (règle design_trace :
on lit le registre/index, on écrit l'événement).

## §3 — Registre (dérivé, régénérable)

```
factory/registry.json          # index Read (gitignoré, reconstruit depuis trace)
{ "usine-alpha": {
    "state": "RUNNING",
    "template": "TSF2",            # fixé au mint — jamais changé en place
    "template_version": "…",       # pour l'upgrade backport (C5)
    "path": "factories/usine-alpha",
    "machine": "tour",
    "ports": { "hmi_private": 7700, "product_public": 7701 },   # ← ports.json fusionné ici
    "owner_agent": "owner-alpha",  # Factory Owner Agent (canon)
    "autonomy_ceiling": "A2",      # plafond d'usine (C1) — initialement A2
    "budget_account": "factory:day/usine-alpha",
    "created": "…", "state_since": "…"
}}
```
- **ports.json existant = sous-ensemble** : migration = le registre l'incorpore (une
  seule source de vérité machine, `bin/meta ports` continue de marcher).
- **`autonomy_ceiling`** : une usine ne monte **jamais au-dessus de son plafond**
  (indépendant du niveau de session) — plafond = HTL au mint, seule la porte P2+ du
  projet peut l'élever (DoD C8).
- **`owner_agent`** : obligatoire (canon) — une usine sans owner ne passe pas `RUNNING`
  (gate du `/tsf configure`).

## §4 — Ressources : qui obtient, qui libère

| Ressource | Acquise à | Libérée à | Reprise après crash |
|---|---|---|---|
| ports (7700–7999) | mint (`--port` ou auto, test-bind ✅) | **retire** (`--release` ✅) | registre reconstruit + test-bind = preuve |
| dossier usine | mint (`cpSync` ✅) | archive (move, pas rm) | — |
| budget `factory:day` | premier `factory.started` | midnight rollover (compte) | ledger trace |
| boîte mailbox (si usine = acteur) | `configure` (ensureLeadMailbox-like) | retire (boîte **reste** en registry, holder → null) | live-holder check |
| lease cron (B2) | `started` | `paused/retired` | lease expire → re-pick (jamais double) |
| plafond autonomie | mint (=A2) | retire | — |

**Règle** : *une ressource non libérée à RETIRED = bug de retire* → `meta doctor` le
signale (check `factory.retired_resources`).

## §5 — Auto-transitions (la machine boucle sans humain… dans les bornes)

| Déclencheur | Transition | Humain ? |
|---|---|---|
| budget `factory:day` = 100 % | RUNNING → **PAUSED** (`factory.paused`, motif=budget) | non — mais Ask top-up émis (C4) |
| drill échoué / incident non récupéré | RUNNING → **FAILED** | non (détection) ; sortie = HTL |
| promote de plafond d'usine | `autonomy_ceiling` A2→A3 | **oui** (P2+ gate, C8) |
| upgrade template (backport C5) | `factory.upgraded` (nouvelle `template_version`) | **oui** (Ask `backport`) |
| retire | n'importe quel état non-RETIRED | **toujours HTL** |

## §6 — Relation 4 gabarits ↔ flotte (canon conservé)

- **4 templates** = créations possibles (`--template TSF1…TSF4`), **aucun runtime ne
  « devient » un template** (le backport C5 est le seul chemin arrière).
- Une usine **conserve son template d'origine** ; « intégrer les niveaux inférieurs »
  (canon L4) décrit le **contenu du gabarit TSF4**, pas une fusion d'états.
- Multi-instances : N usines TSF2 possibles (flotte dynamique du canon §1.2).

## §7 — Où ça vit

```
factory/registry.json            index Read dérivé (absorbe ports.json)
factory/runtime/…                (existant : ports, jury — devient sous-ensemble)
trace/journal → factory.*        vérité (minted/configured/started/paused/resumed/
                                 retired/failed/upgraded)
metafactory/README.md            + section « cycle de vie » pointant ce doc
futur : GET/POST /v1/factories   routes 2–3 enrichies d'état
```

## §8 — DoD du design

- [ ] 5 états, transitions listées, 3 interdits explicites (pas de delete dur, pas de
      retour RETIRED, pas de RUNNING sans configure+owner)
- [ ] CRUD ↔ événements ↔ commandes = table complète (rien d'« à définir »)
- [ ] registre dérivé avec `ports` fusionné + `autonomy_ceiling` + `owner_agent`
- [ ] libération de ressources vérifiable au retire (doctor check)
- [ ] auto-pause budget et FAILED sans humain ; **retire et upgrade = toujours HTL**
- [ ] 4 gabarits ↔ flotte : backport = seul chemin template→template

# A2 — Précedence de configuration (les 6 couches, tranchées)
### *Une clé, une valeur, une source visible — plus un bouton « d'où vient cette valeur ? »*

**Statut** : design (veto build). **Existant** : `meta.toml` (`[hmi]`, `[adapters.hosts]`,
`[models.stack]`) · `factory/runtime/ports.json` · `~/.jev/rules.json` (chezmoi) ·
`meta BUDGET_*` anticipé (C4) · flags `bin/mint.mjs --template --port --modules`.
**S'appuie sur** : awsF `core/src/config/` · agentum `protocol` (config stricte) ·
12-factor (env > files, flags > tout).

---

## §1 — Les 6 couches (de la moins à la plus forte)

| # | Couche | Emplacement | Posée par | Exemple |
|---|---|---|---|---|
| **L0** | défauts du kit | dans le code (constantes) | le kit | `network.range = 7700–7999`, `budget80/100 %` |
| **L1** | kit | `meta/meta.toml` | propriétaire du kit | `[hmi] host/port` |
| **L2** | machine | `~/.jev/config.toml` (chezmoi) + vars machine | l'humain de cette machine | hub mailbox, lang |
| **L3** | usine | `<usine>/meta.toml` (+ `.tsf/config.yaml` pour Core 4) | `/tsf configure` | rosters, adapters cible |
| **L4** | environnement | `META_*` (env) | harness / systemd / CI | `META_BUDGET_TASK_USD=2`, `META_ROOT` |
| **L5** | ligne de commande | flags | **intention explicite immédiate** | `--port 7701 --template TSF2` |

**Règles de fusion** :
1. **Par clé** : la couche la plus forte qui **définit** la clé gagne (les couches
   inférieures ne sont pas lues pour cette clé — pas de surprise de moitié de valeur).
2. **Profondeur** : tables TOML fusionnées récursivement ; **listes remplacées, jamais
   concaténées** (une liste = une décision).
3. **`HTL top-up` n'est pas une couche** : un grant budget (C4) est un **événement trace**
   (`budget.grant`), il ne vit pas dans un fichier de config.
4. **Spécificité > éphémère > intention** : L3 bat L2 (plus spécifique), L4 bat L3
   (l'env déploie partout sans éditer de fichiers), L5 bat tout (une commande ne se
   discute pas).

## §2 — Le bouton « d'où ça vient ? » (le vrai livrable)

```
$ meta config effective [--json] [--key network.range]
key                 value            source
network.range       7700-7999        L0 default
hmi.port            7777             L1 meta.toml:[hmi]
mailbox.hub         http://tour:7701 L2 ~/.jev/config.toml   ← machine
rosters.primary     [chief,worker]   L3 <usine>/meta.toml
budget.task_usd     2.00             L4 META_BUDGET_TASK_USD
template            TSF2             L5 --template
```
- **Provenance par clé** affichée (table ci-dessus) : c'est le support de debug n°1
  (« pourquoi ce port ? » → 3 secondes).
- **Snapshot** : au `sys.boot` (design_trace), l'effective config **dans l'événement**
  (hash + source) — toute session sait dans quel monde elle tourne.
- **`doctor`** : valide chaque couche contre le schéma ; clé inconnue = **warning typo**
  (L1–L3), en env = warning aussi (faute de frappe `META_BUDGET` silencieuse = bug).

## §3 — Schéma & validation

- **Schéma unique** : `meta.schema.toml` (descriptions + types + défauts = L0) —
  les défauts **vivent dans le schéma**, pas disséminés dans le code (une seule source).
- Chargement : parse → validate → merge → freeze (l'effective config est **immutable**
  pendant une session ; un changement = nouvelle session, sinon deux agents ne voient
  pas le même monde).
- `.tsf/config.yaml` (Core 4, L3) : couche **spécialisée usine** — même schéma via
  mapping (champs `models.stack`, `prompt`, `tools`), pas un second système.
- Sécurité : les sections sensibles (tokens) **ne sont jamais dans les fichiers L1–L3**
  (règle A7) — la config ne référence que le **nom** (`token_ref = "openrouter"`), la
  clé vient du store de secrets (flux A7 à venir).

## §4 — Interactions

| Avec | Lien |
|---|---|
| C4 budgets | `META_BUDGET_*` (L4) et `[budget]` (L3) — precedence testée par le chorégraphie §6 |
| C1 niveaux | `autonomy_ceiling` d'usine = valeur L3 **plafonnée** par `criteria.json` (le kit, L0/L1) — une usine ne configure pas ses propres seuils de gate |
| B1 registry | registry = **dérivé** ; la config d'usine reste fichier, le registry indexe |
| A3 erreurs | `E_CFG_*` : clé inconnue, type invalide, conflit de couche = codes dédiés |
| A4 projection | `~/.jev/` (L2) **vient de chezmoi** — le kit ne l'écrit jamais (frontière) |

## §5 — DoD du design

- [ ] 6 couches ordonnées + 4 règles de fusion (clé, listes remplacées, HTL hors couches, spécificité>env>flags)
- [ ] `config effective` avec **provenance par clé** + snapshot au boot dans la trace
- [ ] schéma unique = défauts L0 ; validation + warning typo sur toutes couches
- [ ] tokens jamais dans L1–L3 (seulement `token_ref`)
- [ ] config gelée par session (pas de fenêtre de course)
- [ ] couche L3 ne peut pas relever ses propres seuils de gate (plafond C1)

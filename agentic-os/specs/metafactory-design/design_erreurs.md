# A3 — Taxonomie d'erreurs `E_*` (+ codes de sortie, HTTP, MCP)
### *Les agents lisent les erreurs pour s'autoréparer : un registre, c'est leur API*

**Statut** : design (veto build). **Existant** : `E_LEAD_MAILBOX_INVALID` (cleo, pattern
`codeName + fix` adopté) · exit 2 jury (fail-closed) · `RpcErrorCode` de `protocol.ts`
(`extension-off`, `read-only`) · mapping HTTP partiel (spec_api §3 : 404/409/422) ·
`MbxOutcome {ok:false, warning}` (fail-closed mailbox).

---

## §1 — Principe : trois formes, un seul corps

Toute erreur du système, **quelle que soit la face** (CLI, API, MCP, hook), est le même
objet :

```jsonc
{
  "code": "E_MBX_010",              // stable — les agents testent le CODE, pas le texte
  "class": "input" | "env" | "conflict" | "state" | "bug",
  "message": "…une phrase, jamais d'exception brute…",
  "fix": "bin/meta ports --release usine-alpha",   // OBLIGATOIRE : exécutable ou null justifié
  "retryable": false,               // true = le même appel peut être retelé tel quel
  "detail": { "key": "…", "got": "…", "want": "…" }   // machine-readable
}
```
**Règles** : 1) **jamais d'exception non interceptée** (le top-level de chaque face
produit ce corps) · 2) `fix` = commande copiable (pattern cleo) — `null` seulement si
`class=bug` (alors le fix = « rapporter ») · 3) le **texte peut changer, le code jamais**
(sans réemploi : `E_*` sont monothèque, une version retirée reste gravée) · 4) fail-closed
par défaut : `class=input` avant tout appel système (règle jury/agentmbx).

## §2 — La taxonomie (préfixe = zone du kit)

| Préfixe | Zone | Exemples de codes | Déjà vu dans la session |
|---|---|---|---|
| `E_CFG_*` | config (A2) | `001 clé inconnue` `002 type invalide` `003 couche gelée` | — |
| `E_PRJ_*` | invariants kit | `001 .agent absent` `002 doctor KO` `003 schéma receipt manquant` | doctor checks |
| `E_SAT_*` | claim / tickets | `001 claim manquant` `002 claim tenu par autrui` `003 périmètre hors` | `/claim` |
| `E_MBX_*` | mailbox | `001 nom invalide` `010 holder absent` `020 duplicate idempotencyKey` | **`E_LEAD_…` de cleo → devient `E_MBX_002`** (migration notée) |
| `E_BUD_*` | budgets (C4) | `001 ledger write failed` `010 exhausted` `020 overrun` | design C4 |
| `E_LVL_*` | autonomie (C1) | `001 classe deny` `002 plafond usine` `010 pin humain actif` | matrice C1 |
| `E_API_*` | API HTTP | `001 route inconnue` `002 token invalide` `003 idempotencyKey manquante` | spec_api |
| `E_TPL_*` | templates/usines (B1) | `001 template absent` `002 owner manquant` `003 état invalide` | mint |
| `E_HAR_*` | harness/outil (doctor) | `001 python3 absent` `002 port occupé` `003 node < 24` | doctor |
| `E_BUG_*` | défaut interne | `001 invariant violée` | — |

**Nomenclature** : `E_<ZONE>_<NNN>` — NNN séquentiel par zone, jamais réaffecté.
**Ajouter un code = commit dans `errors.yaml` + test** (un code sans entrée au registre
= CI rouge — le registre EST le test).

## §3 — Registre unique + vues générées

```
engines/book/errors.yaml          # LA source : code, class, fix par défaut, docs
   ↓ (généré)
errors.json pour MCP (tool warnings) · table de mapping §4 · docs/errors.md
```
Le **fix par défaut** vit au registre (les sites d'appel peuvent le spécialiser avec
`detail`).

## §4 — Mapping vers les 3 faces (un code → 3 rendus)

| class | CLI (exit) | HTTP | MCP |
|---|---|---|---|
| `input` | **2** (fail-closed, cf. jury) | **422** (`detail` = champs) | `{ok:false, warning}` |
| `env` | 3 | **503** (+ `fix`) | `{ok:false, warning}` |
| `conflict` | 4 | **409** (claim, duplicate) | `{ok:false, warning}` |
| `state` | 4 | **409/423** (états B1, config gelée) | idem |
| `bug` | **70** (exéc interne) | **500** (+ `E_BUG_*`) | idem |
| succès | 0 | 2xx `{ok:true,value}` | `{ok:true,value}` |

- `protocol.ts` `RpcErrorCode` **étendu** : les anciens (`extension-off`, `read-only`)
  sont **ré-enregistrés** dans `errors.yaml` (une seule maison) — pas de deuxièmes listes.
- HTTP 404 = ressource inconnue (pas un warning), 401/403 = `E_API_002` + `E_LVL_001`
  (permission = niveau, C1).

## §5 — Ce que chaque face doit garantir

1. **CLI** : tout non-zero affiche le corps §1 (message + fix) sur stderr ; `--json` =
   corps brut (les agents lisent ça).
2. **API** : corps §1 dans l'enveloppe `warning` (spec_api §4) — **jamais** de stacktrace.
3. **MCP** : `warning.code` + `warning.fix` (les clients affichent le fix) — la règle
   « tools fins » (spec §5) reste : l'erreur vient du noyau, jamais du serveur MCP.
4. **Hooks** : JevGuard/validators produisent `E_SAT_*`/`E_LVL_*` avec exit 2 — un deny
   est une erreur `input`, pas un crash.
5. **Trace** : les erreurs `class≥conflict` sont des événements (`sys.error`) — les
   motifs de dégradation C1 sont **requêtables**.

## §6 — DoD du design

- [ ] 10 zones × nomenclature `E_<ZONE>_<NNN>` + règle anti-réemploi
- [ ] corps unique : `code, class, message, fix, retryable, detail` sur les 3 faces
- [ ] table mapping class → exit/HTTP/MCP complète (5 classes × 3 faces)
- [ ] registre `errors.yaml` = source + test (code orphelin = CI rouge)
- [ ] `RpcErrorCode` legacy ré-enregistré (zéro deuxième liste)
- [ ] erreurs `conflict+` = événements trace (matière pour C1/C8)

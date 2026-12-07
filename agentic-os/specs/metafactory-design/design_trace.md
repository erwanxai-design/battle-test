# A1 + D5 — État durable : `trace/` (journal = vérité, SQLite = index)
### *Le socle : sans état fiable, ni reprise après extinction, ni RSI, ni out-the-loop*

**Statut** : design (veto build). **Tranché (D5)** : **les deux** — *journal append-only
JSONL = source de vérité*, *SQLite `trace.db` = index dérivé régénérable*. Cohérent avec :
P-5 (« l'état vit dans trace/ ») · awsF (*« no live task state, ever — state lives only
in the journal »*) · cleo (SQLite dual-scope) · agentum (`memory-sole-writer` = un seul
écrivain) · receipts fichiers existants · gitignoré (pas d'état dans git).

---

## §1 — Décision D5 : journal + index (pourquoi pas l'un ou l'autre)

| | Journal JSONL seul | SQLite seul | **Choisi : les deux** |
|---|---|---|---|
| Incrémental / crash-safe | ✅ append = quasi atomique | ⚠️ WAL mais un bug peut corrompre | ✅ journal résiste |
| Requêtes (solde budget, niveau, next task) | ❌ scan complet | ✅ | ✅ via index |
| Audit / rejouabilité (RSI, preuves) | ✅ ligne horodatée, hashée | ❌ état écrasé | ✅ |
| Régénérabilité | vérité | ❌ tout perdre si corrompu | ✅ db = dérivé, `doctor --rebuild` |

**Règle unique** : *on ne lit que la db, on ne écrit que le journal ; la db n'est qu'un
cache requête — si elle ment, on la régénère.* (Le mirror exact d'`agent-outputs` de cleo
que nous gitignorons : nous exportons, nous ne commitons pas l'état.)

## §2 — Arborescence

```
trace/                              # racine = META_ROOT/trace (jamais ailleurs, P-3)
├── README.md                       # ce contrat : schéma, invariants, politique
├── journal/
│   ├── events-<machine>-<AAAA-MM>.jsonl   # segments mensuels par machine
│   └── (chaque ligne : envelope §3 + prev_hash)
├── trace.db                        # index dérivé (gitignoré)
│   └── tables vues §5
├── exports/                        # gitignoré — copies de travail, dumps
└── receipts/                       # ← NON : les receipts restent où ils sont nés
                                    #    (factory/runtime/**, trials/) ; la trace indexe
                                    #    leur chemin, pas leur contenu (§5 receipts)
```

## §3 — Enveloppe d'événement (fusionne spec_api §4 + mailbox + idempotencyKey)

```jsonc
{
  "id": "evt_<uuid>",              // unique
  "ts": "2026-12-04T23:59:00+01:00",
  "machine": "tour",               // legion | mac-omarchy
  "actor": { "session": "s_…", "role": "worker", "level": "A2" },   // niveau C1 à l'instant T
  "event": "task.done",            // taxonomie §4
  "payload": { … },                // forme dépend de event (schemas/ à terme)
  "idempotencyKey": "…",           // OBLIGATOIRE sur toute écriture (règle §4 spec_api)
  "prev_hash": "sha256(ligne précédente)",  // chaînage : détection de retrait/altération
  "budget": { "task_spent_usd": 0.12, "remaining_pct": 61 }   // instantané C4
}
```
Le hash + le fait d'**append only** donnent un journal **tamper-evident** sans
complexe : toute ligne retirée casse la chaîne (`doctor --verify-chain`).

## §4 — Taxonomie d'événements (minimale, extensible)

| Préfixe | Écrit par | Exemples |
|---|---|---|
| `task.*` | /plan /build /done | `task.created · claimed · blocked · done · failed` |
| `claim.*` | SAT (claim_file) | `claim.taken · released · stolen? · conflict` |
| `receipt.*` | jury, verify, smoke | `receipt.written` (payload = chemin + verdict) |
| `budget.*` | compteur C4 | `budget.line · granted · exhausted · overrun` |
| `level.*` | C1 | `level.change · escalate · pin · incident` |
| `decision.*` | Team Ask C3 | `decision.asked · answered · ledger_entry` |
| `lesson.*` | RSI | `lesson.written · retired` (désuétude C7) |
| `factory.*` | L4 B1 | `factory.minted · started · paused · retired` |
| `mailbox.*` | L2 (spec) | `mailbox.sent · delivered · bounced` (idempotencyKey dedup) |
| `lease.*` | B2/B4 (pulses, claims longs) | `lease.acquired · renewed · released · expired` |
| `sys.*` | doctor/supervise | `sys.boot · doctor.ok · incident` |

**Invariants** (écrits dans `trace/README.md`, testés) :
1. append-only, jamais UPDATE/DELETE sur le journal (rétention = rotation de segments,
   pas de réécriture) ;
2. **un seul écrivain par machine** (module `trace-writer`, pattern agentum
   memory-sole-writer) : les autres processus passent par lui (ou écrivent un segment
   dédié si writer absent → doctor fusionne) ;
3. toute écriture porte `idempotencyKey` (retry = une seule ligne) ;
4. pas d'état « vivant » dans git (règle awsF) ;
5. db régénérable à 100 % depuis le journal (test : drop + rebuild = mêmes réponses).

## §5 — Schéma SQLite (index dérivé)

```sql
tasks(id, title, status, level, factory, claim, opened_ts, closed_ts, receipt_path)
claims(task_id, session, machine, taken_ts, released_ts)
receipts(path, kind, verdict, ts)                 -- index, pas contenu
budget_lines(ts, machine, session, task, account, model, tokens_in, tokens_out, cost_usd)
levels(session, level, since, pinned_by)          -- niveau courant (vue = dernier level.change)
decisions(task_id, question, answer, htler, ts)
lessons(id, text, scope, written_ts, retired_ts)
mailbox(id, idempotencyKey UNIQUE, from, to, ts)  -- dédup d'envoi
events(idx, id UNIQUE, ts, machine, actor_role, level, event, payload_json, prev_hash)
```
+ index sur `(event, ts)`, `(task_id)`, `(account, ts)`.

## §6 — Cycle de vie & récupération

| Cas | Comportement |
|---|---|
| db absente/corrompue | `meta doctor` : rebuild depuis le journal + rapport (jamais l'inverse) |
| crash en cours d'écriture | ligne tronquée = détectée au rebuild (JSON invalide) → ignorée + warning ; la chaîne signale la coupure |
| démarrage (bootstrap A1-D3) | `sys.boot` + reconstruction des vues (niveau courant, soldes) |
| multi-machines (B6) | chaque machine a **son segment** ; la vérité reste locale tant que le transport (B3) n'existe pas — la fusion = concat segments + dédup `idempotencyKey` |
| rétention (A8, à définir) | segments mensuels ; politique future : N mois chauds, archivage froid `exports/`, jamais de delete silencieux |

## §7 — Ce que la trace rend possible (pourquoi c'est le trépied)

- **C1** : promotions/dégradations = requêtes sur `levels` + `budget_lines` (critères
  calculables, pas de jugement libre).
- **C4** : le solde = `SUM(budget_lines)` — pas de compteur volatil.
- **C3/C8** : `decision.*` = le decision ledger (pattern longboard/indy adopté ici).
- **RSI** : rejouer = relire le journal ; `lesson.*` + `receipt.*` = matière première.
- **API/MCP** : `GET /v1/status` = vues SQLite ; pas de logique supplémentaire.

## §8 — DoD du design

- [ ] décisions tranchées : journal vérité / db dérivé / receipts indexés pas copiés
- [ ] envelope complète (id, actor+level, idempotencyKey, prev_hash, budget snapshot)
- [ ] 11 préfixes d'événements + 5 invariants écrits et testables
- [ ] chemin de rebuild complet décrit (drop db → mêmes réponses)
- [ ] writer unique + segments par machine = stratégie multi-hôte provisoire (vs B3/B6)

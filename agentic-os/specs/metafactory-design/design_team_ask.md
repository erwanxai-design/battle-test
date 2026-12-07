# C3 — Team Ask : l'escalade humaine + le decision ledger
### *Out-the-loop ne marche que si « monter à l'humain » est plus fiable que de rester dans la boucle*

**Statut** : design (veto build). **Dépend de** : `design_trace.md` (événements
`decision.*`), `design_autonomie.md` (classes HTL, `level.escalate`). **Honore** : canon
TSF3 (*« questionnaire UI de validation humaine (Team Ask) pour opérer en Near-the-Loop »*)
· Conversation Prompt (*« garde la tâche dans sa conversation »*) · patterns retenus :
longboard `decision-log` + indydevdan *decision ledger* + « mark stays a proposal until
Tyler chooses ».

---

## §1 — Principe

**Une seule file d'escalade, tous canaux confondus** : tout ce qui est classe `htl`
(matrice C1) ou déclencheur A3 produit **le même objet** `Ask`, vivant **dans la
conversation d'origine** (jamais un canal parallèle — sinon l'humain rate des asks) et
**enregistré** dans le ledger (§4). L'humain répond **une fois, définitivement** ; la
trace garde la preuve.

## §2 — Ce qui déclenche un Ask (liste fermée — **10**, dernière màj 2026-12-05)

| # | Déclencheur | Source | Qui répond (défaut) |
|---|---|---|---|
| 1 | classe `money` / `destructive` / `net-egress` hors allowlist | matrice C1 | **owner** |
| 2 | `budget.exhausted` → top-up / stop / re-scoped | C4 §6 | owner |
| 3 | promotion **A2→A3** ou **A3→A4** (bilan de critères) | C1 §4 | owner |
| 4 | verdict jury `contested` ou score < 0.5 | jury.py | tout humain (premier venu) |
| 5 | `template-backport` / modif de gabarit L1–L4 | C5 (à venir) + matrice | owner |
| 6 | pin humain à lever | C1 §4 | **celui qui a pinné** (personne d'autre) |
| 7 | boucle détectée (> K itérations même ticket) | C1 §5.4 | owner |
| 8 | question hors périmètre de rôle (contrat social) | Conversation Prompt | le rôle désigné |
| 9 | incident `level.incident` (deny sensible) | C1 §4 | owner |
| **10** | **retire / upgrade d'usine** (B1 §5) — *ajout daté 2026-12-05, réclamé par `design_cycle_usines.md`* | B1 · C5 | owner |

**Toute autre « question à l'humain » est un bug de design** (l'agent doit y répondre
seul ou ce n'est pas une tâche). Liste fermée = évite la dilution (si tout est HTL,
rien ne l'est).

## §3 — Format d'un Ask (l'objet unique)

```jsonc
{
  "id": "ask_<uuid>",
  "task": "T####",                 // la tâche d'origine (ou "kit" pour le projet)
  "conversation": "<id de conversation>",   // OÙ il reste (règle Conversation Prompt)
  "question": "…une phrase…",
  "class": "money|level|jury|backport|loop|role|incident|budget|retire",
  "options": [ { "id": "a", "label": "…", "effects": ["…"] }, … ],  // effets = conséquences concrètes
  "context": { "citations": ["fichier:ligne", "url?t="], "spent": "…", "level": "A2" },
  "default": "stop",               // SI PAS DE RÉPONSE : stop/blocked — JAMAIS « continuer »
  "deadline": "…",                 // optionnel
  "status": "asked|answered|expired",
  "ts": "…"
}
```
**Règles de contenu** (ce qui rend l'ask répondable en 30 s) :
1. **Une question, pas un rapport** — le détail est dans `context.citations` (jamais de
   pavé : « pointe vers les refs au lieu de coller »).
2. **Chaque option porte ses effets** (coût, niveau, périmètre) — l'humain décide sur
   conséquences, pas sur jargon.
3. **`default = stop`** : en cas de silence, rien ne se passe de sensible — l'expiration
   produit `blocked`, jamais une action (fail-closed humain aussi).
4. **Zéro ack** : l'agent ne répond pas « reçu » — il produit l'ask et se tait
   (Conversation Prompt).

## §4 — Le decision ledger (où vivent les décisions)

**Vérité** : événements `decision.asked` / `decision.answered` / `decision.expired` dans
`trace/journal/` (append-only, hashés) — c'est le ledger, au sens technique.
**Vues** (dérivées, jamais éditées à la main) :

| Vue | Format | Public | Contenu |
|---|---|---|---|
| `GET /v1/decisions` | JSON (route API future) | agents/HMI | dernière décision par tâche, statuts |
| `factory/<id>/decisions.md` | Markdown **généré** | humains | table : date · question · option choisie · effets · qui · revue prévue |
| `owner_notes.json` (L1, existant dans l'arbre) | JSON | owner | annotations humaines libres **à côté** du ledger (le seul endroit où l'humain écrit) |

**Champs de la ligne de ledger** (les mêmes que l'Ask + résolution) : `asked_ts ·
answered_ts · decider(humain) · option · effects_realised · review_date · outcome(à la
revue)`. Le champ **`review_date`** est obligatoire pour les décisions **structurelles**
(level, backport) : toute décision structurante est **revue** (« earned, not pre-declared »
— awsF), les décisions opérationnelles (jury, budget) non.

## §5 — Boucle de réponse (SLA, relances, oubli)

```
ask émis → lamp HMI (status_line) + mention dans la conversation
  ├─ réponse humaine (HMI questionnaire / slash / réponse dans le chat)
  │     → decision.answered → débloque (effets appliqués) → trace + decisions.md régénéré
  ├─ silence < 1 h  → rien (pas de spam)
  ├─ silence > SLA  → 1 relance dans la MÊME conversation (cron pulse, max 1/jour)
  ├─ expiration     → decision.expired → tâche blocked (default stop)
  │                    + digest quotidien des asks ouverts (un seul message, liste)
  └─ réponses tardives → acceptées TANT QUE la tâche est blocked (pas de rattrapage
                          après reprise : à ce moment-là = nouvel ask)
```
- **SLA par classe** : jury = 24 h · budget = 24 h · level/backport = 7 j (structurelles
  peuvent attendre) · incident = 4 h.
- **Anti-pattern interdit** : répondre partiellement (« fais comme tu veux ») — l'option
  par défaut (`stop`) est la seule réponse à l'absence.

## §6 — Où ça vit

```
engines/book/autonomy/team_ask.md      # contrat lisible (ces règles, §2 liste fermée)
engines/kernel/api/schemas/ask.json    # schéma §3 (futur build)
trace/journal/…  decision.*            # vérité
factory/<id>/decisions.md              # vue générée
.claude ou HMI : composant questionnaire # rendu (pattern TSF3 Team Ask UI)
```

## §7 — DoD du design

- [ ] liste fermée de **10** déclencheurs — toute escalade future = ajout daté au ledger
- [ ] tout Ask a : conversation, options+effets, citations, `default=stop`
- [ ] expiration → `blocked`, jamais d'action silencieuse (fail-closed prouvé)
- [ ] SLA + 1 relance/jour + digest = zéro spam, zéro ask oublié
- [ ] décisions structurelles portent `review_date` et sont revues (pas de verdict éternel)
- [ ] `decisions.md` = génération seule (jamais édité à la main)

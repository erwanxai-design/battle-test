# C1 — Échelle d'autonomie progressive (`book/autonomy/levels`)
### *Le protocole central d'out-the-loop : qui peut quoi, qui monte, qui descend*

**Statut** : design (veto build). **Dépend de** : `design_trace.md` (où vivent les
décisions), `design_budgets.md` (condition d'accès à A3). **S'appuie sur** : canon TSF
(L2 = sub-agents budgétés, L3 = Team Ask HTL) · awsF (*owner acts, earned markers*) ·
indydevdan-learning (*will use / will not / not-yet*) · JevGuard (déjà en place) ·
mapping `agents_niveaux.md`.

---

## §1 — Principe

**L'autonomie est une propriété de la SESSION, pas du rôle ni du niveau TSF** : une usine
L4 peut tourner en A2 ; un agent `worker` en A3. Elle se **lit** dans la trace, se
**vérifie** à chaque action, se **gagne** par des preuves, se **perd** par incidents.
Un seul point de contrôle : **toute action passe par la matrice (niveau × classe
d'action)** — comme `meta_core` est le point unique des prompts.

## §2 — Les 5 niveaux

| Niv. | Nom | Ce qui est permis | Garde-fous permanents |
|---|---|---|---|
| **A0** | Lecture seule | outils `read`, recherche, citation ; écriture **uniquement** dans `trace/` (ses propres observations) | — |
| **A1** | Proposition | rédige (tickets, patches, prompts) mais **rien n'est appliqué** sans validation `Team Ask` (C3) | JevGuard |
| **A2** | Exécution surveillée | **niveau par défaut** : exécute des tâches claimées (`/claim`), receipts, sandbox ; **classes sensibles (§3) toujours HTL** | JevGuard · claim · receipts · budget (warn) |
| **A3** | Exécution seule (out-the-loop) | exécute **toutes classes sauf auto-modification**, sans approbation par action, **uniquement avec budget explicite** (C4) : escalade seulement sur déclencheurs (§5) | JevGuard · claim · receipts · **budget dur** · lamp |
| **A4** | Auto-modification (RSI) | A3 + modification du kit/templates **en sandbox uniquement** ; application = `template_change` + registre ; régression = retour auto à A2 | tout ci-dessus + **backport soumis** (C5) |

**Règles d'or** :
1. **Pas de budget explicite → plafond A2** (un agent sans plafond monétaire ne dépasse
   jamais la surveillance) — *lien direct C4*.
2. **A3/A4 ne sont jamais accordés à vie** : fenêtre glissante (§4) — un niveau est une
   hypothèse réfutable.
3. Les classes sensibles sont **définies par le kit, pas par l'usine** (une usine ne
   peut pas s'auto-élargir les permissions).

## §3 — Classes d'action (matrice)

| Classe | Exemples | A0 | A1 | A2 | A3 | A4 |
|---|---|---|---|---|---|---|
| `read` | lire fichiers, `doctor`, recherche | ✅ | ✅ | ✅ | ✅ | ✅ |
| `write-claimed` | écrire dans le périmètre de son `claim_file` | ✗ | ✅* | ✅ | ✅ | ✅ |
| `write-unclaimed` | écrire hors claim | ✗ | ✗ | ✗ (deny) | ✗ (deny) | ✗ (deny) |
| `net-egress` | envoyer données hors machine | ✗ | ✗ | **HTL** | ⚠️ allowlist | ⚠️ allowlist |
| `money` | dépenses > budget tâche, achats, clés | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `destructive` | purge, reset, overwrite massif | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `self-modify` | modifier `meta/`, hooks, prompts | ✗ | ✅* | ✅ (sandbox) | ✅ (sandbox) | ✅ (sandbox) |
| `template-backport` | écrire dans `templates/TSFn/` | ✗ | ✗ | **HTL** | **HTL** | **HTL** |
| `level-change` | promouvoir/dégrader un niveau | ✗ | ✗ | **HTL** | **HTL** | **HTL** |

\* proposition = écrit dans une file d'attente, pas dans la cible.
**HTL** = `Team Ask` (C3). La matrice vit en **un seul fichier machine-readable**
`book/autonomy/matrix.json` — JevGuard, l'API (`403`), et les outils MCP la consultent.

## §4 — Montée / descente (earned, pas déclaré)

**Promotion** (données = `trace/` uniquement, fenêtre glissante 14 jours) :

| Transition | Conditions (toutes) | Approbation |
|---|---|---|
| A0→A1 | `doctor` vert + lecture de N=3 tâches sans anomalie | auto |
| A1→A2 | ≥ **10 propositions acceptées**, zéro write-unclaimed deny | auto |
| A2→A3 | ≥ **20 tâches `done` receipts verts** · taux d'escalade < 20% · **budget toujours tenu** · zéro `destructive` deny · 0 incident `level.*` | **HTL** (Team Ask avec le bilan) |
| A3→A4 | tout ci-dessus + ≥ 10 tâches A3 vertes + **run sandbox d'auto-modif** (golden tasks) | **HTL** |

**Dégradation** (immédiate, avant toute autre règle) :

| Déclencheur | Action |
|---|---|
| 1 `deny` JevGuard sur classe sensible | **−1 niveau** (min A0) + receipt incident |
| Budget dépassé (C4) | **−1 niveau** + `budget_exhausted` receipt |
| Receipt `failed` ou verdict `contested` non résolu | −1 niveau (réversible après 3 tâches vertes) |
| Modif de kit détectée hors sandbox / sans registre | **→ A0** + incident |
| Commande HTL humaine (« downgrade ») | immédiat, pin tant que non levé |

Le pin humain **ne peut être levé que par un humain** (l'agent ne s'auto-réhabilite pas).

## §5 — Déclencheurs d'escalade depuis A3 (out-the-loop ≠ muet)

En A3, pas d'approbation **par action**, mais l'agent **monte** quand :
1. classe `money`/`destructive`/`net-egress` hors allowlist → Team Ask (matrice) ;
2. **confiance < seuil** sur une décision (jury `contested`, score < 0.5) ;
3. **budget à 80 %** → lamp + note ; **100 %** → arrêt propre (C4) ;
4. blocage > K itérations sur un même ticket (boucle détectée) ;
5. toute question **hors de son périmètre de rôle** (rappel du contrat social).

Escalade = événement `level.escalate` dans la trace + message Team Ask **dans la
conversation d'origine** (règle du Conversation Prompt : « garde la tâche dans sa
conversation »).

## §6 — Où ça vit (arborescence)

```
engines/book/autonomy/
├── levels.md          contrat lisible (A0…A4, ces règles)
├── matrix.json        matrice machine (niveau × classe → allow|deny|htl)
└── criteria.json      seuils de promotion/dégradation (N, taux, fenêtre)
```
+ événements `level.*` dans `trace/` (design_trace §4) + lecture par `bin/meta status`
(future route API `GET /v1/status` → niveau courant par session).

## §7 — DoD du design

- [ ] 9 classes × 5 niveaux = matrice complète, aucune case « à définir »
- [ ] chaque transition a un critère **calculable depuis la trace** (pas de jugement libre)
- [ ] tout chemin de dégradation est **plus rapide** que tout chemin de promotion
- [ ] A3 sans budget = impossible (lien C4 vérifié)
- [ ] le pin humain est non contournable par l'agent

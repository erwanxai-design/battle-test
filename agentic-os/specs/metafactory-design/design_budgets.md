# C4 — Budgets & économie (`budget.*`)
### *La garde-fou des boucles autonomes : rien ne tourne sans plafond, rien ne dépasse en silence*

**Statut** : design (veto build). **Dépend de** : `design_trace.md` (ledger dans la
trace). **Contraint** : `design_autonomie.md` (pas de budget → plafond A2).
**S'appuie sur** : best-of-N « score ↓ puis **economy ↓** » · TSF2 « budgets stricts
temps et tokens » · cleo `selfimprove/budget.ts` (fixes budgétés) · awsF `core/src/quota/`
+ `traps/` · agentum bornes (6 dispatchers × 4 workers) · `adapters/models/openrouter-*.ts`
(prix déjà catalogués).

---

## §1 — Principes

1. **Pas de budget, pas d'autonomie** : toute session qui exécute (A2+) porte un budget ;
   l'absence de budget = plafond A2 (C1) et comportement = **fail-closed** (stop avant
   dépense, pas après).
2. **Jamais de dépassement silencieux** : 80 % = lamp visible, 100 % = arrêt propre.
   Dépassement = bug = incident `budget.overrun` (−1 niveau, C1).
3. **Tout dépenseur a un compte** : chaque appel LLM / lot d'outils écrit une ligne
   **append-only** dans le ledger de la trace — la vérité du solde vient du journal,
   pas d'un compteur en mémoire.
4. **Le coût est une donnée, pas une surprise** : prix unitaires viennent du catalogue
   OpenRouter déjà intégré (`adapters/models/`) — sinon estimation conservatrice.

## §2 — Les comptes (5 niveaux de plafond)

| Compte | Portée | Défaut | Qui le pose |
|---|---|---|---|
| `task` | 1 tâche / ticket | obligatoire pour A3 (C1) | claim de la tâche |
| `session` | 1 session agent | dérivé du task restant | le harness |
| `factory:day` | usine / jour civile | meta.toml `[budget]` | owner (HTL) |
| `machine:week` | machine / semaine | meta.toml global | humain |
| `project` | plafond absolu du projet | humain, rarement touché | humain (HTL) |

**Précedence** (annonce A2) : `criteria/defaults < meta.toml < env META_BUDGET_* < flag
CLI < Team Ask (top-up)`. Un top-up est un événement `budget.grant` (HTL, tracé).

## §3 — Unités & mesure

- **1 unité = 1 token** pour le comptage ; **1 unité de coût = USD** pour le plafond
  monétaire ; **temps = secondes wall-clock** pour les budgets de délai (TSF2).
- Chaque réponse modèle fournit usage (input/output/cache) → ligne :
  `{ts, session, task, account, model, tokens_in, tokens_out, cost_usd, ms}`.
- Outils : coût forfaitaire configuré (≈0) sauf egress payant.
- **Agrégats** : vues SQLite dérivées (`spend_today`, `spend_task`) — lecture seule,
  la vérité = le journal (design_trace).

## §4 — Mécanique (au plus près de l'appel)

```
avant chaque appel LLM / lot d'outils :
  solde =Σ journal (compte courant + parents)          # lecture, pas de compteur volatil
  si solde ≥ 100%  → STOP : receipt budget_exhausted + événement budget.exhausted
                      + level.-1 (C1) + Team Ask « top-up ? » (dans la conversation)
  si solde ≥ 80%   → lamp (status_line) + mention dans le prochain résumé de contexte
  sinon            → appel + écriture ligne ledger (même transaction logique : ledger
                      AVANT effet visible — fail-closed sur erreur d'écriture)
```
- **Atomicité** : si l'écriture ledger échoue → pas d'appel (jamais de dépense non
  tracée). C'est le même réflexe que « pas de receipt, pas de done ».
- **Borne concurrence** (agentum) : les comptes `factory:day` sont partagés entre
  sessions de l'usine — un dispatch coûte à la usine, pas seulement à la session.

## §5 — Économie comme signal (RSI + Best-of-N)

1. **Best-of-N** : le tri existant (score ↓ puis economy ↓) devient **pondéré par le
   budget restant** — une variante qui fait exploser le compteur sort du classement
   (receipt `jury` porte désormais `cost` par variante).
2. **Leçons économiques** : `lesson.*` peut porter « avert X tokens » → entre dans le
   contexte (C7) : la machine apprend aussi **où ça coûte**.
3. **Dashboard** (A6) : coût par tâche/usine/niveau d'autonomie — la métrique qui dit
   si « match the scale to the task » est vrai (L1 vs L3 coût réel comparé).

## §6 — Dépassement : la chorégraphie exacte

| Étape | Action | Trace |
|---|---|---|
| 1 | stop atomique (fin de l'outil en cours, rien de neuf) | — |
| 2 | receipt `budget_exhausted` (compte, seuil, dépensé, requête) | `receipt.*` |
| 3 | −1 niveau (A3→A2, A2 reste A2 mais stop tâche) | `level.change` |
| 4 | Team Ask dans la conversation : « top-up / stop / re-scoped » | `decision.*` |
| 5 | si `stop` : tâche → `blocked` (pas `failed` — ce n'est pas un échec d'agent) | `task.*` |

## §7 — Où ça vit

```
trace/journal/…            ledger append-only (vérité)     ← design_trace
trace/trace.db             vues d'agrégation (dérivé)
factory/meta.toml [budget] plafonds configurés
engines/book/autonomy/criteria.json   seuils 80/100 % partagés C1/C4
future : GET /v1/status → comptes + niveau (route 13 enrichie)
```

## §8 — DoD du design

- [ ] aucun chemin d'appel modèle sans vérification de solde préalable
- [ ] échec d'écriture ledger = échec de l'appel (fail-closed démontré)
- [ ] 5 comptes + precedence tranchés ; top-up = événement HTL tracé
- [ ] chorégraphie 100 % : stop → receipt → level → ask → blocked, testable en simulation
- [ ] best-of-N lit le coût par variante (economy n'est plus un bonus, c'est une contrainte)

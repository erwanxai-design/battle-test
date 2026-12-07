# Corpus de design META — provenance

**Source :** `inbox/pack_construction_metafactory.zip` (6 811 654 octets)
**SHA-256 de l'archive :** `a3fe414f629954666276e8302d203cf9d6021b76129446d223f23de47d84e591`
**Généré par :** session du 2026-12-05 · **veto build actif** dans le pack d'origine.
**Copié le :** 2026-12-07, à l'identique, sans modification.

## Fichiers

| Fichier | Objet | Destinataire dans `agentic-os` |
|---|---|---|
| `design_trace.md` | A1+D5 : journal append-only = vérité, SQLite = index dérivé, 11 préfixes, 5 invariants | `trace/` (déjà implémenté) + Phase 3 : index reconstruisible |
| `design_budgets.md` | C4 : 5 comptes, ledger, fail-closed 80/100 %, chorégraphie de dépassement | **Phase 3 — crate `control`** |
| `design_autonomie.md` | C1 : niveaux A0→A4, matrice 9 classes × 5 niveaux, promotion/dégradation calculables | **Phase 3 — crate `control`** |
| `design_team_ask.md` | C3 : 10 déclencheurs fermés, format unique d'Ask, decision ledger | **Phase 3 — crate `control`** |
| `design_cycle_usines.md` | B1 : 5 états d'usine (MINTED/RUNNING/PAUSED/RETIRED/FAILED), CRUD ↔ événements | **Phase 3 — crate `control`** |
| `design_dod_projet.md` | C8 : 5 portes P0→P4, 6 drills, golden tasks, révocation | Phase 3+ (gates) |
| `design_config.md` | A2 : 6 couches de précédence, provenance par clé | Phase 4 |
| `design_erreurs.md` | A3 : taxonomie `E_*`, mapping CLI/HTTP/MCP | Phase 4 |
| `design_mailbox_transport.md` | B3 : disque → hub HTTP → A2A, exactly-once | Phase 4/5 |
| `design_projection.md` | A4 : manifest + generate, drift, blocs CAAMP | Phase 6 |
| `design_hygiene.md` | D1–D5 : SBOM, schémas, bootstrap, runbook | Transverse |
| `design_reste.md` | B2/B4/B5/B6/C5/C6/C7/A5–A8 (11 dossiers) | Phase 5+ |
| `spec_api_systeme.md` | 15 routes API + 4 serveurs MCP / 14 tools | Phase 3/4 |

## Empreintes (SHA-256 tronquées) — vérifiées identiques à la source

| Fichier | SHA-256 (16 premiers) | Statut |
|---|---|---|
| `design_autonomie.md` | `80f4b178866d5b61…` | identique |
| `design_budgets.md` | `d079d14c021a918a…` | identique |
| `design_config.md` | `541f1e0fc7bc77cf…` | identique |
| `design_cycle_usines.md` | `7b539f055be53877…` | identique |
| `design_dod_projet.md` | `1bf05c7433bace18…` | identique |
| `design_erreurs.md` | `c13024b873436e30…` | identique |
| `design_hygiene.md` | `39206cc2ad704ed7…` | identique |
| `design_mailbox_transport.md` | `d315e1bc10dc4b62…` | identique |
| `design_projection.md` | `e434a7efdcbba261…` | identique |
| `design_reste.md` | `fc2b2e0d01c6f914…` | identique |
| `design_team_ask.md` | `f4553fbdc18990f7…` | identique |
| `design_trace.md` | `9e280927c60e60a6…` | identique |
| `spec_api_systeme.md` | `f8da22c0a7cc5bb4…` | identique |

## Règles d'usage

1. **Le pack reste la référence canonique** ; ces copies servent à versionner le contrat aux côtés du code.
2. Les documents sont en **français**, extraits du pack FR canonique. `specs/rsi-5-elements/` reste le
   miroir **EN**, partiel (mission + `design_trace`, `design_autonomie`, `design_budgets`,
   `spec_api_systeme`) : pour travailler sur un contrat, **utiliser ce corpus FR**.
3. **Ne pas considérer le design comme implémenté** : chaque document porte son propre DoD (section
   « DoD du design ») ; une case cochée dans ce corpus ne vaut que si un test de `agentic-os` la couvre.
4. Toute divergence entre le code et le design doit être **documentée** (soit le code est en retard, et
   c'est un TODO, soit le design est dépassé, et le corpus doit être mis à jour avec justification).

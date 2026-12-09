# Tracker des intégrations — `agentic-os`

Tableau de suivi **exhaustif** de tous les éléments posés à la racine du dépôt.
Il est le **point d'entrée des sessions Arena** : chaque session note sa
progression sur la colonne **État** et **Session / PR**.

## Legende

| État | Signification |
|---|---|
| ✅ `intégrée` | L'élément est fusionné dans `agentic-os` ; la source est archivée dans `legacy/`. |
| 🔄 `en cours` | Une session travaille à l'intégration (code écrit, non encore validé/fusionné). |
| ⏳ `à faire` | À intégrer dans une session future. |

## Éléments intégrés (archive `legacy/`)

| Élément | Taille | État | Emplacement cible / intégré | Session / PR |
|---|---|---|---|---|
| `os-test-1.zip` | 139K | ✅ intégrée | `agentic-os/arenas_evo/` + `agentic-os/arenas/` | fusion PR #1 |
| `OS test 1.md` | 19K | ✅ intégrée | spécifications → `agentic-os/arenas_evo/` | fusion PR #1 |
| `os-test-2.zip` | 2.3M | ✅ intégrée | `agentic-os/kernel/` + `agentic-os/axiom/` | fusion PR #1 |
| `OS test 2.md` | 2.9K | ✅ intégrée | spécifications → `agentic-os/kernel/` | fusion PR #1 |
| `os-test-3.zip` | 115K | ✅ intégrée | `agentic-os/axiom/` + `agentic-os/arenas/` | fusion PR #1 |
| `icor-for-life-vault-3.0.3.zip` | 4.0M | ✅ intégrée | `agentic-os/ntore/` — **socle ICOR** de ntore v0.1 | branche `arena/d6a34012-battle-test`, PR à venir |
| `superfounder-global.zip` | 1.9M | ✅ intégrée | `agentic-os/ntore/12 Superfounder/` — **module Superfounder** de ntore v0.1 | branche `arena/d6a34012-battle-test`, PR à venir |
| `OS test 3.md` | 1.1K | ✅ intégrée | spécifications → `agentic-os/axiom/` | fusion PR #1 |

Sources archivées dans `legacy/build-1/`, `legacy/build-2/`, `legacy/build-3/`.

## Éléments en racine — à intégrer

| Élément | Taille | État | Emplacement cible proposé | Session / PR |
|---|---|---|---|---|
| `ERWANxAI-IP-REPUTATION-SPEC-PACK-2026-12-03.zip` | 15M | ⏳ à faire | RSI reputation (Niveau 0/3) | — |
| `darkfactory-local.zip` | 6.1M | ⏳ à faire | metrier déterminer | — |
| `pack_construction_metafactory.zip` | 6.5M | ⏳ à faire | metrier déterminer | — |
| `pack_construction_metafactory_en.zip` | 6.5M | ⏳ à faire | metrier déterminer | — |
| `eliott-meunier-catalogue-main.zip` | 358K | ⏳ à faire | metrier déterminer | — |
| `opendevindex_session.zip` | 17M | ⏳ à faire | metrier déterminer | — |
| `takeout-20261202T164254Z-1-001.zip` | 6.0M | ⏳ à faire | metrier déterminer | — |
| `tinyfactory-main.zip` | 1.5M | ⏳ à faire | metrier déterminer | — |

## Convention de mise à jour

À la fin d'une session Arena qui implémente un élément :

1. Mettre à jour l'**État** de la ligne concernée (`en cours` → `intégrée`).
2. Préciser l'**emplacement cible** réel dans `agentic-os`.
3. Indiquer la **Session / PR** (branche + numéro de PR).
4. **Déplacer l'élément** racine vers `legacy/` (créer un sous-dossier si
   nécessaire) et le **committer** avec le rapport.

## Indicateurs

- **Intégrées :** 8 / 16
- **En racine (à intégrer) :** 8
- **En cours :** 0

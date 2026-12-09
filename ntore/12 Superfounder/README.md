# Superfounder Global OS

**Un système agentic global : un noyau Superfounder OS partagé + 13 dirigeants (personas) orchestrés comme des agents.**

Ce dépôt intègre les 13 dépôts `superfounder-os-*` de `hugrowth98` dans une seule architecture multi-agents. Au lieu de 13 copies du même template (avec 13 fois les mêmes skills dupliqués), il y a **un seul noyau** et **13 cerveaux** branchés dessus.

## Le problème résolu

Chaque dépôt personnalisé contenait ~400 fichiers dont ~390 identiques (les skills). 13 dépôts = 13 fois le même moteur. Ici :

- **1 noyau** (`10_Skills/`, `scripts/`, `docs/`) en version **7.0.1** — mis à jour une fois, profite aux 13 agents.
- **13 agents** (`personas/<slug>/`) — chacun garde son second cerveau et sa fiche prospection, isolés les uns des autres.
- **1 orchestrateur** (`CLAUDE.md`, `10_Skills/orchestrator/`, `scripts/orchestrator.py`, `registry.json`) — route chaque demande vers le bon agent.

## Les 13 agents

| Slug | Dirigeant | Entreprise | Secteur |
|---|---|---|---|
| `alexandre-uzan` | Alexandre Uzan | Actiom / EZRA Formation | Formation pro (Qualiopi, CPF, OPCO) |
| `amelle-elkhabli` | Amelle Elkhabli | OpenCertif | Certifications IT (Certiport, Pearson VUE) |
| `antony-frandsen` | Antony Frandsen | La Villa Vape | Boutiques vape / franchise |
| `aymar-destremau` | Aymar Destremau | Banger ! | Agence vidéo pub (Meta, TikTok) |
| `jean-yves-pelicier` | Jean-Yves Pélicier | INOVAFI | Aides publiques / innovation |
| `laurent-dasnois` | Laurent Dasnois | Gallys | Transmission de PME |
| `leonard-azria` | Leonard Azria | AccessMedia | Contenus éditoriaux (Figaro) |
| `marc-merzoug` | Marc Merzoug | Cleversign | IA pour l'hôtellerie |
| `olivier-melina` | Olivier Melina | BZH Groupe Immobilier | Immobilier d'entreprise |
| `patrick-lorrain` | Patrick Lorrain | Auto Marquage | Flocage véhicules pro |
| `polia-todorova` | Polia Todorova | Print and Pack EU | Imprimerie / packaging |
| `thomas-lejeune` | Thomas Lejeune | Webdeclic | Agence WordPress |
| `vincent-richet` | Vincent Richet | Groupe One XPerience | Événementiel / transformation |

Détail complet : `registry.json` et `personas/README.md`.

## Architecture

```
superfounder-global/
├── CLAUDE.md / AGENTS.md          orchestrateur (routage, isolation, cross-persona)
├── registry.json                  les 13 agents (métadonnées)
├── 10_Skills/                     NOYAU 7.0.1 partagé (42+ skills, 7 masters, Content Brain)
├── scripts/                       scripts du noyau + orchestrator.py
├── docs/                          docs du noyau (second-cerveau, prospection, contenu)
├── personas/
│   ├── <slug>/                    un agent : 01_About-Me, 02_Contexte, 05_Departements...
│   │   └── persona.json           métadonnées de l'agent
│   └── _template/                 squelette pour un nouvel agent
├── cross-persona/                 synergies, matrice comparative, livrables multi-agents
├── 00_Inbox/ ... 11_Archives/     dossiers partagés du noyau (référence)
└── CLAUDE-kernel.md etc.          noyau d'origine archivé (référence)
```

## Démarrer

```bash
git clone <ce dépôt> MonOS-Global
cd MonOS-Global
claude
```

Puis dans le chat : `Pour Laurent Dasnois, ...` ou `Liste les agents`. L'orchestrateur charge le contexte de l'agent et délègue aux skills du noyau.

Prérequis : Claude Code (ou Codex / OpenCode) + abonnement payant. Python 3.10+ pour les scripts.

## Utiliser l'orchestrateur en ligne de commande

```bash
python3 scripts/orchestrator.py list                  # les 13 agents
python3 scripts/orchestrator.py show laurent-dasnois  # fiche d'un agent
python3 scripts/orchestrator.py switch thomas-lejeune # contexte à charger
python3 scripts/orchestrator.py validate              # intégrité des 13 agents
python3 scripts/orchestrator.py compare secteur       # tableau comparatif
```

## Tâches cross-persona

Comparaisons, synergies, prospection croisée : voir `cross-persona/synergies.md` et `cross-persona/matrice-comparative.md`. Les livrables multi-agents vont dans `cross-persona/livrables/`, jamais dans le dossier d'un agent.

## État des socles

- Noyau : **7.0.1** (Content Brain inclus).
- `aymar-destremau` : généré sur 7.0.0 (a le Content Brain, sans le correctif 7.0.1).
- Les 12 autres agents : second cerveau et GTM pré-remplis sur socle 6.4.0, branchés ici sur le noyau 7.0.1. Leurs dossiers `05_Departements/Marketing/` restent à l'ancien format : appliquer le pack `superfounder-os-mise-a-jour-contenu` (dépôt `hugrowth98`) par agent pour obtenir le Content Brain.

## Licence

MIT (héritée du noyau Superfounder OS).

# Personas (agents)

Chaque dossier `personas/<slug>/` est un **agent** : le second cerveau d'un dirigeant, isolé des autres.

## Contenu d'un agent

```
personas/<slug>/
├── persona.json          métadonnées (nom, entreprise, secteur, lieu, offre, socle)
├── .source-repo          dépôt GitHub d'origine
├── 01_About-Me/          qui il est (chargé à chaque session de l'agent)
├── 02_Contexte/          offre, clients, voix, standards (7 fichiers)
├── 05_Departements/      dont Go-to-Market/ (fiche prospection pré-remplie)
├── 00_Inbox/ ...         dossiers de travail de l'agent
└── 09_Journal/           journal de l'agent (via /done)
```

Le noyau (skills, scripts) n'est **pas** dupliqué ici : il est à la racine (`10_Skills/`, `scripts/`).

## Les 13 agents

| Slug | Dirigeant | Entreprise | Socle d'origine |
|---|---|---|---|
| `alexandre-uzan` | Alexandre Uzan | Actiom / EZRA Formation | 6.4.0 |
| `amelle-elkhabli` | Amelle Elkhabli | OpenCertif | 6.4.0 |
| `antony-frandsen` | Antony Frandsen | La Villa Vape | 6.4.0 |
| `aymar-destremau` | Aymar Destremau | Banger ! | 7.0.0 |
| `jean-yves-pelicier` | Jean-Yves Pélicier | INOVAFI | 6.4.0 |
| `laurent-dasnois` | Laurent Dasnois | Gallys | 6.4.0 |
| `leonard-azria` | Leonard Azria | AccessMedia | 6.4.0 |
| `marc-merzoug` | Marc Merzoug | Cleversign | 6.4.0 |
| `olivier-melina` | Olivier Melina | BZH Groupe Immobilier | 6.4.0 |
| `patrick-lorrain` | Patrick Lorrain | Auto Marquage | 6.4.0 |
| `polia-todorova` | Polia Todorova | Print and Pack EU | 6.4.0 |
| `thomas-lejeune` | Thomas Lejeune | Webdeclic | 6.4.0 |
| `vincent-richet` | Vincent Richet | Groupe One XPerience | 6.4.0 |

## Ajouter un agent

1. Copier `_template/` vers `personas/<nouveau-slug>/`.
2. Remplir `persona.json` et ajouter l'entrée dans `registry.json` (racine).
3. Remplir `01_About-Me/` et `02_Contexte/` (ou lancer `Installe mon second cerveau` pour l'agent).
4. Valider : `python3 scripts/orchestrator.py validate`.

## Règle d'isolation

Un agent ne lit que son propre dossier. Les tâches multi-agents passent par l'orchestrateur et écrivent dans `cross-persona/livrables/`.

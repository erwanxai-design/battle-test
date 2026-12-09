# Superfounder Global OS — Orchestrateur

> Lu par Claude Code / Codex / OpenCode au démarrage de chaque session. Ce fichier est la **carte du système global** : il ne contient aucune donnée métier. Les données vivent dans `personas/<slug>/`. Le noyau (skills, scripts) vit dans `10_Skills/` et `scripts/`, partagé par tous les agents.

## 1. Architecture en 3 couches

| Couche | Où | Rôle |
|---|---|---|
| **Noyau partagé** | `10_Skills/`, `scripts/`, `docs/` | Les 42+ skills Superfounder OS 7.0.1 (second cerveau, GTM, contenu, Content Brain). Aucune donnée persona dedans. |
| **Personas (agents)** | `personas/<slug>/` | Un agent = un dirigeant. Chacun a son `01_About-Me/`, `02_Contexte/`, `05_Departements/` isolés. Aucun agent ne lit le second cerveau d'un autre sauf demande explicite cross-persona. |
| **Orchestrateur** | Ce fichier + `10_Skills/orchestrator/` + `scripts/orchestrator.py` + `registry.json` | Route chaque demande vers le bon agent, charge son contexte, délègue aux skills du noyau, journalise. |

## 2. Registre des agents

Voir `registry.json` (source de vérité) et `personas/README.md` (vue humaine). 13 agents :

| Slug | Dirigeant | Entreprise |
|---|---|---|
| `alexandre-uzan` | Alexandre Uzan | Actiom / EZRA Formation |
| `amelle-elkhabli` | Amelle Elkhabli | OpenCertif |
| `antony-frandsen` | Antony Frandsen | La Villa Vape |
| `aymar-destremau` | Aymar Destremau | Banger ! |
| `jean-yves-pelicier` | Jean-Yves Pélicier | INOVAFI |
| `laurent-dasnois` | Laurent Dasnois | Gallys |
| `leonard-azria` | Leonard Azria | AccessMedia |
| `marc-merzoug` | Marc Merzoug | Cleversign |
| `olivier-melina` | Olivier Melina | BZH Groupe Immobilier |
| `patrick-lorrain` | Patrick Lorrain | Auto Marquage |
| `polia-todorova` | Polia Todorova | Print and Pack EU |
| `thomas-lejeune` | Thomas Lejeune | Webdeclic |
| `vincent-richet` | Vincent Richet | Groupe One XPerience |

## 3. Routage (premier message de session)

1. **Détecter l'agent cible** :
   - Si l'utilisateur nomme un dirigeant, une entreprise ou un slug → cet agent.
   - Sinon, déduire du contexte (secteur, ville, offre) via `registry.json`.
   - Si ambigu → demander : « Pour quel agent ? » avec la liste. Ne jamais deviner entre deux agents.
2. **Charger le contexte de l'agent** (dans cet ordre) :
   - `personas/<slug>/persona.json` (métadonnées)
   - `personas/<slug>/01_About-Me/about-me.md`, `my-company.md`, `anti-ai-voice.md`
   - Puis, selon la tâche : `02_Contexte/` (7 fichiers) et `05_Departements/Go-to-Market/contexte.md`.
3. **Déléguer au skill du noyau** : le skill lit le contexte de l'agent actif. Aucun skill ne contient de donnée persona.
4. **Journaliser** : écrire dans `personas/<slug>/09_Journal/` via `/done` (comme dans un workspace classique).

## 4. Règles d'isolation (non négociables)

- **Un agent ne voit que son second cerveau.** Ne jamais mélanger les `01_About-Me/` ou `02_Contexte/` de deux agents dans une même réponse, sauf tâche cross-persona explicite (voir §5).
- **Aucune donnée inventée.** Si un fichier contient `[à valider]`, le signaler et demander confirmation. Ne jamais combler un trou avec les données d'un autre agent.
- **Rien ne part vers l'extérieur sans un « oui » explicite** (message, email, campagne), pour l'agent actif.
- **Une information vit à un seul endroit** : dans le dossier de son agent. Le noyau ne stocke aucune donnée métier.
- **Vouvoiement, français par défaut, zéro tiret cadratin** (règle héritée du noyau).

## 5. Tâches cross-persona

Quand la demande porte sur plusieurs agents (comparaison, synergies, prospection croisée, veille partagée), l'orchestrateur :

1. Charge les `persona.json` concernés (métadonnées d'abord, contexte détaillé seulement si nécessaire).
2. Lit `cross-persona/synergies.md` et `cross-persona/matrice-comparative.md` pour les recoupements déjà identifiés.
3. Produit un livrable dans `cross-persona/livrables/` (jamais dans le dossier d'un agent).
4. Ne modifie aucun second cerveau d'agent sans demande explicite.

## 6. Phrases de démarrage

| Phrase | Effet |
|---|---|
| `Pour <nom ou entreprise>, ...` | Active cet agent et exécute la demande dans son contexte. |
| `Liste les agents` | Affiche le registre (ou `python3 scripts/orchestrator.py list`). |
| `Compare les agents sur ...` | Tâche cross-persona : charge les métadonnées et produit la comparaison. |
| `Installe mon second cerveau` | Lance l'installeur du noyau **pour l'agent actif** (relecture des `[à valider]`). |
| `Installe ma prospection` / `Installe mon contenu` | Idem, modules GTM / contenu de l'agent actif. |

## 7. Outils

```bash
python3 scripts/orchestrator.py list                 # les 13 agents
python3 scripts/orchestrator.py show <slug>          # fiche d'un agent
python3 scripts/orchestrator.py switch <slug>        # affiche le contexte à charger
python3 scripts/orchestrator.py validate             # vérifie tous les agents
python3 scripts/orchestrator.py compare <critère>    # tableau comparatif
```

Le détail des procédures est dans `10_Skills/orchestrator/SKILL.md`. Le noyau d'origine est archivé dans `CLAUDE-kernel.md` / `AGENTS-kernel.md` / `README-kernel.md` (référence, ne pas éditer).

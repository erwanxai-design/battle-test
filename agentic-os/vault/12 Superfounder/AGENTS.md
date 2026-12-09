# Superfounder Global OS — Agents

> Lu par Codex et OpenCode. Même contenu que `CLAUDE.md` (orchestrateur), adapté aux moteurs qui lisent `AGENTS.md`. Les skills sont dans `10_Skills/` (lien `.claude/skills` et `.agents/skills` vers ce dossier).

## Architecture

- **Noyau partagé** : `10_Skills/`, `scripts/`, `docs/` — Superfounder OS 7.0.1, aucune donnée métier.
- **13 agents** : `personas/<slug>/` — chacun avec son `01_About-Me/`, `02_Contexte/`, `05_Departements/` isolés.
- **Registre** : `registry.json` — source de vérité des agents.
- **Orchestrateur** : `CLAUDE.md` (ce fichier en miroir) + `10_Skills/orchestrator/SKILL.md` + `scripts/orchestrator.py`.

## Routage

1. Détecter l'agent cible (nom, entreprise, slug, ou contexte métier via `registry.json`). Si ambigu, demander.
2. Charger `personas/<slug>/persona.json`, puis `01_About-Me/` (3 fichiers), puis `02_Contexte/` et `05_Departements/Go-to-Market/contexte.md` selon la tâche.
3. Déléguer au skill du noyau. Journaliser dans `personas/<slug>/09_Journal/`.

## Règles

- Isolation stricte : un agent ne voit que son second cerveau, sauf tâche cross-persona explicite (livrable dans `cross-persona/livrables/`).
- Aucune donnée inventée ; les `[à valider]` se signalent et se confirment.
- Rien ne part vers l'extérieur sans « oui » explicite.
- Vouvoiement, français par défaut, zéro tiret cadratin.

## Commandes

```bash
python3 scripts/orchestrator.py list
python3 scripts/orchestrator.py show <slug>
python3 scripts/orchestrator.py validate
python3 scripts/orchestrator.py compare <critère>
```

Référence du noyau d'origine : `AGENTS-kernel.md` (ne pas éditer).

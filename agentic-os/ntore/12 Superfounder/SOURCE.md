# SOURCE — NTORE v0.1

**Fusion créée le 2026-12-09** à partir des deux archives de l'inbox du dépôt `battle-test`.
Les archives sources sont **lues, jamais modifiées** (règle du dépôt).

| Élément | Archive | SHA-256 | Fichiers |
|---|---|---|---|
| **Socle** — vault de base, à la racine de `ntore/` | `inbox/icor-for-life-vault-3.0.3.zip` | `43def961ad43fc0b89e41e79e17d71362aed6dc823049dd5aa15c50f3ff16198` | 224 |
| **Module** — intégralité sous `12 Superfounder/` | `inbox/superfounder-global.zip` | `04f97c135f493bb7588c81cf6e47052dc5de3e297fe34bd3eaa92e58e8379736` | 1 622 |

## Règles de fusion appliquées

1. **ICOR for Life 3.0.3 est le socle** : dossiers `00 Inbox` → `11 Databases`, `_System/`,
   `.obsidian/` (14 plugins ICOR), `.agents/skills/`, `.claude/`, `.icor-for-life/`,
   `AGENTS.md`, `AboutMe.md`, `README.md`, `LICENSE.md` — copiés **tels quels**, aucun fichier
   du socle déplacé ni renommé.
2. **Superfounder Global OS 7.0.1 est intégré en entier** (personas, skills, scripts, docs,
   orchestrateur, dossiers partagés du noyau) dans `12 Superfounder/`, dont les chemins internes
   relatifs restent valides :
   - `scripts/orchestrator.py` se localise via `Path(__file__).parent.parent` → trouve
     `registry.json` et `personas/` dans le module ;
   - `CLAUDE.md` / `AGENTS.md` référencent `10_Skills/`, `personas/`, `scripts/`,
     `cross-persona/` relativement au module.
3. **Pas de collision résolue par suppression** : les seuls noms communs aux deux systèmes
   étaient `AGENTS.md` et `README.md` à la racine — Superfounder vit dans son sous-dossier,
   ses versions restent donc `12 Superfounder/AGENTS.md` et `12 Superfounder/README.md`.
4. **Les skills des deux systèmes ne sont pas fusionnés** : `weekly-review` existe dans
   `.agents/skills/` (ICOR) **et** dans `12 Superfounder/10_Skills/` (Superfounder) avec des
   rôles différents. Chaque famille reste à sa place ; le routage est décrit dans le pont AGENTS.md.
5. **Ponts ajoutés** (seuls fichiers créés, hors module) :
   - section **NTORE v0.1** en tête de `AGENTS.md` (routage vie perso ↔ business) ;
   - `CLAUDE.md` racine (point d'entrée mince pour Claude Code) ;
   - encart **NTORE v0.1** en tête de `README.md` ;
   - ce fichier.
6. **Secrets** : `.env` jamais créé ; le `.env.example` et le `.gitignore` de Superfounder
   sont conservés dans `12 Superfounder/` (ils couvrent `.env`, cookies, compteurs de scripts).

## Deuxième étape prévue

Intégration du vault à `agentic-os/` (voir `legacy/INTEGRATIONS.md` pour la convention).

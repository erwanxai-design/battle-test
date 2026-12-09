# Vault v0.1 — CLAUDE.md

Vault Obsidian de l'OS : **ICOR for Life 3.0.3** (socle) + **Superfounder Global OS 7.0.1** (module `12 Superfounder/`).

1. Lis d'abord `AGENTS.md` (règles du vault ICOR — principes, dossiers, permissions) puis `AboutMe.md`.
2. **Vie perso** (notes, journal, objets, contacts, sources, workbench) → structure ICOR `00 Inbox` → `11 Databases`, règles et skills ICOR (`.agents/skills/`, `.claude/skills/`).
3. **Business** (13 personas dirigeants, prospection, contenu, GTM) → ouvre `12 Superfounder/CLAUDE.md` (orchestrateur) :
   - registre et routage : `registry.json`, `personas/<slug>/` ;
   - CLI : `python3 "12 Superfounder/scripts/orchestrator.py" list|show <slug>|validate` ;
   - skills : `12 Superfounder/10_Skills/` (ne pas les mélanger avec les skills ICOR : `weekly-review` existe des deux côtés).
4. Ne jamais écrire dans `12 Superfounder/` au nom d'un persona sans passer par son contexte ; les livrables cross-persona vont dans `12 Superfounder/cross-persona/livrables/`.
5. Provenance, SHA-256 et règles de fusion : `12 Superfounder/SOURCE.md`.

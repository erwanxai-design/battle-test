# A4 — Projection `.agent/` → harnais (le P-3 en marche)
### *Un seul source, N harnais générés, détection de dérive — jamais l'inverse*

**Statut** : design (veto build). **Existant** : `.agent/` complet (roles, commands,
hooks, skills, context — README qui **annonce** `adapters/hosts/generate.ts`, non
construit) · règle P-3 écrite (« les projections ne sont jamais éditées à la main,
jamais lues en reverse ») · `bin/meta attach` (stub) · pattern CAAMP/cleo (blocs gérés
`<!-- … -->`) · `~/.jev`, `~/.pi`, `~/.herder` = **chezmoi** (L2, hors projection kit).

---

## §1 — Principes

1. **Source unique = `.agent/`** (+ `engines/book/prompts/` pour les prompts) — le kit
   est la vérité, l'harnais n'est qu'une **vue rendue**.
2. **Générer > copier > éditer** : projection = fonction **pure et déterministe**
   (`source + manifest → fichiers`), donc **rejouable** à volonté (idempotente).
3. **Détecter la main humaine** : tout fichier de projection porte une **empreinte** ;
   régénérer + comparer = dérive → **alarme doctor**, la source gagne toujours.
4. **Le texte de l'humain n'est pas perdu** : ce que l'utilisateur ajoute dans un
   fichier d'harnais vit **hors des blocs gérés** (ou dans un fichier séparé inclus) —
   le pattern CAAMP : `<!-- META-PROJ:START/END -->` marque la zone machine.
5. **Jamais de lecture reverse** : l'harness ne nourrit pas le kit (sinon deux sources).
   Un besoin d'harnais = édition de `.agent/` + regen.

## §2 — Le mécanisme

```
.agent/**  +  engines/book/prompts/**          ← SOURCE (humains + kit)
        │
        ▼
adapters/hosts/manifest.json                   ← règle de rendu par harnais
        │
        ▼
adapters/hosts/generate.py (futur : generate.ts annoncé)   ← pure, déterministe
        │
        ▼
.claude/ · .pi/ · .cursor/ · AGENTS.md …        ← PROJECTIONS (jamais à la main)
        │
        └── .agent/.projection-hashes.json      ← empreintes : nom → sha256 contenu
```

**`manifest.json`** (une entrée par harnais) :
```jsonc
{
  "claude": {
    "enabled": true,
    "maps": [
      { "src": "roles/INDEX.md",        "dst": ".claude/Roles.md",        "mode": "replace" },
      { "src": "commands/claim.md",     "dst": ".claude/commands/claim.md", "mode": "replace" },
      { "src": "hooks/pre_tool_use_guard.py", "dst": ".claude/hooks/…", "mode": "replace" }
    ],
    "managed_block": { "wrapper": "CLAUDE.md", "start": "<!-- META-PROJ:START -->", "end": "<!-- META-PROJ:END -->" },
    "hooks_format": "claude-settings"          // traduction du format de hook
  },
  "pi":   { … formats de hooks/commands différents … },
  "cursor": { … }
}
```
- **`mode: replace`** = fichier entier à nous · **`managed_block`** = zone embarquée
  dans un fichier partagé (l'humain garde son texte autour, CAAMP).
- **Traduction de formats** : nos commands markdown → syntaxe harnais (ex. hooks JSON
  Claude vs sh Pi) — c'est le **seul** endroit où vit la connaissance des harnais
  (le kit reste agnostique, P-3).

## §3 — Les 3 opérations (+1)

| Opération | Quand | Effet |
|---|---|---|
| **`meta attach [harnais]`** (le stub devient réel) | à la demande, et au `doctor --fix` | régénère tout (ou un harnais) |
| **`meta drift`** (nouveau) | `doctor` (check intégré) | régénère en mémoire + compare : **0 = vert**, drift = warning listant fichiers touchés à la main |
| **watch** (optionnel, plus tard) | changement `.agent/**` | regen automatique (debounce) |
| **bootstrap** (D3) | clone vierge + premier attach | crée les projections + empreintes |

**Résolution de dérive** : soit l'humain **replonge** son texte dans la source (le bon
sens), soit il **force** (`attach --force` = accepter que la source ait raison et
écraser) — dans les deux cas **il n'y a jamais de divergence silencieuse**.

## §4 — Frontières strictes (ce que la projection NE touche PAS)

| Cible | Propriétaire | Raison |
|---|---|---|
| `~/.jev/`, `~/.pi/`, `~/.herder/`, `~/.agents/` | **chezmoi** (L0) | dotfiles hôte = sync 3 machines, pas le kit — *frontière L0/L1* |
| `meta.toml`, `factory/`, `trace/` | kit (config/état) | pas des vues d'harnais |
| `.tsf/config.yaml` (Core 4 d'usine) | `/tsf configure` | config d'usine, pas projection d'artefacts |
| textes perso dans `CLAUDE.md` hors bloc | l'humain | règle 4 §1 (blocs gérés) |

## §5 — Détection de dérive (le test P-3)

```
doctor check projection :
  1. pour chaque cible du hash : régénérer → sha256 attendu
  2. sha256 réel ≠ attendu  → E_PRJ_004 "projection modifiée à la main"
  3. cible manquante        → E_PRJ_005 "projection absente" (attach)
  4. source manquante pour une map → E_PRJ_006 (config cassée)
  sorties : vert | liste des fichiers + fix = "meta attach <harnais> --force"
```
- **Règle inversée testée aussi** : un `.claude/commands/nouvelle.md` **non déclaré au
  manifest** = warning « édité hors source » (pour pousser vers `.agent/`).
- Empreintes stockées **après** chaque attach réussi (`.agent/` = source, donc y compris
  ce fichier de métadonnées — jamais dans la cible).

## §6 — Interactions

| Avec | Lien |
|---|---|
| Conversation Prompt / prompts | prompts projetés aussi (`engines/book/prompts/` → fichier système du harnais) — la source reste `system/` |
| Hooks JevGuard | le hook **py** est la source ; la projection écrit la **ligne d'appel** dans le format de l'harnais |
| A2 config | `adapters.hosts.active` (meta.toml) = liste des harnais à projeter |
| A3 erreurs | codes `E_PRJ_004..006` ci-dessus |
| D3 bootstrap | runbook : doctor → attach → vert |
| P-1 | génération en python stdlib (pas de build node requis) — le `generate.ts` annoncé devient `generate.py` (ou reste ts si node présent : le manifest décrit, pas l'outil) |

## §7 — DoD du design

- [ ] manifest complet : 1 entrée/harnais, maps + managed_block + formats de hooks
- [ ] opérations : attach (idempotent) · drift (doctor) · bootstrap — + codes `E_PRJ_004..006`
- [ ] empreintes dans `.agent/`, régénérable intégralement (drop cibles + attach = même état)
- [ ] blocs gérés : texte humain conservé autour (règle CAAMP)
- [ ] 4 frontières non touchées (chezmoi, config, état, `.tsf`)
- [ ] zéro lecture reverse (test : rien ne lit une cible pour produire la source)

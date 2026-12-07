# `legacy/` — Archive des sources intégrées dans `agentic-os`

Ce dossier est une **archive** des éléments qui résidaient à la racine du dépôt
et qui ont été **intégrés (fusionnés) dans le système `agentic-os/`**.

## Philosophie

Le workflow du dépôt fonctionne ainsi :

1. **Le dépôt racine reçoit des éléments bruts** (zip de builds, spécifications,
   packs, catalogues) que vous créez.
2. **Des sessions Arena** travaillent ensuite à **l'implémentation** de ces
   éléments au sein du système unifié `agentic-os/`.
3. **Une fois un élément intégré** dans `agentic-os`, sa source originale est
   **archivée dans `legacy/`** pour tracer l'origine, sans alourdir la racine.

Ainsi la racine reste un **stock d'inputs en attente d'intégration**, tandis
que `legacy/` est l'**archive des inputs déjà intégrés**.

## Structure

```
legacy/
├── README.md          ← ce fichier (rôle du dossier)
├── INTEGRATIONS.md    ← tableau de suivi des intégrations (tracker)
├── build-1/           ← sources du build 1 (intégrées dans arenas_evo / arenas)
├── build-2/           ← sources du build 2 (intégrées dans kernel / axiom)
└── build-3/           ← sources du build 3 (intégrées dans axiom / arenas)
```

## Contenu actuel

### `build-1/`
- `os-test-1.zip` — archive du build 1 (logique pure testée, 49 tests).
- `OS test 1.md` — spécifications du build 1.

Intégration cible : `agentic-os/arenas_evo/` (logique 2A/2B/2C) + `agentic-os/arenas/`.

### `build-2/`
- `os-test-2.zip` — archive du build 2 (kernel riche : Wasm réel, méta-boucle).
- `OS test 2.md` — spécifications du build 2.

Intégration cible : `agentic-os/kernel/` (cristallisation Wasm, routeur, méta).

### `build-3/`
- `os-test-3.zip` — archive du build 3 (confinement Landlock, juge signé).
- `OS test 3.md` — spécifications du build 3.

Intégration cible : `agentic-os/axiom/` (confinement, verdicts signés) + `agentic-os/arenas/`.

## Règles

- **Ne pas supprimer** les archives de `legacy/` — elles sont la trace d'origine.
- **Ne pas ajouter** d'éléments non intégrés dans `legacy/` : un élément n'y
  entre **qu'après** son intégration effective dans `agentic-os`.
- La **liste exhaustive** des éléments (intégrés + en attente) est tenue dans
  [`INTEGRATIONS.md`](./INTEGRATIONS.md) — c'est le point d'entrée des sessions.

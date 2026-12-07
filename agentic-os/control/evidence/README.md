# `control/evidence/`

Répertoire de sortie du binaire `meta-control` (`cargo run -p control --bin meta-control`).

| Fichier | Statut | Rôle |
|---|---|---|
| `meta-control-report.json` | conservé | Preuve d'exécution : checks passés, séquence d'événements, soldes |
| `meta-control-journal.jsonl` | **gitignoré** | Journal vivant de la démonstration (invariant 4 : pas d'état vivant en git) |
| `meta-control-factories.jsonl` | **gitignoré** | Journal des événements `factory.*` (registre reconstruit) |

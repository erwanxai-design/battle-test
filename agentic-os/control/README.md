# `control` — Politiques de contrôle META (Phase 3)

Implémentation des contrats du corpus [`specs/metafactory-design/`](../specs/metafactory-design/)
qui manquaient au noyau : avant ce crate, `agentic-os` savait **mesurer** (`trace/`,
`rsi/`) mais ne savait pas **borner ni gouverner**.

| Module | Design | Ce qui est livré |
|---|---|---|
| `budget` | C4 (`design_budgets.md`) | 5 comptes, précédence des 6 couches, ledger reconstruit depuis la trace, fail-closed 80/100 %, chorégraphie de dépassement exacte |
| `autonomy` | C1 (`design_autonomie.md`) | matrice **9 classes × 5 niveaux** complète, règle « pas de budget ⇒ A2 », promotions calculables, dégradations immédiates + pin humain |
| `ask` | C3 (`design_team_ask.md`) | **10 déclencheurs** en liste fermée, Ask avec options+effets, `default = stop` forcé, decision ledger + vue `decisions.md` générée, SLA/relance/digest |
| `factory` | B1 (`design_cycle_usines.md`) | 5 états, 3 interdits, registre = projection du journal, retire tombstone, check ressources résiduelles |
| `window` | C1 §4 | dates ISO sans dépendance, fenêtre glissante de 14 jours, promotion calculée sur la fenêtre |

Et côté `trace/` (D5, `design_trace.md`) :

| Ajout | Rôle |
|---|---|
| `replay::load_tolerant` | lecture **tolérante** : ligne tronquée ignorée + warning, validité d'enveloppe, dédup `idempotencyKey` |
| `replay::verify_chain_report` | rapport de chaîne qui **nomme** la première rupture (au lieu d'un booléen) |
| `replay::chain_breaks_only_cascade` | distingue une cascade de crash (récupérable) d'une altération |
| `TraceIndex::rebuild_from_file` | chemin `doctor --rebuild` : la vérité est le journal |
| `TraceJournal::from_entries` | journal reconstruit depuis des octets déjà lus |
| `envelope::days_from_civil` | conversion date → jours pour la fenêtre glissante |

## Utiliser

```rust
use control::{Account, BudgetGuard, BudgetLedger, BudgetLimits};
use trace::{TraceJournal, Actor};

let mut limits = BudgetLimits::default();
limits.task = control::Setting::new(1.00, control::ConfigLayer::KitToml);

let mut journal = TraceJournal::open("trace/journal.jsonl")?;
let ledger = BudgetLedger::from_entries(&[], limits);
let mut sink = control::JournalBudgetSink {
    journal: &mut journal,
    machine: "tour".into(),
    actor: Actor { session: "s_1".into(), role: "worker".into(), level: "A3".into() },
};
let mut guard = BudgetGuard::new(ledger, &mut sink, "tour", actor);

match guard.try_spend(Account::Task, 0.40, "T42", "s_1") {
    control::Spend::Charged { warning, .. } => { /* appel autorisé, ligne écrite */ }
    control::Spend::Refused { error } => { /* aucun appel ; chorégraphie déjà tracée */ }
}
```

## Démonstration

```bash
cargo run -p control --bin meta-control
```

Le binaire exécute les 4 politiques sur un journal réel, vérifie la séquence
exacte d'événements, rejoue le journal (D5), reconstruit le registre d'usines
et écrit une preuve JSON dans `control/evidence/meta-control-report.json`.

## Ce que ce crate ne fait pas (encore)

- **Pas de HTTP/MCP** : les routes `/v1/status`, `/v1/factories`, `/v1/jury/run`
  de `spec_api_systeme.md` sont la Phase 4.
- **Pas de SQLite** : l'index D5 est en mémoire ; le backend `trace.db` dérivé
  est la Phase 5 (le contrat de reconstruction est posé et testé).
- **Pas de pont LLM** : les coûts sont reçus en USD (l'adapter de prix est hors
  de ce crate).

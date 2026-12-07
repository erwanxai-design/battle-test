//! **C4 — Budgets & économie** (`design_budgets.md`).
//!
//! *Rien ne tourne sans plafond, rien ne dépasse en silence.*
//!
//! Le module fournit les **5 comptes**, leur **précédence de configuration**,
//! le **ledger** (les lignes de dépense sont des événements `budget.line`
//! écrits dans le journal — la vérité du solde vient du journal, jamais d'un
//! compteur volatil) et la **chorégraphie de dépassement** exacte du design :
//!
//! ```text
//! stop atomique → receipt budget_exhausted → level.change (−1)
//!   → decision.asked (top-up / stop / re-scoped) → task.blocked
//! ```
//!
//! ## Ce que le module ne fait pas
//!
//! Il ne calcule pas le prix des tokens : le catalogue de prix est un adapter
//! (`adapters/models/` dans le kit d'origine). On lui passe un `cost_usd` déjà
//! estimé (ou une estimation conservatrice). Il ne fait aucun I/O : toutes les
//! écritures passent par le trait [`BudgetSink`], implémenté par le journal
//! réel ([`JournalBudgetSink`]) ou par un double de test.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use trace::envelope::{Actor, BudgetSnapshot, EventEnvelope};
use trace::{EventKind, TraceJournal};

use crate::ids::idempotency_key;

// ---------------------------------------------------------------------------
// Comptes
// ---------------------------------------------------------------------------

/// Les 5 comptes de plafond du design (§2).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum Account {
    /// 1 tâche / ticket — obligatoire pour A3.
    Task,
    /// 1 session agent — dérivé du task restant.
    Session,
    /// Usine / jour civil.
    FactoryDay,
    /// Machine / semaine.
    MachineWeek,
    /// Plafond absolu du projet.
    Project,
}

impl Account {
    pub const ALL: [Account; 5] = [
        Account::Task,
        Account::Session,
        Account::FactoryDay,
        Account::MachineWeek,
        Account::Project,
    ];

    /// Nom canonique (préfixe de ligne de ledger).
    pub fn as_str(self) -> &'static str {
        match self {
            Account::Task => "task",
            Account::Session => "session",
            Account::FactoryDay => "factory:day",
            Account::MachineWeek => "machine:week",
            Account::Project => "project",
        }
    }

    /// Comptes parents : une dépense sur `self` consomme aussi ces comptes.
    ///
    /// Précédence du design : `task ⊂ session ⊂ factory:day ⊂ machine:week ⊂
    /// project` (un dispatch coûte à l'usine, pas seulement à la session).
    pub fn parents(self) -> &'static [Account] {
        match self {
            Account::Task => &[
                Account::Session,
                Account::FactoryDay,
                Account::MachineWeek,
                Account::Project,
            ],
            Account::Session => &[Account::FactoryDay, Account::MachineWeek, Account::Project],
            Account::FactoryDay => &[Account::MachineWeek, Account::Project],
            Account::MachineWeek => &[Account::Project],
            Account::Project => &[],
        }
    }
}

// ---------------------------------------------------------------------------
// Configuration (6 couches, A2)
// ---------------------------------------------------------------------------

/// Couche de configuration — de la plus faible (L0) à la plus forte (L5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ConfigLayer {
    /// Défauts du kit (constantes du code).
    KitDefaults,
    /// `meta.toml` du kit.
    KitToml,
    /// Machine (`~/.jev/config.toml`).
    Machine,
    /// Usine (`<usine>/meta.toml`).
    Factory,
    /// Environnement (`META_*`).
    Env,
    /// Flag CLI.
    Cli,
    /// Team Ask (top-up) — la plus forte, tracée comme événement HTL.
    TeamAsk,
}

impl ConfigLayer {
    pub fn as_str(self) -> &'static str {
        match self {
            ConfigLayer::KitDefaults => "defaults",
            ConfigLayer::KitToml => "kit",
            ConfigLayer::Machine => "machine",
            ConfigLayer::Factory => "factory",
            ConfigLayer::Env => "env",
            ConfigLayer::Cli => "cli",
            ConfigLayer::TeamAsk => "team-ask",
        }
    }
}

/// Une valeur de plafond avec sa **provenance** (le bouton « d'où ça vient ? »).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Setting {
    pub value_usd: f64,
    pub layer: ConfigLayer,
}

impl Setting {
    pub fn new(value_usd: f64, layer: ConfigLayer) -> Self {
        Setting { value_usd, layer }
    }
}

/// Plafonds résolus (une valeur + sa provenance par compte).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct BudgetLimits {
    pub task: Setting,
    pub session: Setting,
    pub factory_day: Setting,
    pub machine_week: Setting,
    pub project: Setting,
}

impl BudgetLimits {
    /// Défauts du kit. Valeurs volontairement modestes : le kit ne présume
    /// pas d'un budget utilisateur, il applique un plafond conservateur.
    pub fn kit_defaults() -> Self {
        BudgetLimits {
            task: Setting::new(2.00, ConfigLayer::KitDefaults),
            session: Setting::new(5.00, ConfigLayer::KitDefaults),
            factory_day: Setting::new(20.00, ConfigLayer::KitDefaults),
            machine_week: Setting::new(100.00, ConfigLayer::KitDefaults),
            project: Setting::new(500.00, ConfigLayer::KitDefaults),
        }
    }

    /// Plafond d'un compte.
    pub fn limit(&self, account: Account) -> &Setting {
        match account {
            Account::Task => &self.task,
            Account::Session => &self.session,
            Account::FactoryDay => &self.factory_day,
            Account::MachineWeek => &self.machine_week,
            Account::Project => &self.project,
        }
    }

    /// Applique une couche : une couche plus faible que la valeur courante ne
    /// peut pas l'écraser (précédence stricte).
    pub fn apply(&mut self, account: Account, value_usd: f64, layer: ConfigLayer) {
        let slot = match account {
            Account::Task => &mut self.task,
            Account::Session => &mut self.session,
            Account::FactoryDay => &mut self.factory_day,
            Account::MachineWeek => &mut self.machine_week,
            Account::Project => &mut self.project,
        };
        if layer >= slot.layer {
            slot.value_usd = value_usd;
            slot.layer = layer;
        }
    }

    /// Résolution complète depuis des surcharges `(compte, valeur, couche)`.
    ///
    /// Les surcharges sont appliquées dans l'ordre donné, chacune ne prenant
    /// effet que si sa couche est ≥ la couche courante.
    pub fn resolve(overrides: &[(Account, f64, ConfigLayer)]) -> Self {
        let mut limits = Self::kit_defaults();
        for (account, value, layer) in overrides {
            limits.apply(*account, *value, *layer);
        }
        limits
    }
}

impl Default for BudgetLimits {
    fn default() -> Self {
        Self::kit_defaults()
    }
}

// ---------------------------------------------------------------------------
// Lignes de ledger
// ---------------------------------------------------------------------------

/// Une ligne du ledger : tout dépenseur écrit une ligne append-only.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LedgerLine {
    pub ts: String,
    pub session: String,
    pub task: String,
    pub account: Account,
    pub model: String,
    pub tokens_in: u64,
    pub tokens_out: u64,
    pub cost_usd: f64,
    pub ms: u64,
}

impl LedgerLine {
    /// Ligne minimale (les champs de model/tokens sont facultatifs dans le kit).
    pub fn new(session: &str, task: &str, account: Account, cost_usd: f64) -> Self {
        LedgerLine {
            ts: trace::envelope::now_iso(),
            session: session.into(),
            task: task.into(),
            account,
            model: String::new(),
            tokens_in: 0,
            tokens_out: 0,
            cost_usd,
            ms: 0,
        }
    }

    /// Payload JSON de l'événement `budget.line`.
    pub fn payload(&self) -> serde_json::Value {
        serde_json::json!({
            "account": self.account.as_str(),
            "session": self.session,
            "task": self.task,
            "model": self.model,
            "tokens_in": self.tokens_in,
            "tokens_out": self.tokens_out,
            "cost_usd": self.cost_usd,
            "ms": self.ms,
        })
    }
}

// ---------------------------------------------------------------------------
// Journal du budget (lecture depuis la trace)
// ---------------------------------------------------------------------------

/// Vue du ledger : dépensé et plafond par compte.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct BudgetLedger {
    pub spent: BTreeMap<Account, f64>,
    pub limits: BudgetLimits,
}

impl BudgetLedger {
    /// Construit la vue depuis les enveloppes du journal.
    ///
    /// Source unique du solde : les événements `budget.line` de la trace
    /// (design §3 : « la vérité = le journal »).
    pub fn from_entries(entries: &[EventEnvelope], limits: BudgetLimits) -> Self {
        let mut spent: BTreeMap<Account, f64> = BTreeMap::new();
        for env in entries {
            if env.event != EventKind::BudgetLine.as_str() {
                continue;
            }
            let account = env
                .payload
                .get("account")
                .and_then(|v| v.as_str())
                .and_then(account_from_str);
            let cost = env
                .payload
                .get("cost_usd")
                .and_then(|v| v.as_f64())
                .unwrap_or(0.0);
            if let Some(account) = account {
                *spent.entry(account).or_insert(0.0) += cost;
            }
        }
        BudgetLedger { spent, limits }
    }

    /// Dépensé sur un compte.
    pub fn spent_on(&self, account: Account) -> f64 {
        self.spent.get(&account).copied().unwrap_or(0.0)
    }

    /// Pourcentage consommé (0.0 .. ∞), calculé sur le compte le **plus
    /// contraint** parmi le compte visé et ses parents. `None` si un plafond
    /// est nul (compte fermé).
    pub fn used_pct(&self, account: Account) -> Option<f64> {
        let mut worst: Option<f64> = None;
        for acc in std::iter::once(account).chain(account.parents().iter().copied()) {
            let limit = self.limits.limit(acc).value_usd;
            if limit <= 0.0 {
                return None; // plafond nul = refus pur et simple
            }
            let pct = self.spent_on(acc) / limit * 100.0;
            worst = Some(worst.map_or(pct, |w| w.max(pct)));
        }
        worst
    }

    /// Vérifie un appel **avant** qu'il n'ait lieu (fail-closed).
    ///
    /// - ≥ 100 % sur le compte le plus contraint → `Stop` (aucun appel) ;
    /// - ≥ 80 % → `Warn` (lamp visible, l'appel est autorisé) ;
    /// - sinon → `Proceed`.
    pub fn check(&self, account: Account, cost_usd: f64) -> BudgetCheck {
        let used = match self.used_pct(account) {
            Some(pct) => pct,
            None => return BudgetCheck::Stop { used_pct: 100.0, expected_pct: 100.0 },
        };
        // Le coût de l'appel projeté doit lui aussi rester sous 100 %.
        let projected = self.projected_pct(account, cost_usd).unwrap_or(100.0);
        if used >= 100.0 || projected >= 100.0 {
            BudgetCheck::Stop { used_pct: used.max(projected), expected_pct: projected }
        } else if used >= 80.0 {
            BudgetCheck::Warn { used_pct: used, expected_pct: projected }
        } else {
            BudgetCheck::Proceed { used_pct: used, expected_pct: projected }
        }
    }

    /// Pourcentage après ajout d'un coût (par compte et parents).
    fn projected_pct(&self, account: Account, cost_usd: f64) -> Option<f64> {
        let mut worst: Option<f64> = None;
        for acc in std::iter::once(account).chain(account.parents().iter().copied()) {
            let limit = self.limits.limit(acc).value_usd;
            if limit <= 0.0 {
                return None;
            }
            let pct = (self.spent_on(acc) + cost_usd) / limit * 100.0;
            worst = Some(worst.map_or(pct, |w| w.max(pct)));
        }
        worst
    }

    /// Un compte (ou un parent) a-t-il un plafond nul ?
    ///
    /// Un plafond nul ferme le compte : refus pur et simple, sans chorégraphie
    /// (il n'y a rien à « dépasser », l'accès n'est pas ouvert).
    pub fn is_closed(&self, account: Account) -> bool {
        std::iter::once(account)
            .chain(account.parents().iter().copied())
            .any(|acc| self.limits.limit(acc).value_usd <= 0.0)
    }

    /// Enregistre une ligne en mémoire (miroir du journal) — utilisé par la
    /// chorégraphie quand l'écriture réelle est faite par un sink.
    pub fn push(&mut self, line: &LedgerLine) {
        *self.spent.entry(line.account).or_insert(0.0) += line.cost_usd;
    }
}

fn account_from_str(s: &str) -> Option<Account> {
    Account::ALL.iter().copied().find(|a| a.as_str() == s)
}

/// Verdict d'une vérification pré-appel.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum BudgetCheck {
    /// Sous 80 % : appel autorisé.
    Proceed { used_pct: f64, expected_pct: f64 },
    /// À 80 % ou plus : appel autorisé, lamp allumée.
    Warn { used_pct: f64, expected_pct: f64 },
    /// À 100 % (ou projeté ≥ 100 %) : **pas d'appel**.
    Stop { used_pct: f64, expected_pct: f64 },
}

impl BudgetCheck {
    pub fn allows(&self) -> bool {
        !matches!(self, BudgetCheck::Stop { .. })
    }

    /// Message pour la status_line : `None` sauf au seuil de 80 % (`Warn`).
    pub fn warning(&self) -> Option<String> {
        match self {
            BudgetCheck::Warn { used_pct, expected_pct } => Some(format!(
                "budget: {used_pct:.0}% consommé, {expected_pct:.0}% projeté (seuil 80 % atteint)"
            )),
            _ => None,
        }
    }
}

// ---------------------------------------------------------------------------
// Sink d'écriture (journal réel ou double de test)
// ---------------------------------------------------------------------------

/// Destination des événements émis par la politique.
///
/// Le journal réel est implémenté ci-dessous ; les tests utilisent
/// [`MemorySink`] pour vérifier la **séquence exacte** d'événements.
pub trait BudgetSink {
    /// Écrit une enveloppe, renvoie `false` si dédupliquée (retry).
    fn record(
        &mut self,
        event: &str,
        payload: serde_json::Value,
        idempotency: &str,
        budget: BudgetSnapshot,
    ) -> std::io::Result<bool>;
}

/// Journal JSONL réel.
pub struct JournalBudgetSink<'a> {
    pub journal: &'a mut TraceJournal,
    pub machine: String,
    pub actor: Actor,
}

impl<'a> BudgetSink for JournalBudgetSink<'a> {
    fn record(
        &mut self,
        event: &str,
        payload: serde_json::Value,
        idempotency: &str,
        budget: BudgetSnapshot,
    ) -> std::io::Result<bool> {
        let written = self
            .journal
            .record(&self.machine, &self.actor, event, payload, idempotency, budget)?;
        Ok(written.is_some())
    }
}

/// Sink mémoire : liste les événements émis (ordre significatif).
#[derive(Debug, Default)]
pub struct MemorySink {
    pub events: Vec<(String, serde_json::Value)>,
}

impl BudgetSink for MemorySink {
    fn record(
        &mut self,
        event: &str,
        payload: serde_json::Value,
        _idempotency: &str,
        _budget: BudgetSnapshot,
    ) -> std::io::Result<bool> {
        self.events.push((event.to_string(), payload));
        Ok(true)
    }
}

// ---------------------------------------------------------------------------
// Le gardien : `BudgetGuard`
// ---------------------------------------------------------------------------

/// Erreur du gardien de budget.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BudgetError {
    /// Écriture du ledger impossible → l'appel n'a pas lieu (fail-closed).
    LedgerWriteFailed(String),
    /// Le plafond est atteint : la chorégraphie de dépassement a été écrite,
    /// l'appel est refusé.
    Exhausted { account: Account },
    /// Plafond nul / compte fermé.
    Closed { account: Account },
}

impl std::fmt::Display for BudgetError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            BudgetError::LedgerWriteFailed(e) => write!(f, "LEDGER_WRITE_FAILED: {e}"),
            BudgetError::Exhausted { account } => write!(f, "BUDGET_EXHAUSTED: {}", account.as_str()),
            BudgetError::Closed { account } => write!(f, "BUDGET_CLOSED: {}", account.as_str()),
        }
    }
}

impl std::error::Error for BudgetError {}

/// Résultat d'un appel autorisé.
#[derive(Debug, Clone, PartialEq)]
pub enum Spend {
    /// Appel effectué et ligne de ledger écrite.
    Charged { line: LedgerLine, warning: Option<String> },
    /// Écriture ledger impossible → **aucun appel**, fail-closed.
    Refused { error: BudgetError },
}

/// Gardien de budget : vérification pré-appel + écriture ledger.
///
/// Ordre imposé par le design §4 : `solde → si 100 % stop → appel → ligne`.
/// L'écriture de la ligne précède l'effet visible : si elle échoue, l'appel
/// n'a pas lieu (« jamais de dépense non tracée »).
pub struct BudgetGuard<'a, S: BudgetSink> {
    pub ledger: BudgetLedger,
    pub sink: &'a mut S,
    pub machine: String,
    pub actor: Actor,
    /// Compteur de lignes pour rendre les clés d'idempotence uniques.
    line_seq: u64,
}

impl<'a, S: BudgetSink> BudgetGuard<'a, S> {
    pub fn new(ledger: BudgetLedger, sink: &'a mut S, machine: &str, actor: Actor) -> Self {
        BudgetGuard {
            ledger,
            sink,
            machine: machine.into(),
            actor,
            line_seq: 0,
        }
    }

    /// Snapshot d'enveloppe cohérent avec le ledger (pour les documents).
    fn snapshot(&self, account: Account) -> BudgetSnapshot {
        let used = self.ledger.used_pct(account).unwrap_or(100.0);
        let remaining = (100.0 - used).clamp(0.0, 100.0).round() as u8;
        BudgetSnapshot {
            task_spent_usd: self.ledger.spent_on(Account::Task),
            remaining_pct: remaining,
        }
    }

    /// Tente un appel : vérifie le solde, écrit le ledger **avant** l'effet.
    ///
    /// Retourne `Spend::Charged` si l'appel est autorisé et tracé,
    /// `Spend::Refused` sinon (et dans ce cas, rien n'a été exécuté).
    pub fn try_spend(
        &mut self,
        account: Account,
        cost_usd: f64,
        task: &str,
        session: &str,
    ) -> Spend {
        if self.ledger.is_closed(account) {
            return Spend::Refused { error: BudgetError::Closed { account } };
        }
        let check = self.ledger.check(account, cost_usd);
        let warning = match check {
            BudgetCheck::Stop { used_pct, .. } => {
                self.choreograph_exhaustion(account, used_pct, task, session);
                return Spend::Refused { error: BudgetError::Exhausted { account } };
            }
            BudgetCheck::Warn { .. } => check.warning(),
            BudgetCheck::Proceed { .. } => None,
        };

        let mut line = LedgerLine::new(session, task, account, cost_usd);
        self.line_seq += 1;
        let key = idempotency_key(&format!(
            "budget.line/{machine}/{session}/{task}/{seq}",
            machine = self.machine,
            session = session,
            task = task,
            seq = self.line_seq
        ));
        let snapshot = self.snapshot(account);
        match self.sink.record(EventKind::BudgetLine.as_str(), line.payload(), &key, snapshot) {
            Ok(_written) => {
                self.ledger.push(&line);
                // `ts` est renseigné à la création ; on le rafraîchit pour la ligne retournée.
                line.ts = trace::envelope::now_iso();
                Spend::Charged { line, warning }
            }
            Err(e) => Spend::Refused { error: BudgetError::LedgerWriteFailed(e.to_string()) },
        }
    }

    /// Chorégraphie exacte de dépassement (design §6).
    ///
    /// 1. `budget.exhausted` (receipt) — 2. `level.change` (−1, plancher A2) —
    /// 3. `decision.asked` (top-up / stop / re-scoped) — 4. `task.blocked`.
    ///
    /// Idempotente : réémettre pour la même tâche ne crée pas de doublon
    /// d'événements (mêmes clés d'idempotence).
    pub fn choreograph_exhaustion(
        &mut self,
        account: Account,
        used_pct: f64,
        task: &str,
        session: &str,
    ) {
        let scope = format!("{}/{task}", account.as_str());
        let snapshot = self.snapshot(account);

        let exhausted = serde_json::json!({
            "account": account.as_str(),
            "threshold": 100,
            "spent_usd": self.ledger.spent_on(account),
            "limit_usd": self.ledger.limits.limit(account).value_usd,
            "used_pct": used_pct,
            "task": task,
            "session": session,
            "request": "top-up",
        });
        let _ = self.sink.record(
            "budget.exhausted",
            exhausted.clone(),
            &idempotency_key(&format!("budget.exhausted/{scope}")),
            snapshot.clone(),
        );

        // −1 niveau, plancher A2 (design C4 §6 + C1 : un A2 reste A2, tâche stop).
        let level = serde_json::json!({
            "session": session,
            "from": "A3",
            "to": "A2",
            "floor": "A2",
            "reason": "budget.exhausted",
            "task": task,
        });
        let _ = self.sink.record(
            EventKind::LevelChange.as_str(),
            level,
            &idempotency_key(&format!("level.change/{scope}")),
            snapshot.clone(),
        );

        let ask = serde_json::json!({
            "trigger": crate::ask::AskTrigger::BudgetExhausted.as_str(),
            "task": task,
            "session": session,
            "account": account.as_str(),
            "options": ["top-up", "stop", "re-scoped"],
            "default": "stop",
        });
        let _ = self.sink.record(
            EventKind::DecisionAsked.as_str(),
            ask,
            &idempotency_key(&format!("decision.asked/{scope}")),
            snapshot.clone(),
        );

        let blocked = serde_json::json!({
            "task": task,
            "reason": "budget_exhausted",
            // « blocked, pas failed — ce n'est pas un échec d'agent » (§6).
            "from": "claimed",
            "to": "blocked",
        });
        let _ = self.sink.record(
            EventKind::TaskFailed.as_str(),
            blocked,
            &idempotency_key(&format!("task.blocked/{scope}")),
            snapshot,
        );
    }
}

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::Actor;

    fn actor() -> Actor {
        Actor { session: "s_1".into(), role: "worker".into(), level: "A3".into() }
    }

    fn limits(task: f64) -> BudgetLimits {
        let mut l = BudgetLimits::kit_defaults();
        l.task = Setting::new(task, ConfigLayer::KitToml);
        l
    }

    fn guard<'a>(sink: &'a mut MemorySink) -> BudgetGuard<'a, MemorySink> {
        let ledger = BudgetLedger::from_entries(&[], limits(1.0));
        BudgetGuard::new(ledger, sink, "tour", actor())
    }

    #[test]
    fn cinq_comptes_et_parents() {
        assert_eq!(Account::ALL.len(), 5);
        assert_eq!(Account::Task.parents().len(), 4);
        assert!(Account::Project.parents().is_empty());
        assert!(Account::Task.parents().contains(&Account::Project));
    }

    #[test]
    fn precedence_stricte_des_couches() {
        // Une couche plus faible n'écrase pas une plus forte.
        let mut l = BudgetLimits::kit_defaults();
        l.apply(Account::Task, 9.0, ConfigLayer::Cli);
        l.apply(Account::Task, 1.0, ConfigLayer::Env); // ignorée
        assert_eq!(l.task.value_usd, 9.0);
        assert_eq!(l.task.layer, ConfigLayer::Cli);
        l.apply(Account::Task, 12.0, ConfigLayer::TeamAsk); // top-up, plus fort
        assert_eq!(l.task.value_usd, 12.0);
        assert_eq!(l.task.layer, ConfigLayer::TeamAsk);
    }

    #[test]
    fn resolution_avec_provenance() {
        let l = BudgetLimits::resolve(&[
            (Account::Task, 3.0, ConfigLayer::Factory),
            (Account::Task, 2.0, ConfigLayer::Machine), // plus faible → ignoré
        ]);
        assert_eq!(l.task.value_usd, 3.0);
        assert_eq!(l.task.layer, ConfigLayer::Factory);
    }

    #[test]
    fn sous_80_proceed() {
        let l = limits(10.0);
        let ledger = BudgetLedger::from_entries(&[], l);
        assert!(matches!(ledger.check(Account::Task, 1.0), BudgetCheck::Proceed { .. }));
    }

    #[test]
    fn a_80_warn_mais_autorise() {
        let mut ledger = BudgetLedger::from_entries(&[], limits(10.0));
        ledger.push(&LedgerLine::new("s", "t", Account::Task, 8.0));
        match ledger.check(Account::Task, 0.5) {
            BudgetCheck::Warn { used_pct, .. } => assert!((used_pct - 80.0).abs() < 1e-9),
            v => panic!("attendu Warn, obtenu {v:?}"),
        }
        assert!(ledger.check(Account::Task, 0.5).allows());
    }

    #[test]
    fn a_100_stop() {
        let mut ledger = BudgetLedger::from_entries(&[], limits(10.0));
        ledger.push(&LedgerLine::new("s", "t", Account::Task, 10.0));
        assert!(matches!(ledger.check(Account::Task, 0.1), BudgetCheck::Stop { .. }));
        assert!(!ledger.check(Account::Task, 0.1).allows());
    }

    #[test]
    fn cout_projete_au_dela_du_plafond_stop() {
        let mut ledger = BudgetLedger::from_entries(&[], limits(10.0));
        ledger.push(&LedgerLine::new("s", "t", Account::Task, 9.5));
        // 9.5 + 1.0 > 10 → stop malgré un utilisé < 100 %.
        assert!(matches!(ledger.check(Account::Task, 1.0), BudgetCheck::Stop { .. }));
    }

    #[test]
    fn compte_ferme_refus_sans_choregraphie() {
        let mut l = limits(1.0);
        l.session = Setting::new(0.0, ConfigLayer::KitToml);
        let mut sink = MemorySink::default();
        {
            let ledger = BudgetLedger::from_entries(&[], l);
            let mut g = BudgetGuard::new(ledger, &mut sink, "tour", actor());
            assert!(matches!(
                g.try_spend(Account::Task, 0.1, "T1", "s_1"),
                Spend::Refused { error: BudgetError::Closed { .. } }
            ));
        }
        assert!(sink.events.is_empty());
    }

    #[test]
    fn plafond_nul_compte_ferme() {
        let mut l = limits(0.0);
        l.task = Setting::new(0.0, ConfigLayer::KitToml);
        let ledger = BudgetLedger::from_entries(&[], l);
        assert!(!ledger.check(Account::Task, 0.0).allows());
    }

    #[test]
    fn depense_tracee_ecrit_budget_line() {
        let mut sink = MemorySink::default();
        {
            let mut g = guard(&mut sink);
            let spend = g.try_spend(Account::Task, 0.10, "T1", "s_1");
            assert!(matches!(spend, Spend::Charged { .. }));
            // Le ledger en mémoire reflète l'écriture.
            assert!((g.ledger.spent_on(Account::Task) - 0.10).abs() < 1e-9);
        }
        // Le sink n'est plus emprunté : on peut lire ce qui a été écrit.
        assert_eq!(sink.events.len(), 1);
        assert_eq!(sink.events[0].0, "budget.line");
        assert_eq!(sink.events[0].1["task"], "T1");
    }

    #[test]
    fn depassement_ecrit_la_choregraphie_exacte() {
        let mut sink = MemorySink::default();
        {
            let ledger = BudgetLedger::from_entries(&[], limits(1.0));
            let mut g = BudgetGuard::new(ledger, &mut sink, "tour", actor());
            assert!(matches!(g.try_spend(Account::Task, 0.9, "T1", "s_1"), Spend::Charged { .. }));
            let refused = g.try_spend(Account::Task, 0.5, "T1", "s_1");
            assert!(matches!(refused, Spend::Refused { error: BudgetError::Exhausted { .. } }));
        }
        let kinds: Vec<&str> = sink.events.iter().map(|(k, _)| k.as_str()).collect();
        assert_eq!(
            kinds,
            vec![
                "budget.line",
                "budget.exhausted",
                "level.change",
                "decision.asked",
                "task.failed"
            ]
        );
        let ask = &sink.events[3].1;
        assert_eq!(ask["default"], "stop");
        assert_eq!(ask["options"][0], "top-up");
        let blocked = &sink.events[4].1;
        assert_eq!(blocked["to"], "blocked");
    }

    #[test]
    fn ledger_survit_au_rechargement_depuis_le_journal() {
        // La vérité du solde vient du journal : on rejoue les événements émis.
        let envelopes = {
            let path = std::env::temp_dir().join("control_budget_reload.jsonl");
            let _ = std::fs::remove_file(&path);
            let mut journal = TraceJournal::open(&path).unwrap();
            let mut j_sink = JournalBudgetSink { journal: &mut journal, machine: "tour".into(), actor: actor() };
            let ledger = BudgetLedger::from_entries(&[], limits(5.0));
            let mut g = BudgetGuard::new(ledger, &mut j_sink, "tour", actor());
            let _ = g.try_spend(Account::Task, 0.4, "T1", "s_1");
            let _ = g.try_spend(Account::Task, 0.6, "T1", "s_1");
            j_sink.journal.entries().to_vec()
        };
        let replayed = BudgetLedger::from_entries(&envelopes, limits(5.0));
        assert!((replayed.spent_on(Account::Task) - 1.0).abs() < 1e-9);
    }

    #[test]
    fn choregraphie_idempotente_sur_rejeu() {
        // Rejouer la chorégraphie (même tâche) ne duplique pas les événements :
        // les clés d'idempotence sont déterministes, le journal déduplique.
        let path = std::env::temp_dir().join("control_budget_choreo_idem.jsonl");
        let _ = std::fs::remove_file(&path);
        let mut journal = trace::TraceJournal::open(&path).unwrap();
        {
            let mut sink = JournalBudgetSink { journal: &mut journal, machine: "tour".into(), actor: actor() };
            let ledger = BudgetLedger::from_entries(&[], limits(1.0));
            let mut g = BudgetGuard::new(ledger, &mut sink, "tour", actor());
            let _ = g.try_spend(Account::Task, 0.9, "T1", "s_1");
            // Deux tentatives au-delà du plafond : la chorégraphie n'est écrite qu'une fois.
            assert!(matches!(g.try_spend(Account::Task, 0.5, "T1", "s_1"), Spend::Refused { .. }));
            assert!(matches!(g.try_spend(Account::Task, 0.5, "T1", "s_1"), Spend::Refused { .. }));
        }
        let events: Vec<&str> = journal.entries().iter().map(|e| e.event.as_str()).collect();
        assert_eq!(
            events,
            vec!["budget.line", "budget.exhausted", "level.change", "decision.asked", "task.failed"]
        );
    }

    #[test]
    fn fail_closed_si_ecriture_refusee() {
        struct FailingSink;
        impl BudgetSink for FailingSink {
            fn record(&mut self, _e: &str, _p: serde_json::Value, _i: &str, _b: BudgetSnapshot) -> std::io::Result<bool> {
                Err(std::io::Error::other("disque plein"))
            }
        }
        let mut sink = FailingSink;
        let ledger = BudgetLedger::from_entries(&[], limits(100.0));
        let mut g = BudgetGuard::new(ledger, &mut sink, "tour", actor());
        match g.try_spend(Account::Task, 1.0, "T1", "s_1") {
            Spend::Refused { error: BudgetError::LedgerWriteFailed(_) } => {}
            v => panic!("attendu LedgerWriteFailed, obtenu {v:?}"),
        }
        // Aucune dépense n'est comptée (pas d'appel sans trace).
        assert_eq!(g.ledger.spent_on(Account::Task), 0.0);
    }
}

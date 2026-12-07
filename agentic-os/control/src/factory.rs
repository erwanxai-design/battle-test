//! **B1 — Cycle de vie des usines** (`design_cycle_usines.md`).
//!
//! *4 modèles vierges + une flotte vivante : états, transitions, ce qui persiste.*
//!
//! 5 états, 3 interdits explicites :
//! - **pas de DELETE dur** — une usine finit en `RETIRED` (tombstone, dossier
//!   archivé, ports libérés) ;
//! - **pas de retour RETIRED→RUNNING** — on re-mint une usine neuve ;
//! - **pas de RUNNING sans `configure` + owner** — sinon usine vide en prod.
//!
//! Le registre est une **projection** du journal (`factory.*`) : on le
//! reconstruit, on ne l'édite jamais à la main.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use trace::EventEnvelope;

// ---------------------------------------------------------------------------
// États
// ---------------------------------------------------------------------------

/// Les 5 états d'une usine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FactoryState {
    Minted,
    Running,
    Paused,
    Retired,
    Failed,
}

impl FactoryState {
    pub const ALL: [FactoryState; 5] =
        [FactoryState::Minted, FactoryState::Running, FactoryState::Paused, FactoryState::Retired, FactoryState::Failed];

    pub fn as_str(self) -> &'static str {
        match self {
            FactoryState::Minted => "MINTED",
            FactoryState::Running => "RUNNING",
            FactoryState::Paused => "PAUSED",
            FactoryState::Retired => "RETIRED",
            FactoryState::Failed => "FAILED",
        }
    }

    pub fn parse(s: &str) -> Option<FactoryState> {
        FactoryState::ALL.iter().copied().find(|st| st.as_str() == s)
    }

    /// États terminaux (aucune transition sortante sauf retire/re-mint).
    pub fn is_terminal(self) -> bool {
        matches!(self, FactoryState::Retired)
    }
}

/// Les gabarits TSF (canon : 4 niveaux, jamais fusionnés).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Template {
    Tsf1,
    Tsf2,
    Tsf3,
    Tsf4,
}

impl Template {
    pub fn as_str(self) -> &'static str {
        match self {
            Template::Tsf1 => "TSF1",
            Template::Tsf2 => "TSF2",
            Template::Tsf3 => "TSF3",
            Template::Tsf4 => "TSF4",
        }
    }
}

/// Configuration d'une usine (champs persistés du registre).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FactoryConfig {
    pub template: Template,
    pub template_version: String,
    pub owner_agent: String,
    /// Plafond d'autonomie (C1) — initialement A2, élevé uniquement par HTL.
    pub autonomy_ceiling: String,
    pub budget_account: String,
    pub ports: BTreeMap<String, u16>,
}

impl FactoryConfig {
    pub fn new(template: Template, owner_agent: &str) -> Self {
        FactoryConfig {
            template,
            template_version: "1".into(),
            owner_agent: owner_agent.into(),
            autonomy_ceiling: "A2".into(),
            budget_account: String::new(),
            ports: BTreeMap::new(),
        }
    }
}

/// Une entrée du registre (vue Read, reconstruite depuis la trace).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Factory {
    pub id: String,
    pub state: FactoryState,
    pub config: Option<FactoryConfig>,
    pub machine: String,
    pub created: String,
    pub state_since: String,
    /// Motif du dernier incident / pause (facultatif).
    pub reason: Option<String>,
}

// ---------------------------------------------------------------------------
// Événements ↔ transitions
// ---------------------------------------------------------------------------

/// Une transition acceptée.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transition {
    pub from: FactoryState,
    pub to: FactoryState,
    pub event: &'static str,
}

/// Erreur de transition (interdit du design §1).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransitionError {
    /// RETIRED est terminal : on re-mint une usine neuve.
    RetiredIsTerminal { id: String },
    /// MINTED→RUNNING sans `configure` (usine vide en production).
    ConfigureRequired { id: String },
    /// Une usine sans owner ne passe pas RUNNING (gate `/tsf configure`).
    OwnerRequired { id: String },
    /// Retire d'une usine déjà retirée.
    AlreadyRetired { id: String },
    /// Re-mint d'un identifiant existant : mint = nouvel id.
    IdExists { id: String },
    /// L'usine n'existe pas dans le registre.
    Unknown { id: String },
}

impl std::fmt::Display for TransitionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            TransitionError::RetiredIsTerminal { id } => write!(f, "FACTORY_RETIRED_IS_TERMINAL: {id}"),
            TransitionError::ConfigureRequired { id } => write!(f, "FACTORY_CONFIGURE_REQUIRED: {id}"),
            TransitionError::OwnerRequired { id } => write!(f, "FACTORY_OWNER_REQUIRED: {id}"),
            TransitionError::AlreadyRetired { id } => write!(f, "FACTORY_ALREADY_RETIRED: {id}"),
            TransitionError::IdExists { id } => write!(f, "FACTORY_ID_EXISTS: {id}"),
            TransitionError::Unknown { id } => write!(f, "FACTORY_UNKNOWN: {id}"),
        }
    }
}

impl std::error::Error for TransitionError {}

/// Le registre reconstruit — projection du journal.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct FactoryRegistry {
    pub factories: BTreeMap<String, Factory>,
}

impl FactoryRegistry {
    /// Reconstruit le registre depuis les enveloppes (`factory.*`).
    ///
    /// La trace est la vérité ; le registre peut être jeté et régénéré.
    pub fn from_entries(entries: &[EventEnvelope]) -> Self {
        let mut reg = FactoryRegistry::default();
        for env in entries {
            if !env.event.starts_with("factory.") {
                continue;
            }
            let id = env
                .payload
                .get("factory")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            if id.is_empty() {
                continue;
            }
            match env.event.as_str() {
                "factory.minted" => {
                    let template = env
                        .payload
                        .get("template")
                        .and_then(|v| v.as_str())
                        .and_then(Template::parse)
                        .unwrap_or(Template::Tsf2);
                    let owner = env
                        .payload
                        .get("owner_agent")
                        .and_then(|v| v.as_str())
                        .unwrap_or("");
                    let machine = env.machine.clone();
                    let mut config = FactoryConfig::new(template, owner);
                    if let Some(version) = env.payload.get("template_version").and_then(|v| v.as_str()) {
                        config.template_version = version.into();
                    }
                    enter(&mut reg, id, FactoryState::Minted, Some(config), machine, env.ts.clone());
                }
                "factory.configured" | "factory.specialized" => {
                    if let Some(f) = reg.factories.get_mut(&id) {
                        if let Some(cfg) = f.config.as_mut() {
                            if let Some(owner) = env.payload.get("owner_agent").and_then(|v| v.as_str()) {
                                cfg.owner_agent = owner.into();
                            }
                            if let Some(ceiling) = env.payload.get("autonomy_ceiling").and_then(|v| v.as_str()) {
                                cfg.autonomy_ceiling = ceiling.into();
                            }
                            if let Some(account) = env.payload.get("budget_account").and_then(|v| v.as_str()) {
                                cfg.budget_account = account.into();
                            }
                        }
                    }
                }
                "factory.started" | "factory.resumed" => {
                    set_state(&mut reg, &id, FactoryState::Running, env.ts.clone(), None);
                }
                "factory.paused" => {
                    let reason = env.payload.get("reason").and_then(|v| v.as_str()).map(String::from);
                    set_state(&mut reg, &id, FactoryState::Paused, env.ts.clone(), reason);
                }
                "factory.failed" => {
                    let reason = env.payload.get("reason").and_then(|v| v.as_str()).map(String::from);
                    set_state(&mut reg, &id, FactoryState::Failed, env.ts.clone(), reason);
                }
                "factory.retired" => {
                    set_state(&mut reg, &id, FactoryState::Retired, env.ts.clone(), None);
                    if let Some(f) = reg.factories.get_mut(&id) {
                        // Tombstone : ports libérés (le registre garde la trace).
                        if let Some(cfg) = f.config.as_mut() {
                            cfg.ports.clear();
                            cfg.budget_account.clear();
                        }
                    }
                }
                _ => {}
            }
        }
        reg
    }

    /// L'usine existe-t-elle ?
    pub fn get(&self, id: &str) -> Option<&Factory> {
        self.factories.get(id)
    }

    /// Mint : nouvel identifiant obligatoire, état MINTED, aucun port `started`.
    pub fn mint(
        &mut self,
        id: &str,
        template: Template,
        owner_agent: &str,
        machine: &str,
    ) -> Result<Transition, TransitionError> {
        if self.factories.contains_key(id) {
            return Err(TransitionError::IdExists { id: id.into() });
        }
        let now = trace::envelope::now_iso();
        self.factories.insert(
            id.into(),
            Factory {
                id: id.into(),
                state: FactoryState::Minted,
                config: Some(FactoryConfig::new(template, owner_agent)),
                machine: machine.into(),
                created: now.clone(),
                state_since: now,
                reason: None,
            },
        );
        Ok(Transition { from: FactoryState::Minted, to: FactoryState::Minted, event: "factory.minted" })
    }

    /// Configure : owner obligatoire ; une usine `MINTED` peut alors `start`.
    pub fn configure(&mut self, id: &str, owner_agent: &str) -> Result<(), TransitionError> {
        let f = self
            .factories
            .get_mut(id)
            .ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state.is_terminal() {
            return Err(TransitionError::RetiredIsTerminal { id: id.into() });
        }
        if owner_agent.trim().is_empty() {
            return Err(TransitionError::OwnerRequired { id: id.into() });
        }
        if let Some(cfg) = f.config.as_mut() {
            cfg.owner_agent = owner_agent.into();
            cfg.budget_account = format!("factory:day/{id}");
        }
        Ok(())
    }

    /// Start : MINTED→RUNNING **interdit** sans configure + owner.
    pub fn start(&mut self, id: &str) -> Result<Transition, TransitionError> {
        let f = self
            .factories
            .get(id)
            .ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state.is_terminal() {
            return Err(TransitionError::RetiredIsTerminal { id: id.into() });
        }
        let cfg = f.config.as_ref().ok_or_else(|| TransitionError::ConfigureRequired { id: id.into() })?;
        // « MINTED→RUNNING ne saute jamais configure » : owner requis.
        if cfg.owner_agent.trim().is_empty() {
            return Err(TransitionError::ConfigureRequired { id: id.into() });
        }
        if f.state == FactoryState::Minted && cfg.budget_account.is_empty() {
            return Err(TransitionError::ConfigureRequired { id: id.into() });
        }
        let from = f.state;
        set_state(self, id, FactoryState::Running, trace::envelope::now_iso(), None);
        Ok(Transition { from, to: FactoryState::Running, event: "factory.started" })
    }

    /// Pause : RUNNING→PAUSED (owner, ou auto-pause budget 100 %).
    pub fn pause(&mut self, id: &str, reason: &str) -> Result<Transition, TransitionError> {
        let f = self.get(id).ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state.is_terminal() {
            return Err(TransitionError::RetiredIsTerminal { id: id.into() });
        }
        let from = f.state;
        set_state(self, id, FactoryState::Paused, trace::envelope::now_iso(), Some(reason.into()));
        Ok(Transition { from, to: FactoryState::Paused, event: "factory.paused" })
    }

    /// Resume : PAUSED→RUNNING.
    pub fn resume(&mut self, id: &str) -> Result<Transition, TransitionError> {
        let f = self.get(id).ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state.is_terminal() {
            return Err(TransitionError::RetiredIsTerminal { id: id.into() });
        }
        let from = f.state;
        set_state(self, id, FactoryState::Running, trace::envelope::now_iso(), None);
        Ok(Transition { from, to: FactoryState::Running, event: "factory.resumed" })
    }

    /// Retire : **toujours HTL**, tombstone, ports libérés, jamais de rm.
    pub fn retire(&mut self, id: &str) -> Result<Transition, TransitionError> {
        let f = self.get(id).ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state.is_terminal() {
            return Err(TransitionError::AlreadyRetired { id: id.into() });
        }
        let from = f.state;
        set_state(self, id, FactoryState::Retired, trace::envelope::now_iso(), None);
        if let Some(f) = self.factories.get_mut(id) {
            if let Some(cfg) = f.config.as_mut() {
                // Règle « une ressource non libérée à RETIRED = bug de retire » :
                // les ports et le compte budget sont rendus (le registre garde
                // la ligne d'archive, jamais un DELETE).
                cfg.ports.clear();
                cfg.budget_account.clear();
            }
        }
        Ok(Transition { from, to: FactoryState::Retired, event: "factory.retired" })
    }

    /// Une usine `RETIRED` ne revient **jamais** à RUNNING.
    pub fn resurrect(&mut self, id: &str) -> Result<Transition, TransitionError> {
        let f = self.get(id).ok_or_else(|| TransitionError::Unknown { id: id.into() })?;
        if f.state == FactoryState::Retired {
            return Err(TransitionError::RetiredIsTerminal { id: id.into() });
        }
        self.resume(id)
    }

    /// Usines en cours (non terminales).
    pub fn active(&self) -> impl Iterator<Item = &Factory> {
        self.factories.values().filter(|f| !f.state.is_terminal())
    }

    /// Vérifie qu'aucune ressource n'est restée tenue sur une usine RETIRED
    /// (check `factory.retired_resources` de `meta doctor`).
    pub fn retired_with_held_resources(&self) -> Vec<&Factory> {
        self.factories
            .values()
            .filter(|f| f.state == FactoryState::Retired)
            .filter(|f| {
                f.config
                    .as_ref()
                    .map(|c| !c.ports.is_empty() || !c.budget_account.is_empty())
                    .unwrap_or(false)
            })
            .collect()
    }
}

fn enter(
    reg: &mut FactoryRegistry,
    id: String,
    state: FactoryState,
    config: Option<FactoryConfig>,
    machine: String,
    ts: String,
) {
    reg.factories.insert(
        id.clone(),
        Factory {
            id,
            state,
            config,
            machine,
            created: ts.clone(),
            state_since: ts,
            reason: None,
        },
    );
}

fn set_state(reg: &mut FactoryRegistry, id: &str, state: FactoryState, ts: String, reason: Option<String>) {
    if let Some(f) = reg.factories.get_mut(id) {
        f.state = state;
        f.state_since = ts;
        f.reason = reason;
    }
}

impl Template {
    /// Parse `TSF1`..`TSF4`.
    #[allow(clippy::should_implement_trait)]
    pub fn parse(s: &str) -> Option<Template> {
        match s {
            "TSF1" => Some(Template::Tsf1),
            "TSF2" => Some(Template::Tsf2),
            "TSF3" => Some(Template::Tsf3),
            "TSF4" => Some(Template::Tsf4),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use trace::envelope::{Actor, BudgetSnapshot, EventEnvelope};

    fn env(event: &str, payload: serde_json::Value, key: &str) -> EventEnvelope {
        EventEnvelope::new(
            "tour",
            &Actor { session: "s_1".into(), role: "owner".into(), level: "A2".into() },
            event,
            payload,
            key,
            BudgetSnapshot { task_spent_usd: 0.0, remaining_pct: 100 },
        )
    }

    #[test]
    fn cinq_etats() {
        assert_eq!(FactoryState::ALL.len(), 5);
        for s in FactoryState::ALL {
            assert_eq!(FactoryState::parse(s.as_str()), Some(s));
        }
        assert!(FactoryState::Retired.is_terminal());
        assert!(!FactoryState::Paused.is_terminal());
    }

    #[test]
    fn mint_puis_start_interdit_sans_configure() {
        let mut reg = FactoryRegistry::default();
        reg.mint("alpha", Template::Tsf2, "", "tour").unwrap();
        // Owner vide → start refusé (configure requis).
        assert_eq!(
            reg.start("alpha").unwrap_err(),
            TransitionError::ConfigureRequired { id: "alpha".into() }
        );
        // Configure avec owner → budget_account posé → start OK.
        reg.configure("alpha", "owner-alpha").unwrap();
        let t = reg.start("alpha").unwrap();
        assert_eq!(t.to, FactoryState::Running);
        assert_eq!(reg.get("alpha").unwrap().state, FactoryState::Running);
    }

    #[test]
    fn owner_obligatoire_a_la_configure() {
        let mut reg = FactoryRegistry::default();
        reg.mint("a", Template::Tsf1, "", "tour").unwrap();
        assert_eq!(reg.configure("a", "  ").unwrap_err(), TransitionError::OwnerRequired { id: "a".into() });
    }

    #[test]
    fn mint_refuse_id_existant() {
        let mut reg = FactoryRegistry::default();
        reg.mint("a", Template::Tsf1, "o", "tour").unwrap();
        assert_eq!(reg.mint("a", Template::Tsf2, "o2", "tour").unwrap_err(), TransitionError::IdExists { id: "a".into() });
    }

    #[test]
    fn retire_est_terminal_et_libere_les_ports() {
        let mut reg = FactoryRegistry::default();
        reg.mint("a", Template::Tsf3, "o", "tour").unwrap();
        reg.configure("a", "o").unwrap();
        reg.start("a").unwrap();
        reg.factories.get_mut("a").unwrap().config.as_mut().unwrap().ports.insert("hmi".into(), 7700);
        let t = reg.retire("a").unwrap();
        assert_eq!(t.to, FactoryState::Retired);
        let f = reg.get("a").unwrap();
        assert!(f.config.as_ref().unwrap().ports.is_empty());
        // Aucune ressource tenue.
        assert!(reg.retired_with_held_resources().is_empty());
        // Pas de résurrection.
        assert_eq!(reg.resurrect("a").unwrap_err(), TransitionError::RetiredIsTerminal { id: "a".into() });
        assert_eq!(reg.retire("a").unwrap_err(), TransitionError::AlreadyRetired { id: "a".into() });
    }

    /// Construit une enveloppe dont le `ts` est forcé (fenêtres temporelles).
    fn env_at(event: &str, payload: serde_json::Value, key: &str, ts: &str) -> EventEnvelope {
        let mut e = env(event, payload, key);
        e.ts = ts.into();
        e
    }

    #[test]
    fn pause_resume_et_failed() {
        let mut reg = FactoryRegistry::default();
        reg.mint("f", Template::Tsf2, "o", "tour").unwrap();
        reg.configure("f", "o").unwrap();
        reg.start("f").unwrap();
        // Auto-pause budget.
        let p = reg.pause("f", "budget").unwrap();
        assert_eq!(p.to, FactoryState::Paused);
        assert_eq!(reg.get("f").unwrap().reason.as_deref(), Some("budget"));
        assert_eq!(reg.resume("f").unwrap().to, FactoryState::Running);
        // Un événement `failed` sans mint ne crée pas d'usine fantôme.
        let entries = vec![env("factory.failed", serde_json::json!({"factory":"f","reason":"drill"}), "k1")];
        let rebuilt = FactoryRegistry::from_entries(&entries);
        assert_eq!(rebuilt.get("f").map(|x| x.state), None); // pas de mint dans ces events
    }

    #[test]
    fn registre_reconstruit_depuis_le_journal() {
        // Les `ts` doivent être croissants : le registre prend le dernier état.
        let entries = vec![
            env_at("factory.minted", serde_json::json!({"factory":"b","template":"TSF3","owner_agent":"ob"}), "k1", "2026-12-01T10:00:00Z"),
            env_at("factory.configured", serde_json::json!({"factory":"b","budget_account":"factory:day/b"}), "k2", "2026-12-01T10:01:00Z"),
            env_at("factory.started", serde_json::json!({"factory":"b"}), "k3", "2026-12-01T10:02:00Z"),
            env_at("factory.paused", serde_json::json!({"factory":"b","reason":"budget"}), "k4", "2026-12-01T10:03:00Z"),
        ];
        let reg = FactoryRegistry::from_entries(&entries);
        let f = reg.get("b").unwrap();
        assert_eq!(f.state, FactoryState::Paused);
        assert_eq!(f.config.as_ref().unwrap().template, Template::Tsf3);
        assert_eq!(f.config.as_ref().unwrap().owner_agent, "ob");
        assert_eq!(f.machine, "tour");
        // B re-minté après retire : nouveau registre indépendant.
        let entries2 = vec![
            env_at("factory.minted", serde_json::json!({"factory":"b","template":"TSF2"}), "m1", "2026-12-02T10:00:00Z"),
            env_at("factory.retired", serde_json::json!({"factory":"b"}), "m2", "2026-12-02T10:01:00Z"),
        ];
        let reg2 = FactoryRegistry::from_entries(&entries2);
        assert_eq!(reg2.get("b").unwrap().state, FactoryState::Retired);
        // Re-mint impossible sur le même registre (id historique conservé).
        let mut reg3 = reg2.clone();
        assert_eq!(reg3.mint("b", Template::Tsf1, "o", "tour").unwrap_err(), TransitionError::IdExists { id: "b".into() });
    }

    #[test]
    fn active_liste_les_non_terminales() {
        let mut reg = FactoryRegistry::default();
        reg.mint("a", Template::Tsf1, "o", "tour").unwrap();
        reg.mint("b", Template::Tsf1, "o", "tour").unwrap();
        reg.retire("b").unwrap();
        let ids: Vec<&str> = reg.active().map(|f| f.id.as_str()).collect();
        assert_eq!(ids, vec!["a"]);
    }
}

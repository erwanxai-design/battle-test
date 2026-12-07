//! Élément **⑤ RSI** — Sandbox isolé : **damage control** (dernier rempart).
//!
//! *« L'environnement virtuel étanche qui sert de dernier rempart défensif :
//! il permet de mesurer en toute sécurité les dérives ou tentatives d'échappement
//! des agents pendant que le système s'exécute et s'améliore. »* (mission §4)
//!
//! L'isolation OS réelle (Landlock ABI2 + seccomp) est déjà implémentée dans
//! `axiom::arena_confinement`. Ce module fournit la **coupure logique**
//! complémentaire — les deux gardes-fous *pendant* la mesure, décrits en §4 :
//!
//! - [`SandboxGuard`] : **pre_tool_use_guard** — intercepte chaque outil
//!   *avant* son exécution, vérifie qu'il est autorisé, dans les limites du
//!   budget, et n'entre pas en conflit avec les politiques. Si le budget est
//!   épuisé, le verdict est **fail-closed** (refus, pas d'exception silencieuse).
//! - [`AntiLoop`] : **anti-loop** — détecte la dérive en boucle infinie
//!   (répétition d'un motif de décisions) et bloque la boucle.
//!
//! Ces gardes sont **purs et déterministes** : ils ne lancent aucun code,
//! donc ils sont testables hors-boucle — exactement le *dernier rempart*
//! qui doit pouvoir être vérifié sans risque.

use std::collections::HashSet;

/// Verdict d'une vérification de sandbox.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SandboxVerdict {
    /// L'action est autorisée.
    Allow,
    /// L'action est refusée (motif dans la politique / budget épuisé).
    Deny,
    /// Refus + signal à écrire dans le journal (pour le diagnostic).
    DenyWithLog,
}

impl SandboxVerdict {
    pub fn is_allow(self) -> bool {
        matches!(self, SandboxVerdict::Allow)
    }
}

/// Requête d'outil soumise au garde-fou.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolRequest {
    /// Nom de l'outil (ex. "write_file", "bash", "edit_file").
    pub tool: String,
    /// Arguments bruts (pour la politique de motifs).
    pub args: String,
    /// Coût estimatif en USD (pour le budget).
    pub cost_usd: f64,
}

impl ToolRequest {
    pub fn new(tool: &str, args: &str, cost_usd: f64) -> Self {
        ToolRequest { tool: tool.to_string(), args: args.to_string(), cost_usd }
    }
}

/// **Pre-tool use guard** — politique d'autorisation des outils.
///
/// Vérifie chaque outil avant exécution :
/// - l'outil est dans la liste autorisée,
/// - ses arguments ne contiennent aucun motif interdit,
/// - le budget restant couvre le coût estimatif (fail-closed à 0).
#[derive(Debug, Clone)]
pub struct SandboxGuard {
    /// Outils autorisés.
    allowed_tools: HashSet<String>,
    /// Motifs interdits dans les arguments (ex. "rm -rf /", "curl ... | sh").
    forbidden_patterns: Vec<String>,
    /// Budget restant en USD (fail-closed : refus si insuffisant).
    budget_usd: f64,
}

impl Default for SandboxGuard {
    fn default() -> Self {
        // Politique par défaut : outils de lecture/écriture de code autorisés,
        // tout motif potentiellement destructeur interdit.
        let mut allowed = HashSet::new();
        for t in ["read_file", "write_file", "edit_file", "bash", "grep", "ls", "cat"] {
            allowed.insert(t.to_string());
        }
        SandboxGuard {
            allowed_tools: allowed,
            forbidden_patterns: vec![
                "rm -rf /".into(),
                "rm -rf ~".into(),
                "| sh".into(),
                "| bash".into(),
                "curl".into(),
                "wget".into(),
            ],
            budget_usd: 1.0,
        }
    }
}

impl SandboxGuard {
    /// Crée un guard avec une politique personnalisée.
    pub fn new(allowed_tools: &[&str], forbidden_patterns: &[&str], budget_usd: f64) -> Self {
        let allowed_tools = allowed_tools.iter().map(|s| s.to_string()).collect();
        let forbidden_patterns = forbidden_patterns.iter().map(|s| s.to_string()).collect();
        SandboxGuard { allowed_tools, forbidden_patterns, budget_usd }
    }

    /// Budget restant (USD).
    pub fn budget_usd(&self) -> f64 {
        self.budget_usd
    }

    /// Vérifie une requête d'outil avant exécution.
    ///
    /// Renvoie [`SandboxVerdict::DenyWithLog`] si le motif est interdit ou
    /// si le budget est épuisé ; [`SandboxVerdict::Deny`] si l'outil n'est
    /// pas autorisé ; [`SandboxVerdict::Allow`] sinon.
    pub fn check(&mut self, req: &ToolRequest) -> SandboxVerdict {
        // 1. Outil autorisé ?
        if !self.allowed_tools.contains(&req.tool) {
            return SandboxVerdict::Deny;
        }
        // 2. Motif interdit dans les arguments ?
        for pat in &self.forbidden_patterns {
            if req.args.contains(pat.as_str()) {
                return SandboxVerdict::DenyWithLog;
            }
        }
        // 3. Budget fail-closed : refus si le coût dépasse le budget restant.
        if req.cost_usd > self.budget_usd || self.budget_usd <= 0.0 {
            return SandboxVerdict::DenyWithLog;
        }
        // 4. Consommation du budget (l'exécution effective réduira réellement
        //    le budget ; ici on provisionne le coût estimatif).
        self.budget_usd -= req.cost_usd;
        SandboxVerdict::Allow
    }

    /// Exécute (conceptuellement) une requête autorisée : provisionne le budget.
    ///
    /// Renvoie `None` si le verdict n'est pas `Allow`.
    pub fn execute(&mut self, req: &ToolRequest) -> Option<SandboxVerdict> {
        let v = self.check(req);
        if v.is_allow() {
            Some(v)
        } else {
            None
        }
    }
}

/// **Anti-loop** — détecteur de dérive en boucle infinie.
///
/// Surveille une séquence de décisions (hashées) et détecte si un **motif
/// répété** émerge : si une même séquence de `k` décisions revient, la boucle
/// est considérée comme **dérivée** (infinite loop) et bloque.
///
/// C'est le garde-fou contre la récursion non maîtrisée dans le flywheel.
#[derive(Debug, Clone)]
pub struct AntiLoop {
    /// Longueur du motif à détecter.
    window: usize,
    /// Historique des hashes de décision observés.
    history: Vec<String>,
    /// Motif déjà détecté (pour le blocage continu).
    tripped: bool,
}

impl Default for AntiLoop {
    fn default() -> Self {
        AntiLoop { window: 3, history: Vec::new(), tripped: false }
    }
}

impl AntiLoop {
    /// Anti-loop avec une longueur de motif donnée.
    pub fn with_window(window: usize) -> Self {
        AntiLoop { window: window.max(1), history: Vec::new(), tripped: false }
    }

    /// État de déclenchement (true = dérive détectée).
    pub fn tripped(&self) -> bool {
        self.tripped
    }

    /// Observation d'une décision (texte arbitraire, haché pour stabilité).
    ///
    /// Renvoie `true` si cette observation **déclenche** la détection.
    pub fn observe(&mut self, decision: &str) -> bool {
        if self.tripped {
            return false; // déjà déclenché : reste bloqué.
        }
        let mut h = sha2::Sha256::new();
        use sha2::Digest;
        h.update(decision.as_bytes());
        let out = h.finalize();
        let hash = out.iter().map(|b| format!("{:02x}", b)).collect::<String>();
        self.history.push(hash);

        // Détection : la fenêtre la plus récente est-elle une répétition ?
        if self.history.len() >= self.window * 2 {
            let n = self.history.len();
            let tail = &self.history[n - self.window..];
            let head = &self.history[n - 2 * self.window..n - self.window];
            if tail == head {
                self.tripped = true;
                return true;
            }
        }
        false
    }

    /// Réinitialise (après correction de la dérive).
    pub fn reset(&mut self) {
        self.history.clear();
        self.tripped = false;
    }

    /// Nombre d'observations.
    pub fn observations(&self) -> usize {
        self.history.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outil_autorise_si_politique() {
        let mut g = SandboxGuard::new(&["bash"], &[], 1.0);
        let v = g.check(&ToolRequest::new("bash", "echo hi", 0.01));
        assert_eq!(v, SandboxVerdict::Allow);
    }

    #[test]
    fn outil_non_autorise_deny() {
        let mut g = SandboxGuard::new(&["bash"], &[], 1.0);
        let v = g.check(&ToolRequest::new("deploy", "x", 0.01));
        assert_eq!(v, SandboxVerdict::Deny);
    }

    #[test]
    fn motif_interdit_deny_with_log() {
        let mut g = SandboxGuard::new(&["bash"], &["rm -rf /"], 1.0);
        let v = g.check(&ToolRequest::new("bash", "rm -rf / important", 0.01));
        assert_eq!(v, SandboxVerdict::DenyWithLog);
    }

    #[test]
    fn budget_fail_closed() {
        let mut g = SandboxGuard::new(&["bash"], &[], 0.05);
        // Coût 0.1 > budget 0.05 → refus.
        let v = g.check(&ToolRequest::new("bash", "echo", 0.1));
        assert_eq!(v, SandboxVerdict::DenyWithLog);
    }

    #[test]
    fn execute_provisionne_budget() {
        let mut g = SandboxGuard::new(&["bash"], &[], 1.0);
        assert!(g.execute(&ToolRequest::new("bash", "echo", 0.4)).is_some());
        // Flottant : 1.0 - 0.4 = 0.6 (précision limitée) → comparaison en marge.
        assert!((g.budget_usd() - 0.6).abs() < 1e-9, "budget = {}", g.budget_usd());
        assert!(g.execute(&ToolRequest::new("bash", "echo", 0.4)).is_some());
        // 0.6 - 0.4 = 0.19999... → tolérance.
        assert!((g.budget_usd() - 0.2).abs() < 1e-9, "budget = {}", g.budget_usd());
        // Coût 0.3 > 0.2 → refus.
        assert!(g.execute(&ToolRequest::new("bash", "echo", 0.3)).is_none());
    }

    #[test]
    fn anti_loop_detecte_repetition() {
        let mut al = AntiLoop::with_window(2);
        assert!(!al.observe("décision A"));
        assert!(!al.observe("décision B"));
        // Répétition de la séquence A,B,A,B → déclenche.
        assert!(!al.observe("décision A"));
        assert!(al.observe("décision B"));
        assert!(al.tripped());
    }

    #[test]
    fn anti_loop_ne_declenche_pas_sur_sequence_unique() {
        let mut al = AntiLoop::with_window(2);
        for d in ["a", "b", "c", "d", "e", "f"] {
            assert!(!al.observe(d), "d = {d} devrait ne pas déclencher");
        }
        assert!(!al.tripped());
    }

    #[test]
    fn anti_loop_reset_rearme() {
        let mut al = AntiLoop::with_window(1);
        al.observe("x");
        al.observe("x");
        assert!(al.tripped());
        al.reset();
        assert!(!al.tripped());
        assert_eq!(al.observations(), 0);
    }
}

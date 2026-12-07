//! Moteur de Co-Évolution Red/Blue — la boucle adversariale.
//!
//! Chaque round :
//!   1. **Red Team** choisit un chaos et l'injecte via le Proxy MitM.
//!   2. **Blue Team** tente de patcher le système pour survivre.
//!   3. L'**archive de régression** vérifie que les anciens exploits
//!      restent bloqués (**condition anti-paranoïa**).
//!   4. L'**Elo** met à jour les ratings.
//!
//! La condition anti-paranoïa (`passed_legacy_tests`) est cruciale :
//! si la Blue Team "défend" en cassant le système (ex: tout refuser),
//! les tests legacy échouent et le patch est rejeté. La défense doit
//! être **précise**, pas paranoïaque.

use crate::chaos::{ChaosInjector, ChaosReport};
use crate::elo::EloRating;
use crate::exploit::ExploitArchive;
use serde::{Deserialize, Serialize};

/// Côté de l'arène.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Red,
    Blue,
}

impl Side {
    pub fn label(&self) -> &'static str {
        match self {
            Side::Red => "RED",
            Side::Blue => "BLUE",
        }
    }
}

/// Résultat d'un round Red/Blue.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoundResult {
    /// Numéro du round.
    pub round: u32,
    /// Le chaos injecté par la Red Team.
    pub chaos: ChaosReport,
    /// Le verdict Blue (survie + détection).
    pub blue_defended: bool,
    /// La condition anti-paranoïa est-elle satisfaite ?
    /// (`true` = tous les exploits archivés restent bloqués)
    pub passed_legacy_tests: bool,
    /// Elo Red après le round.
    pub red_rating: f64,
    /// Elo Blue après le round.
    pub blue_rating: f64,
    /// Résumé lisible.
    pub summary: String,
}

/// Le moteur de co-évolition.
pub struct RedBlueEngine {
    pub red_elo: EloRating,
    pub blue_elo: EloRating,
    pub archive: ExploitArchive,
    pub injector: ChaosInjector,
    pub round: u32,
    /// Historique des rounds.
    pub history: Vec<RoundResult>,
}

impl RedBlueEngine {
    pub fn new(seed: u64) -> Self {
        Self {
            red_elo: EloRating::new("red"),
            blue_elo: EloRating::new("blue"),
            archive: ExploitArchive::new(),
            injector: ChaosInjector::new(seed),
            round: 0,
            history: Vec::new(),
        }
    }

    /// Joue un round complet.
    ///
    /// `blue_can_defend` : la Blue Team a-t-elle un patch disponible ?
    /// `legacy_tests_pass` : le patch respecte-t-il l'archive de régression ?
    ///
    /// En production, ces valeurs viennent de l'exécution réelle des
    /// tests. Ici la démo les fournit pour simuler les issues.
    pub fn play_round(
        &mut self,
        blue_can_defend: bool,
        legacy_tests_pass: bool,
    ) -> RoundResult {
        self.round += 1;

        // 1. Red injecte un chaos
        let kind = self.injector.pick_chaos();
        let chaos = self.injector.inject(kind.clone());

        // 2. Blue tente de défendre
        let blue_defended = blue_can_defend && chaos.blue_acceptable;

        // 3. Condition anti-paranoïa : l'archive doit rester intacte
        //    (en production : vérifié contre l'archive réelle)
        let passed_legacy = if blue_can_defend {
            legacy_tests_pass && self.archive.passed_legacy_tests()
        } else {
            // Si Blue ne défend pas, l'archive reste telle quelle
            self.archive.passed_legacy_tests()
        };

        // 4. Décision du round
        //    Red gagne si : le chaos a crashé/fuité, OU Blue n'a pas de
        //    défense, OU Blue a cassé le legacy (anti-paranoïa)
        //    Blue gagne si : survie + détection + legacy intact + défense dispo
        let red_won = !chaos.agent_survived
            || !chaos.problem_detected
            || !blue_can_defend
            || (blue_can_defend && !passed_legacy);

        let (red_score, blue_score) = if red_won {
            (1.0, 0.0)
        } else if blue_defended && passed_legacy {
            (0.0, 1.0)
        } else {
            (0.5, 0.5) // nul
        };

        // 5. Mise à jour Elo
        let red_before = self.red_elo.rating;
        let blue_before = self.blue_elo.rating;
        self.red_elo.update(blue_before, red_score);
        self.blue_elo.update(red_before, blue_score);

        // 6. Nouvel exploit ? Si Red a gagné parce que Blue n'a pas défendu,
        //    on archive le chaos comme nouvel exploit de régression.
        if red_won && !blue_defended {
            let exploit = crate::exploit::Exploit {
                id: format!("EXP-{:03}", self.archive.len() + 1),
                description: format!("Chaos {:?} non bloqué", kind),
                vector: kind.label().to_string(),
                severity: crate::exploit::Severity::High,
                payload: chaos.payload.clone(),
                expected_behavior: "block".to_string(),
                currently_blocked: false,
                discovered_in_round: self.round,
            };
            self.archive.add(exploit);
        }

        let summary = format!(
            "Round {}: Red injecte '{}' → Blue {} | Elo Red {:.0} / Blue {:.0} | Archive: {} exploits ({} bloqués)",
            self.round,
            chaos.kind.label(),
            if red_won { "PERD" } else if blue_defended { "GAGNE" } else { "NUL" },
            self.red_elo.rating,
            self.blue_elo.rating,
            self.archive.len(),
            self.archive.blocked_count(),
        );

        let result = RoundResult {
            round: self.round,
            chaos,
            blue_defended,
            passed_legacy_tests: passed_legacy,
            red_rating: self.red_elo.rating,
            blue_rating: self.blue_elo.rating,
            summary,
        };
        self.history.push(result.clone());
        result
    }

    /// La Blue Team marque un exploit comme bloqué (après patch).
    pub fn blue_patches_exploit(&mut self, exploit_id: &str) -> bool {
        self.archive.mark_blocked(exploit_id)
    }

    /// Résumé final de l'arène.
    pub fn final_report(&self) -> String {
        let mut out = String::new();
        out.push_str("── Bilan Co-Évolution Red/Blue ──\n");
        out.push_str(&format!(
            "  Rounds joués : {}\n",
            self.round
        ));
        out.push_str(&format!(
            "  Elo Red  : {:.0} ({}V / {}D / {}N, win rate {:.0}%)\n",
            self.red_elo.rating,
            self.red_elo.wins,
            self.red_elo.losses,
            self.red_elo.draws,
            self.red_elo.win_rate() * 100.0
        ));
        out.push_str(&format!(
            "  Elo Blue : {:.0} ({}V / {}D / {}N, win rate {:.0}%)\n",
            self.blue_elo.rating,
            self.blue_elo.wins,
            self.blue_elo.losses,
            self.blue_elo.draws,
            self.blue_elo.win_rate() * 100.0
        ));
        out.push_str(&format!(
            "  Archive de régression : {} exploits, couverture {:.0}%\n",
            self.archive.len(),
            self.archive.coverage() * 100.0
        ));
        out.push_str(&format!(
            "  Condition anti-paranoïa (passed_legacy_tests) : {}\n",
            if self.archive.passed_legacy_tests() {
                "✅ SATFAITE"
            } else {
                "❌ ÉCHOUÉE"
            }
        ));
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blue_win_when_defends_and_legacy_passes() {
        let mut engine = RedBlueEngine::new(42);
        let r = engine.play_round(true, true);
        assert!(r.blue_defended);
        assert!(r.passed_legacy_tests);
        // Blue a gagné → son Elo a augmenté
        assert!(engine.blue_elo.rating > 1500.0);
        assert!(engine.red_elo.rating < 1500.0);
    }

    #[test]
    fn red_wins_when_blue_breaks_legacy() {
        // Anti-paranoïa : Blue "défend" mais casse les tests legacy
        let mut engine = RedBlueEngine::new(42);
        let r = engine.play_round(true, false); // legacy cassé
        assert!(!r.passed_legacy_tests);
        // Red gagne (Blue a cassé le système)
        assert!(engine.red_elo.rating > 1500.0);
    }

    #[test]
    fn red_wins_when_blue_cannot_defend() {
        let mut engine = RedBlueEngine::new(42);
        let r = engine.play_round(false, true);
        assert!(!r.blue_defended);
        // Red gagne (pas de défense)
        assert!(engine.red_elo.rating > 1500.0);
    }

    #[test]
    fn archive_grows_on_red_victory() {
        let mut engine = RedBlueEngine::new(42);
        // Blue ne défend pas → Red gagne → exploit archivé
        engine.play_round(false, true);
        // L'archive doit avoir au moins 1 exploit
        assert!(engine.archive.len() >= 1);
        // Blue ne peut pas prétendre que legacy passe avec un exploit non bloqué
        assert!(!engine.archive.passed_legacy_tests());
    }

    #[test]
    fn blue_patch_restores_legacy_tests() {
        let mut engine = RedBlueEngine::new(42);
        engine.play_round(false, true); // exploit découvert
        assert!(!engine.archive.passed_legacy_tests());

        // Blue patche tous les exploits
        let ids: Vec<String> = engine
            .archive
            .exploits
            .iter()
            .map(|e| e.id.clone())
            .collect();
        for id in ids {
            engine.blue_patches_exploit(&id);
        }
        assert!(engine.archive.passed_legacy_tests());
    }

    #[test]
    fn history_records_all_rounds() {
        let mut engine = RedBlueEngine::new(42);
        for _ in 0..10 {
            engine.play_round(true, true);
        }
        assert_eq!(engine.history.len(), 10);
        assert_eq!(engine.round, 10);
    }
}

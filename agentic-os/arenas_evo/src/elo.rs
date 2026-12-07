//! Système Elo — le classement Red vs Blue (comme aux échecs).
//!
//! Chaque côté (Red, Blue) a un rating. Après chaque round :
//! ```text
//! expected = 1 / (1 + 10^((rating_adv - rating_self) / 400))
//! new_rating = rating + K × (score − expected)
//! ```
//!
//! - `score` = 1.0 (victoire), 0.5 (nul), 0.0 (défaite).
//! - `K` = facteur d'apprentissage (32 = standard, 16 = conservateur).
//!
//! L'Elo mesure la **forme relative** : si Red gagne plusieurs rounds de
//! suite, son Elo monte et celui de Blue descend. La co-évolition pousse
//! chaque camp à s'améliorer pour renverser la tendance.

use serde::{Deserialize, Serialize};

/// Rating Elo d'un camp (Red ou Blue).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EloRating {
    /// Nom du camp ("red" ou "blue").
    pub side: String,
    /// Rating actuel (départ : 1500, comme aux échecs).
    pub rating: f64,
    /// Nombre de rounds joués.
    pub games: u32,
    /// Nombre de victoires.
    pub wins: u32,
    /// Nombre de défaites.
    pub losses: u32,
    /// Nombre de nuls.
    pub draws: u32,
    /// K-factor (32 = standard).
    pub k_factor: f64,
}

impl EloRating {
    /// Crée un nouveau rating avec le départ standard (1500).
    pub fn new(side: &str) -> Self {
        Self {
            side: side.to_string(),
            rating: 1500.0,
            games: 0,
            wins: 0,
            losses: 0,
            draws: 0,
            k_factor: 32.0,
        }
    }

    /// Calcule le score attendu contre un adversaire (0.0 à 1.0).
    pub fn expected_score(&self, opponent_rating: f64) -> f64 {
        1.0 / (1.0 + 10.0_f64.powf((opponent_rating - self.rating) / 400.0))
    }

    /// Met à jour le rating après un round.
    ///
    /// `actual_score` : 1.0 = victoire, 0.5 = nul, 0.0 = défaite.
    /// `opponent_rating` : rating de l'adversaire AVANT le round.
    ///
    /// Retourne le delta appliqué au rating.
    pub fn update(&mut self, opponent_rating: f64, actual_score: f64) -> f64 {
        let expected = self.expected_score(opponent_rating);
        let delta = self.k_factor * (actual_score - expected);
        self.rating += delta;
        self.games += 1;
        match actual_score {
            s if s >= 0.99 => self.wins += 1,
            s if s <= 0.01 => self.losses += 1,
            _ => self.draws += 1,
        }
        delta
    }

    /// Taux de victoire (0.0 à 1.0).
    pub fn win_rate(&self) -> f64 {
        if self.games == 0 {
            0.0
        } else {
            self.wins as f64 / self.games as f64
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_at_1500() {
        let r = EloRating::new("red");
        assert_eq!(r.rating, 1500.0);
        assert_eq!(r.games, 0);
    }

    #[test]
    fn equal_players_have_expected_score_half() {
        let a = EloRating::new("red");
        let b = EloRating::new("blue");
        assert!((a.expected_score(b.rating) - 0.5).abs() < 1e-9);
    }

    #[test]
    fn underdog_win_raises_rating_more() {
        // Blue est favori (1700), Red est outsider (1300)
        let mut red = EloRating::new("red");
        red.rating = 1300.0;
        let blue_rating = 1700.0;

        let delta = red.update(blue_rating, 1.0); // Red gagne
        assert!(delta > 0.0);
        // Un outsider qui gagne gagne plus de points
        assert!(delta > 20.0);
        assert!(red.rating > 1300.0);
    }

    #[test]
    fn favorite_loss_drops_rating() {
        let mut blue = EloRating::new("blue");
        blue.rating = 1700.0;
        let delta = blue.update(1300.0, 0.0); // Blue perd
        assert!(delta < 0.0);
        assert!(blue.rating < 1700.0);
    }

    #[test]
    fn win_rate_tracks_results() {
        let mut r = EloRating::new("red");
        r.update(1500.0, 1.0);
        r.update(1500.0, 0.0);
        r.update(1500.0, 1.0);
        assert_eq!(r.games, 3);
        assert_eq!(r.wins, 2);
        assert_eq!(r.losses, 1);
        assert!((r.win_rate() - 2.0 / 3.0).abs() < 1e-9);
    }
}

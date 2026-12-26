//! --------------------------
//! INFORMATION
//! --------------------------
//! Title: Nash Motor (M_N)
//! Author: Carlos Eduardo Favini
//! Date: 2025-01-02
//! Version: 1.2.0
//! Description: Motor based on Nash equilibrium theory.
//! Evaluates collective equilibrium of actions.
//! Works with conscious agents, automata, or hybrid systems.
//! Layer: Community
//! Dependencies: Consagrated mathematics (game theory, equilibrium theory)
//! Affected Components: math/craft
//!
//! --------------------------
//! OVERFLOW PROTECTION (v0.2.0)
//! --------------------------
//! This motor uses checked arithmetic where overflow is possible.
//! Games are limited to prevent overflow:
//! - MAX_PLAYERS = 10
//! - MAX_ACTIONS = 100
//! - MAX_PAYOFF_MAGNITUDE = 10^12
//!
//! --------------------------
//! CHANGE LOG
//! --------------------------
//! 2025-01-02 - Carlos Eduardo Favini - Initial creation
//! 2025-01-02 - Carlos Eduardo Favini - Added dimensional validation
//! 2025-01-02 - Carlos Eduardo Favini - Added was_clamped signaling (v0.2.0)
//! 2025-01-02 - Carlos Eduardo Favini - Added overflow protection (v0.2.0)
//! --------------------------

use serde::{Deserialize, Serialize};

use super::CognitiveMotor;

/// Maximum number of players to prevent overflow.
pub const MAX_PLAYERS: usize = 10;

/// Maximum actions per player to prevent overflow.
pub const MAX_ACTIONS_PER_PLAYER: usize = 100;

/// Maximum payoff magnitude to prevent overflow.
pub const MAX_PAYOFF_MAGNITUDE: i64 = 1_000_000_000_000; // 10^12

/// Nash Motor (M_N).
///
/// Evaluates collective equilibrium of actions using Nash equilibrium
/// theory and extensions.
///
/// # Function
/// - For conscious agents: calculates optimal collective outcomes
/// - For automata: orchestrates action sequences
/// - For hybrid systems: balances both
///
/// # Restrictions (Constitutional)
/// - Does NOT impose optimal decisions
/// - Does NOT force cooperation
/// - Does NOT execute coordination
///
/// # Output
/// - Possible equilibrium states
/// - Structural costs of each configuration
/// - Continuous score [0.0, 1.0]
#[derive(Debug, Clone)]
pub struct NashMotor;

/// Input for the Nash Motor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NashInput {
    /// Number of players/agents in the game.
    pub num_players: usize,

    /// Number of actions available to each player.
    pub action_sizes: Vec<usize>,

    /// Payoff matrices for each player (flattened).
    /// payoffs[i] is player i's payoff for each joint action profile.
    /// Length of payoffs[i] must equal product of action_sizes.
    pub payoffs: Vec<Vec<i64>>,

    /// Current strategy profile (probability distributions).
    /// strategies[i][a] is probability player i plays action a.
    /// Values are scaled integers (sum = scale for each player).
    /// Length of strategies[i] must equal action_sizes[i].
    pub strategies: Vec<Vec<u64>>,

    /// Scale factor for integer probability representation.
    /// Must be > 0. Strategies sum to this value.
    pub scale: u64,
}

/// Validation error for Nash input.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NashValidationError {
    /// Scale must be greater than zero.
    ZeroScale,
    /// Number of players must be greater than zero.
    ZeroPlayers,
    /// Too many players (overflow risk).
    TooManyPlayers { max: usize, got: usize },
    /// Too many actions (overflow risk).
    TooManyActions { player: usize, max: usize, got: usize },
    /// Payoff magnitude too large (overflow risk).
    PayoffTooLarge { player: usize, profile: usize, max: i64, got: i64 },
    /// action_sizes length must equal num_players.
    ActionSizesMismatch { expected: usize, got: usize },
    /// payoffs length must equal num_players.
    PayoffsMismatch { expected: usize, got: usize },
    /// strategies length must equal num_players.
    StrategiesMismatch { expected: usize, got: usize },
    /// payoffs[i] length must equal total_profiles.
    PayoffDimensionMismatch { player: usize, expected: usize, got: usize },
    /// strategies[i] length must equal action_sizes[i].
    StrategyDimensionMismatch { player: usize, expected: usize, got: usize },
    /// Each action_size must be > 0.
    ZeroActionSize { player: usize },
}

impl std::fmt::Display for NashValidationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::ZeroScale => write!(f, "Scale must be > 0"),
            Self::ZeroPlayers => write!(f, "Number of players must be > 0"),
            Self::TooManyPlayers { max, got } => {
                write!(f, "Too many players: max={}, got={}", max, got)
            }
            Self::TooManyActions { player, max, got } => {
                write!(f, "Too many actions for player {}: max={}, got={}", player, max, got)
            }
            Self::PayoffTooLarge { player, profile, max, got } => {
                write!(f, "Payoff too large at [{}][{}]: max=±{}, got={}", player, profile, max, got)
            }
            Self::ActionSizesMismatch { expected, got } => {
                write!(f, "action_sizes.len() = {} but num_players = {}", got, expected)
            }
            Self::PayoffsMismatch { expected, got } => {
                write!(f, "payoffs.len() = {} but num_players = {}", got, expected)
            }
            Self::StrategiesMismatch { expected, got } => {
                write!(f, "strategies.len() = {} but num_players = {}", got, expected)
            }
            Self::PayoffDimensionMismatch { player, expected, got } => {
                write!(f, "payoffs[{}].len() = {} but total_profiles = {}", player, got, expected)
            }
            Self::StrategyDimensionMismatch { player, expected, got } => {
                write!(f, "strategies[{}].len() = {} but action_sizes[{}] = {}", player, got, player, expected)
            }
            Self::ZeroActionSize { player } => {
                write!(f, "action_sizes[{}] must be > 0", player)
            }
        }
    }
}

impl std::error::Error for NashValidationError {}

/// Output from the Nash Motor.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NashOutput {
    /// Whether the input was valid.
    pub valid: bool,

    /// Validation error if invalid.
    pub validation_error: Option<String>,

    /// Epsilon vector: deviation incentive for each player.
    /// ε_i = max(0, BR_i - U_i)
    pub epsilon_vector: Vec<u64>,

    /// Equilibrium quality: η_eq = 1 / (1 + d̄)
    /// where d̄ = (Σ ε_i) / (n × U_max)
    pub eta_equilibrium: f64,

    /// Final motor score: M_N = η_eq
    /// Returns 0.0 if input is invalid.
    pub score: f64,

    /// Whether the final score was clamped to [0, 1].
    pub was_clamped: bool,

    /// Original score before clamping (if was_clamped is true).
    pub unclamped_score: Option<f64>,
}

impl NashOutput {
    /// Creates an invalid output with zero score.
    fn invalid(error: NashValidationError) -> Self {
        Self {
            valid: false,
            validation_error: Some(error.to_string()),
            epsilon_vector: Vec::new(),
            eta_equilibrium: 0.0,
            score: 0.0,
            was_clamped: false,
            unclamped_score: None,
        }
    }

    /// Creates a valid output.
    fn valid(epsilon_vector: Vec<u64>, eta_equilibrium: f64) -> Self {
        let needs_clamping = !(0.0..=1.0).contains(&eta_equilibrium) || !eta_equilibrium.is_finite();
        let final_score = if needs_clamping {
            if eta_equilibrium.is_nan() { 0.0 } else { eta_equilibrium.clamp(0.0, 1.0) }
        } else {
            eta_equilibrium
        };

        Self {
            valid: true,
            validation_error: None,
            epsilon_vector,
            eta_equilibrium,
            score: final_score,
            was_clamped: needs_clamping,
            unclamped_score: if needs_clamping { Some(eta_equilibrium) } else { None },
        }
    }
}

impl NashMotor {
    /// Creates a new Nash Motor.
    pub fn new() -> Self {
        Self
    }

    /// Validates input dimensions and constraints.
    fn validate(input: &NashInput) -> Result<(), NashValidationError> {
        // Scale must be > 0
        if input.scale == 0 {
            return Err(NashValidationError::ZeroScale);
        }

        // Must have players
        if input.num_players == 0 {
            return Err(NashValidationError::ZeroPlayers);
        }

        // Check player limit for overflow protection
        if input.num_players > MAX_PLAYERS {
            return Err(NashValidationError::TooManyPlayers {
                max: MAX_PLAYERS,
                got: input.num_players,
            });
        }

        // action_sizes length must match num_players
        if input.action_sizes.len() != input.num_players {
            return Err(NashValidationError::ActionSizesMismatch {
                expected: input.num_players,
                got: input.action_sizes.len(),
            });
        }

        // All action_sizes must be > 0 and within limits
        for (i, &size) in input.action_sizes.iter().enumerate() {
            if size == 0 {
                return Err(NashValidationError::ZeroActionSize { player: i });
            }
            if size > MAX_ACTIONS_PER_PLAYER {
                return Err(NashValidationError::TooManyActions {
                    player: i,
                    max: MAX_ACTIONS_PER_PLAYER,
                    got: size,
                });
            }
        }

        // payoffs length must match num_players
        if input.payoffs.len() != input.num_players {
            return Err(NashValidationError::PayoffsMismatch {
                expected: input.num_players,
                got: input.payoffs.len(),
            });
        }

        // strategies length must match num_players
        if input.strategies.len() != input.num_players {
            return Err(NashValidationError::StrategiesMismatch {
                expected: input.num_players,
                got: input.strategies.len(),
            });
        }

        // Calculate total profiles
        let total_profiles: usize = input.action_sizes.iter().product();

        // Validate each player's dimensions and payoff magnitudes
        for (i, (player_payoffs, player_strategies)) in input.payoffs.iter()
            .zip(input.strategies.iter())
            .enumerate()
        {
            // payoffs[i] must have total_profiles entries
            if player_payoffs.len() != total_profiles {
                return Err(NashValidationError::PayoffDimensionMismatch {
                    player: i,
                    expected: total_profiles,
                    got: player_payoffs.len(),
                });
            }

            // Check payoff magnitudes
            for (j, &payoff) in player_payoffs.iter().enumerate() {
                if payoff.abs() > MAX_PAYOFF_MAGNITUDE {
                    return Err(NashValidationError::PayoffTooLarge {
                        player: i,
                        profile: j,
                        max: MAX_PAYOFF_MAGNITUDE,
                        got: payoff,
                    });
                }
            }

            // strategies[i] must have action_sizes[i] entries
            if player_strategies.len() != input.action_sizes[i] {
                return Err(NashValidationError::StrategyDimensionMismatch {
                    player: i,
                    expected: input.action_sizes[i],
                    got: player_strategies.len(),
                });
            }
        }

        Ok(())
    }

    /// Converts a strategy profile index to joint action profile.
    fn index_to_profile(action_sizes: &[usize], mut index: usize) -> Vec<usize> {
        let n = action_sizes.len();
        let mut profile = vec![0; n];

        for i in (0..n).rev() {
            profile[i] = index % action_sizes[i];
            index /= action_sizes[i];
        }

        profile
    }

    /// Calculates total number of joint action profiles.
    fn total_profiles(action_sizes: &[usize]) -> usize {
        action_sizes.iter().product()
    }

    /// Calculates joint probability of a profile (scaled).
    /// Returns probability scaled by input.scale.
    fn joint_probability(strategies: &[&[u64]], profile: &[usize], scale: u64) -> u64 {
        let n = strategies.len();
        let s = scale as u128;

        let mut prod: u128 = 1;
        for (i, strat) in strategies.iter().enumerate() {
            prod = prod.saturating_mul(strat[profile[i]] as u128);
        }

        // Normalize by scale^(n-1) to keep result in scale
        let n_minus_1 = n.saturating_sub(1) as u32;
        let denom = s.saturating_pow(n_minus_1);
        if denom == 0 {
            return 0;
        }
        (prod / denom) as u64
    }

    /// Calculates expected utility for player i under current strategy profile.
    /// Note: `_player` parameter maintained for API symmetry with `expected_utility_pure_action`.
    /// The payoffs slice is already player-specific when passed to this function.
    #[allow(clippy::needless_range_loop)]
    fn expected_utility(
        _player: usize,
        payoffs: &[i64],
        action_sizes: &[usize],
        strategies: &[&[u64]],
        scale: u64,
    ) -> i64 {
        let s = scale as i128;
        let total = Self::total_profiles(action_sizes);
        let mut acc: i128 = 0;

        for idx in 0..total {
            let profile = Self::index_to_profile(action_sizes, idx);
            let q = Self::joint_probability(strategies, &profile, scale) as i128;
            acc = acc.saturating_add(q.saturating_mul(payoffs[idx] as i128));
        }

        // Avoid division by zero (scale already validated > 0)
        (acc / s) as i64
    }

    /// Calculates expected utility for player i playing action a_i (pure strategy).
    /// Other players maintain their mixed strategies.
    #[allow(clippy::needless_range_loop)]
    fn expected_utility_pure_action(
        player: usize,
        action: usize,
        payoffs: &[i64],
        action_sizes: &[usize],
        strategies: &[&[u64]],
        scale: u64,
    ) -> i64 {
        let total = Self::total_profiles(action_sizes);
        let mut acc: i128 = 0;

        for idx in 0..total {
            let profile = Self::index_to_profile(action_sizes, idx);
            
            // Only consider profiles where this player plays this action
            if profile[player] != action {
                continue;
            }

            // Calculate probability of opponents' joint action
            let mut opponent_prob: u128 = 1;
            for (i, &p_action) in profile.iter().enumerate() {
                if i != player {
                    opponent_prob = opponent_prob.saturating_mul(strategies[i][p_action] as u128);
                }
            }

            acc = acc.saturating_add((opponent_prob as i128).saturating_mul(payoffs[idx] as i128));
        }

        // Normalize by scale^(n-1) where n-1 is number of opponents
        let n_opponents = (action_sizes.len() - 1) as u32;
        let denom = (scale as i128).saturating_pow(n_opponents);
        if denom == 0 {
            return 0;
        }
        (acc / denom) as i64
    }

    /// Calculates best response utility for player i.
    /// Returns the maximum expected utility achievable by deviating to any pure action.
    fn best_response(
        player: usize,
        payoffs: &[i64],
        action_sizes: &[usize],
        strategies: &[&[u64]],
        scale: u64,
    ) -> i64 {
        (0..action_sizes[player])
            .map(|a| Self::expected_utility_pure_action(player, a, payoffs, action_sizes, strategies, scale))
            .max()
            .unwrap_or(i64::MIN)
    }

    /// Calculates epsilon (deviation incentive) for each player.
    fn calculate_epsilon_vector(
        num_players: usize,
        payoffs: &[Vec<i64>],
        action_sizes: &[usize],
        strategies: &[&[u64]],
        scale: u64,
    ) -> Vec<u64> {
        let mut eps = vec![0u64; num_players];

        for i in 0..num_players {
            let u_current = Self::expected_utility(i, &payoffs[i], action_sizes, strategies, scale);
            let br = Self::best_response(i, &payoffs[i], action_sizes, strategies, scale);

            let gap = br - u_current;
            eps[i] = if gap > 0 { gap as u64 } else { 0 };
        }

        eps
    }

    /// Calculates equilibrium quality from epsilon vector.
    /// η_eq = 1 / (1 + d̄)
    /// η_eq by the book's Def. 6.1: R_i = max u_i − min u_i,
    /// d̄ = (1/n) Σ ε_i / R_i ∈ [0, 1], η_eq = 1 − d̄.
    ///
    /// Deviation gains are computed exactly in f64 (probabilities = strategy /
    /// scale), so small gains are not truncated to zero, and η_eq does not change
    /// when payoffs change unit or origin (Props. 6.2 and 6.3). A player with a
    /// constant payoff (R_i = 0) cannot gain by deviating and contributes 0.
    fn calculate_eta_def_6_1(
        payoffs: &[Vec<i64>],
        action_sizes: &[usize],
        strategies: &[Vec<u64>],
        scale: u64,
    ) -> f64 {
        let n = action_sizes.len();
        if n == 0 {
            return 1.0;
        }
        let total = Self::total_profiles(action_sizes);
        let probs: Vec<Vec<f64>> = strategies
            .iter()
            .map(|s| s.iter().map(|&x| x as f64 / scale as f64).collect())
            .collect();
        let mut d_sum = 0.0;
        for i in 0..n {
            let u = &payoffs[i];
            let r_i = (*u.iter().max().unwrap_or(&0) - *u.iter().min().unwrap_or(&0)) as f64;
            if r_i <= 0.0 {
                continue;
            }
            let mut current = 0.0;
            let mut by_action = vec![0.0; action_sizes[i]];
            for idx in 0..total {
                let profile = Self::index_to_profile(action_sizes, idx);
                let others: f64 = (0..n).filter(|&j| j != i).map(|j| probs[j][profile[j]]).product();
                let value = u[idx] as f64;
                current += others * probs[i][profile[i]] * value;
                by_action[profile[i]] += others * value;
            }
            let best = by_action.iter().cloned().fold(f64::NEG_INFINITY, f64::max);
            d_sum += (best - current).max(0.0) / r_i;
        }
        1.0 - d_sum / n as f64
    }

    /// Legacy η_eq (F37/F38 as originally written): normalised by U_max and
    /// η = 1/(1 + d̄). Kept for comparison; not used in the score, because it is
    /// at least 1/3 for any game and changes with the payoff origin.
    #[allow(dead_code)]
    fn calculate_eta_equilibrium(epsilon: &[u64], u_max: u64) -> f64 {
        if epsilon.is_empty() || u_max == 0 {
            return 1.0;
        }

        let d_sum: u64 = epsilon.iter().sum();
        let d_bar = (d_sum as f64) / ((epsilon.len() as f64) * (u_max as f64));

        1.0 / (1.0 + d_bar)
    }
}

impl Default for NashMotor {
    fn default() -> Self {
        Self::new()
    }
}

impl CognitiveMotor for NashMotor {
    type Input = NashInput;
    type Output = NashOutput;

    /// Evaluates the game and produces M_N score.
    ///
    /// Formula: M_N = η_eq = 1 / (1 + d̄)
    ///
    /// Returns zero score if input is invalid.
    fn evaluate(&self, input: &Self::Input) -> Self::Output {
        // Validate input
        if let Err(e) = Self::validate(input) {
            return NashOutput::invalid(e);
        }

        // Build strategy references
        let strategies: Vec<&[u64]> = input.strategies.iter().map(|s| s.as_slice()).collect();

        // Calculate epsilon vector
        let epsilon_vector = Self::calculate_epsilon_vector(
            input.num_players,
            &input.payoffs,
            &input.action_sizes,
            &strategies,
            input.scale,
        );

        // Equilibrium quality by the book's Def. 6.1: each player's exact deviation
        // gain, in floating point, divided by that player's payoff range.
        let eta_equilibrium = Self::calculate_eta_def_6_1(
            &input.payoffs,
            &input.action_sizes,
            &input.strategies,
            input.scale,
        );

        NashOutput::valid(epsilon_vector, eta_equilibrium)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validation_zero_scale() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![vec![1, 0, 0, 1], vec![1, 0, 0, 1]],
            strategies: vec![vec![50, 50], vec![50, 50]],
            scale: 0, // Invalid
        };

        let output = motor.evaluate(&input);
        assert!(!output.valid);
        assert_eq!(output.score, 0.0);
    }

    #[test]
    fn test_validation_too_many_players() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 15, // Exceeds MAX_PLAYERS
            action_sizes: vec![2; 15],
            payoffs: vec![vec![1; 32768]; 15],
            strategies: vec![vec![50, 50]; 15],
            scale: 100,
        };

        let output = motor.evaluate(&input);
        assert!(!output.valid);
        assert!(output.validation_error.unwrap().contains("Too many players"));
    }

    #[test]
    fn test_validation_payoff_too_large() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![
                vec![1, 0, 0, 10_000_000_000_000i64], // Exceeds MAX_PAYOFF_MAGNITUDE
                vec![1, 0, 0, 1],
            ],
            strategies: vec![vec![50, 50], vec![50, 50]],
            scale: 100,
        };

        let output = motor.evaluate(&input);
        assert!(!output.valid);
        assert!(output.validation_error.unwrap().contains("Payoff too large"));
    }

    #[test]
    fn test_validation_dimension_mismatch() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2, 2], // Wrong: 3 sizes for 2 players
            payoffs: vec![vec![1, 0, 0, 1], vec![1, 0, 0, 1]],
            strategies: vec![vec![50, 50], vec![50, 50]],
            scale: 100,
        };

        let output = motor.evaluate(&input);
        assert!(!output.valid);
    }

    #[test]
    fn test_symmetric_game_equilibrium() {
        let motor = NashMotor::new();

        // Coordination game: (A,A)=1, (A,B)=0, (B,A)=0, (B,B)=1
        // Both playing A is a Nash equilibrium
        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![
                vec![1, 0, 0, 1], // Player 0
                vec![1, 0, 0, 1], // Player 1
            ],
            strategies: vec![
                vec![100, 0], // Player 0: 100% A
                vec![100, 0], // Player 1: 100% A
            ],
            scale: 100,
        };

        let output = motor.evaluate(&input);

        assert!(output.valid);
        // At Nash equilibrium, no player has incentive to deviate
        assert!(output.epsilon_vector.iter().all(|&e| e == 0));
        assert!((output.eta_equilibrium - 1.0).abs() < 1e-10);
        assert!(!output.was_clamped);
    }

    #[test]
    fn test_prisoners_dilemma_equilibrium() {
        let motor = NashMotor::new();

        // Prisoner's Dilemma: (C,C)=(-1,-1), (C,D)=(-3,0), (D,C)=(0,-3), (D,D)=(-2,-2)
        // Both playing D is the unique Nash equilibrium
        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![
                vec![-1, -3, 0, -2], // Player 0: C=0, D=1
                vec![-1, 0, -3, -2], // Player 1: C=0, D=1
            ],
            strategies: vec![
                vec![0, 100], // Player 0: 100% Defect
                vec![0, 100], // Player 1: 100% Defect
            ],
            scale: 100,
        };

        let output = motor.evaluate(&input);

        assert!(output.valid);
        // At Nash equilibrium (D,D), no player benefits from switching to C
        assert!(output.epsilon_vector.iter().all(|&e| e == 0));
    }

    #[test]
    fn test_motor_determinism() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![vec![1, 0, 0, 1], vec![1, 0, 0, 1]],
            strategies: vec![vec![50, 50], vec![50, 50]],
            scale: 100,
        };

        let output1 = motor.evaluate(&input);
        let output2 = motor.evaluate(&input.clone());

        assert!((output1.score - output2.score).abs() < 1e-10);
    }

    #[test]
    fn test_score_bounds() {
        let motor = NashMotor::new();

        let input = NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![vec![5, -10, -10, 5], vec![5, -10, -10, 5]],
            strategies: vec![vec![75, 25], vec![25, 75]],
            scale: 100,
        };

        let output = motor.evaluate(&input);

        assert!(output.valid);
        assert!(output.score >= 0.0);
        assert!(output.score <= 1.0);
    }

    fn factory_supplier(offset: i64, mult: i64, strategies: Vec<Vec<u64>>, scale: u64) -> NashInput {
        // Book, Cap. 6: (Factory, Supplier) = Trust/Stock × Comply/Delay
        // (8,7) (2,9) / (6,5) (5,4)
        let a = [8, 2, 6, 5];
        let b = [7, 9, 5, 4];
        NashInput {
            num_players: 2,
            action_sizes: vec![2, 2],
            payoffs: vec![
                a.iter().map(|x| mult * x + offset).collect(),
                b.iter().map(|x| mult * x + offset).collect(),
            ],
            strategies,
            scale,
        }
    }

    #[test]
    fn test_def_6_1_book_example() {
        // (Trust, Comply): supplier gains 2 by delaying, R_S = 5, so d̄ = 0.2, η = 0.8
        let out = NashMotor::new().evaluate(&factory_supplier(0, 1, vec![vec![1, 0], vec![1, 0]], 1));
        assert!((out.eta_equilibrium - 0.8).abs() < 1e-12);
        assert_eq!(out.epsilon_vector, vec![0, 2]);
    }

    #[test]
    fn test_def_6_1_affine_invariance() {
        // Props. 6.2 and 6.3: unit and origin of the payoffs do not change η
        let base = NashMotor::new().evaluate(&factory_supplier(0, 1, vec![vec![1, 0], vec![1, 0]], 1));
        let moved = NashMotor::new().evaluate(&factory_supplier(100, 10, vec![vec![1, 0], vec![1, 0]], 1));
        assert!((base.eta_equilibrium - moved.eta_equilibrium).abs() < 1e-12);
    }

    #[test]
    fn test_mixed_equilibrium_is_exact() {
        // F39: (1/3 Trust, 3/5 Comply) is the only equilibrium, η = 1
        let out = NashMotor::new().evaluate(&factory_supplier(0, 1, vec![vec![5, 10], vec![9, 6]], 15));
        assert!((out.eta_equilibrium - 1.0).abs() < 1e-12);
        // Rounded to 0.333 the profile is no longer an equilibrium: the supplier
        // gains 0.0004 by deviating, which η now sees (d̄ = 0.0004 / 5 / 2)
        let out = NashMotor::new().evaluate(&factory_supplier(0, 1, vec![vec![333, 667], vec![600, 400]], 1000));
        assert!((out.eta_equilibrium - (1.0 - 0.0004 / 5.0 / 2.0)).abs() < 1e-9);
    }
}

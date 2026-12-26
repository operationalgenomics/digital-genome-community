//! --------------------------
//! INFORMATION
//! --------------------------
//! Title: Craft Performance Formula
//! Author: Carlos Eduardo Favini
//! Date: 2025-01-02
//! Version: 1.2.0
//! Description: The Craft Performance (CP) formula, aligned with the book
//!              "O Genoma Digital: fundamentos matemáticos" (Defs. 1.10 and 1.11):
//!              CP_del = M_P × M_C × M_N           (deliberative, absolute veto)
//!              CP(h)  = CP_del × ((1 − ρ) + ρ M_M) (Meristic is consultative)
//!              Implements the non-compensatory principle with absolute veto
//!              for the three deliberative motors.
//! Layer: Community
//! Dependencies: motors
//! Affected Components: hierarchy/dna, selection
//!
//! --------------------------
//! ZERO ONTOLÓGICO (v0.8.5 - Sanitização VC-001)
//! --------------------------
//! Decisão Humana Canônica:
//! "Zero é estado ontológico, não numérico. Qualquer mecanismo de threshold é rejeitado."
//!
//! Regra Constitucional:
//! ∀i ∈ {P, C, N}: M_i = 0 ⟹ CP = 0   (M_M is consultative: book, F47)
//!
//! Implementação:
//! - Motor com score EXATAMENTE 0.0 dispara veto absoluto
//! - Não há threshold - zero é zero
//! - CP = 0.0 quando qualquer motor = 0.0
//!
//! Histórico:
//! - v0.2.0: VETO_THRESHOLD = 1e-15 (threshold numérico)
//! - v0.8.5: Corrigido para zero ontológico (== 0.0)
//!
//! --------------------------
//! CHANGE LOG
//! --------------------------
//! 2025-01-02 - Carlos Eduardo Favini - Initial creation
//! 2025-01-02 - Carlos Eduardo Favini - Canonical veto threshold
//! 2025-01-02 - Carlos Eduardo Favini - Added was_clamped signaling (v0.2.0)
//! 2025-01-02 - Carlos Eduardo Favini - Formal VETO_THRESHOLD documentation (v0.2.0)
//! 2026-12-26 - Aligned with the book: Defs. 1.10/1.11, consultative M_M, G₃ decision
//! --------------------------

use serde::{Deserialize, Serialize};


/// # Decisão Canônica (v0.8.5)
/// "Zero é estado ontológico, não numérico. Qualquer mecanismo de threshold é rejeitado."
///
/// # Regra Atual
/// Motor com score EXATAMENTE 0.0 dispara veto absoluto.
/// Comparação usa `== 0.0`, não `< threshold`.
///
/// # Compatibilidade
/// Esta constante é mantida apenas para compatibilidade com código legado.
/// Novo código deve comparar diretamente com `== 0.0`.
pub const VETO_THRESHOLD: f64 = 0.0;

/// Default weight ρ of the consultative Meristic motor in CP(h) (book, Cap. 7.5:
/// 15% as the working value, 30% as the maximum).
pub const RHO_DEFAULT: f64 = 0.15;

/// G₃ threshold for approval (book, Prop. 2.6, proposed default).
pub const G3_APPROVE: f64 = 0.85;

/// G₃ threshold below which the action is rejected (book, Prop. 2.6, proposed default).
pub const G3_REVIEW: f64 = 0.60;

/// Decision taken from CP_del on the G₃ scale.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Decision {
    /// G₃ ≥ 0.85.
    Approve,
    /// 0.60 ≤ G₃ < 0.85.
    Review,
    /// G₃ < 0.60.
    Reject,
}

/// Craft Performance (CP) calculator.
///
/// The formula CP = M_P × M_N × M_C × M_M implements the
/// non-compensatory principle: if any motor is zero, CP is vetoed.
///
/// # Constitutional Rule (v0.8.5)
/// Motor com score EXATAMENTE 0.0 dispara VETO ABSOLUTO.
/// Zero é estado ontológico, não numérico.
///
/// # Interpretation
/// - CP ≈ 1.0: Near-perfect coherence (Platonic ideal - unreachable)
/// - CP > 0.0: Viable DNA
/// - CP = 0.0: VETO - DNA is rejected
#[derive(Debug, Clone, Copy)]
pub struct CraftPerformance;

/// Result type for CP calculation.
#[derive(Debug, Clone, PartialEq)]
pub enum CpResult {
    /// Valid CP value.
    Valid {
        /// The computed CP value.
        value: f64,
        /// Whether the value was clamped to [0, 1].
        was_clamped: bool,
        /// Original value before clamping (if clamped).
        unclamped_value: Option<f64>,
    },
    /// Vetoed due to low value.
    Vetoed {
        /// The computed CP value (below threshold).
        value: f64,
        /// Which motor(s) caused the veto.
        cause: VetoCause,
    },
    /// Invalid input (NaN, negative, or > 1).
    Invalid {
        /// Description of the invalidity.
        reason: InvalidReason,
        /// Which motor had invalid input.
        source: Option<VetoCause>,
    },
}

/// Reason for veto.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VetoCause {
    /// Praxeological motor below threshold.
    Praxeological,
    /// Nash motor below threshold.
    Nash,
    /// Chaotic motor below threshold.
    Chaotic,
    /// Meristic motor below threshold.
    Meristic,
    /// Multiple motors below threshold.
    Multiple,
    /// Final CP below threshold (product of valid inputs).
    FinalProduct,
}

/// Reason for invalid input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidReason {
    /// Input is NaN.
    NaN,
    /// Input is negative.
    Negative,
    /// Input is greater than 1.
    GreaterThanOne,
    /// Input is infinite.
    Infinite,
}


impl CraftPerformance {
    /// Validates a single motor score.
    fn validate_score(score: f64) -> Result<f64, InvalidReason> {
        if score.is_nan() {
            Err(InvalidReason::NaN)
        } else if score.is_infinite() {
            Err(InvalidReason::Infinite)
        } else if score < 0.0 {
            Err(InvalidReason::Negative)
        } else if score > 1.0 {
            Err(InvalidReason::GreaterThanOne)
        } else {
            Ok(score)
        }
    }

    /// Calculates CP from individual motor scores with full validation.
    ///
    /// # Arguments
    /// * `m_p` - Praxeological motor score [0, 1]
    /// * `m_n` - Nash motor score [0, 1]
    /// * `m_c` - Chaotic motor score [0, 1]
    /// * `m_m` - Meristic motor score [0, 1]
    ///
    /// # Returns
    /// CpResult indicating valid CP, veto, or invalid input.
    pub fn calculate(m_p: f64, m_n: f64, m_c: f64, m_m: f64) -> CpResult {
        Self::calculate_with_rho(m_p, m_n, m_c, m_m, RHO_DEFAULT)
    }

    /// Deliberative CP (Def. 1.10 of the book): CP_del = M_P × M_C × M_N.
    ///
    /// The three deliberative motors keep the absolute veto: any of them at
    /// exactly 0.0 makes CP_del = 0.0.
    pub fn deliberative(m_p: f64, m_n: f64, m_c: f64) -> f64 {
        m_p * m_c * m_n
    }

    /// CP with the consultative Meristic motor (Def. 1.11 of the book):
    /// CP(h) = CP_del × ((1 − ρ) + ρ × M_M), with ρ ∈ [0, 1].
    ///
    /// M_M = 0 does not veto: it lowers CP to (1 − ρ) × CP_del (Prop. 7.1).
    /// ρ outside [0, 1] or NaN returns `Invalid`.
    pub fn calculate_with_rho(m_p: f64, m_n: f64, m_c: f64, m_m: f64, rho: f64) -> CpResult {
        // Validate all inputs
        let validated = [
            (Self::validate_score(m_p), VetoCause::Praxeological),
            (Self::validate_score(m_n), VetoCause::Nash),
            (Self::validate_score(m_c), VetoCause::Chaotic),
            (Self::validate_score(m_m), VetoCause::Meristic),
        ];

        // Check for invalid inputs
        for (result, cause) in &validated {
            if let Err(reason) = result {
                return CpResult::Invalid {
                    reason: *reason,
                    source: Some(*cause),
                };
            }
        }
        if let Err(reason) = Self::validate_score(rho) {
            return CpResult::Invalid { reason, source: Some(VetoCause::Meristic) };
        }

        // Individual vetoes come only from the deliberative motors (zero ontológico: == 0.0).
        // The Meristic motor is consultative (F47, Prop. 7.1) and never vetoes.
        let vetoed_motors: Vec<VetoCause> = validated[..3]
            .iter()
            .filter_map(|(result, cause)| match result {
                Ok(score) if *score == 0.0 => Some(*cause),
                _ => None,
            })
            .collect();

        let cp_del = Self::deliberative(m_p, m_n, m_c);
        let cp = cp_del * ((1.0 - rho) + rho * m_m);

        if !vetoed_motors.is_empty() {
            let cause = if vetoed_motors.len() == 1 {
                vetoed_motors[0]
            } else {
                VetoCause::Multiple
            };
            return CpResult::Vetoed { value: cp, cause };
        }

        // Zero ontológico: CP EXATAMENTE 0.0 dispara veto
        if cp == 0.0 {
            return CpResult::Vetoed {
                value: cp,
                cause: VetoCause::FinalProduct,
            };
        }

        // Check if clamping is needed (should be rare with validated inputs)
        let needs_clamping = !(0.0..=1.0).contains(&cp);
        let final_cp = if needs_clamping { cp.clamp(0.0, 1.0) } else { cp };

        CpResult::Valid {
            value: final_cp,
            was_clamped: needs_clamping,
            unclamped_value: if needs_clamping { Some(cp) } else { None },
        }
    }

    /// Approval decision on the scale of the three deliberative motors
    /// (Prop. 2.6 of the book, proposed default): G₃ = CP_del^(1/3).
    /// G₃ ≥ 0.85 approves, 0.60 ≤ G₃ < 0.85 goes to review, below rejects.
    pub fn decide(cp_del: f64) -> Decision {
        let g3 = cp_del.max(0.0).cbrt();
        if g3 >= G3_APPROVE {
            Decision::Approve
        } else if g3 >= G3_REVIEW {
            Decision::Review
        } else {
            Decision::Reject
        }
    }

    /// Simplified calculation returning just the numeric value.
    /// Returns 0.0 for vetoed or invalid inputs.
    pub fn calculate_value(m_p: f64, m_n: f64, m_c: f64, m_m: f64) -> f64 {
        match Self::calculate(m_p, m_n, m_c, m_m) {
            CpResult::Valid { value, .. } => value,
            CpResult::Vetoed { .. } => 0.0,
            CpResult::Invalid { .. } => 0.0,
        }
    }

    /// Calculates CP from a MotorScoreSet.
    pub fn from_scores(scores: &MotorScoreSet) -> CpResult {
        Self::calculate(
            scores.praxeological,
            scores.nash,
            scores.chaotic,
            scores.meristic,
        )
    }

    /// Checks if any motor has zero score (absolute veto).
    /// 
    /// # Zero Ontológico (v0.8.5)
    /// Score EXATAMENTE 0.0 dispara veto absoluto.
    /// The Meristic motor is consultative (book, F47) and is not a veto source;
    /// `m_m` is kept in the signature for compatibility.
    pub fn has_veto(m_p: f64, m_n: f64, m_c: f64, _m_m: f64) -> bool {
        m_p == 0.0 || m_n == 0.0 || m_c == 0.0
    }

    /// Identifies which motor(s) have zero score (veto triggers).
    /// 
    /// # Zero Ontológico (v0.8.5)
    /// Score EXATAMENTE 0.0 dispara veto absoluto.
    pub fn veto_sources(m_p: f64, m_n: f64, m_c: f64, _m_m: f64) -> Vec<&'static str> {
        let mut sources = Vec::new();
        if m_p == 0.0 {
            sources.push("Praxeological");
        }
        if m_n == 0.0 {
            sources.push("Nash");
        }
        if m_c == 0.0 {
            sources.push("Chaotic");
        }
        sources
    }

    /// Threshold numérico foi substituído por comparação direta == 0.0.
    /// Esta função é mantida apenas para compatibilidade.
    pub const fn threshold() -> f64 {
        VETO_THRESHOLD
    }
}

/// Complete set of motor scores.
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct MotorScoreSet {
    /// Praxeological motor score (M_P).
    pub praxeological: f64,

    /// Nash motor score (M_N).
    pub nash: f64,

    /// Chaotic motor score (M_C).
    pub chaotic: f64,

    /// Meristic motor score (M_M).
    pub meristic: f64,
}

impl MotorScoreSet {
    /// Creates a new motor score set with validation.
    ///
    /// Scores are clamped to [0, 1] range.
    /// For strict validation, use `try_new`.
    pub fn new(praxeological: f64, nash: f64, chaotic: f64, meristic: f64) -> Self {
        Self {
            praxeological: praxeological.clamp(0.0, 1.0),
            nash: nash.clamp(0.0, 1.0),
            chaotic: chaotic.clamp(0.0, 1.0),
            meristic: meristic.clamp(0.0, 1.0),
        }
    }

    /// Creates a new motor score set with strict validation.
    ///
    /// Returns None if any score is outside [0, 1] or is NaN/Infinite.
    pub fn try_new(praxeological: f64, nash: f64, chaotic: f64, meristic: f64) -> Option<Self> {
        let validate = |s: f64| !s.is_nan() && !s.is_infinite() && (0.0..=1.0).contains(&s);

        if validate(praxeological) && validate(nash) && validate(chaotic) && validate(meristic) {
            Some(Self {
                praxeological,
                nash,
                chaotic,
                meristic,
            })
        } else {
            None
        }
    }

    /// Calculates the Craft Performance for this score set.
    pub fn craft_performance(&self) -> CpResult {
        CraftPerformance::from_scores(self)
    }

    /// Returns the numeric CP value (0.0 if vetoed/invalid).
    pub fn cp_value(&self) -> f64 {
        CraftPerformance::calculate_value(
            self.praxeological,
            self.nash,
            self.chaotic,
            self.meristic,
        )
    }

    /// Checks if this score set triggers a veto.
    pub fn is_vetoed(&self) -> bool {
        CraftPerformance::has_veto(
            self.praxeological,
            self.nash,
            self.chaotic,
            self.meristic,
        )
    }

    /// Returns the minimum score among all motors.
    pub fn min_score(&self) -> f64 {
        self.praxeological
            .min(self.nash)
            .min(self.chaotic)
            .min(self.meristic)
    }

    /// Returns the motor with the lowest score.
    pub fn weakest_motor(&self) -> (&'static str, f64) {
        let mut min = ("Praxeological", self.praxeological);

        if self.nash < min.1 {
            min = ("Nash", self.nash);
        }
        if self.chaotic < min.1 {
            min = ("Chaotic", self.chaotic);
        }
        if self.meristic < min.1 {
            min = ("Meristic", self.meristic);
        }

        min
    }
}

impl Default for MotorScoreSet {
    fn default() -> Self {
        // Default to zero scores (will be vetoed)
        Self {
            praxeological: 0.0,
            nash: 0.0,
            chaotic: 0.0,
            meristic: 0.0,
        }
    }
}

/// Result of a Craft Performance evaluation.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CraftPerformanceResult {
    /// Individual motor scores.
    pub scores: MotorScoreSet,

    /// Final Craft Performance value (0.0 if vetoed/invalid).
    pub cp: f64,

    /// Whether a veto was triggered.
    pub vetoed: bool,

    /// Motors that caused the veto (if any).
    pub veto_sources: Vec<String>,

    /// Whether the input was valid.
    pub valid: bool,

    /// Whether the CP value was clamped.
    pub was_clamped: bool,
}

impl CraftPerformanceResult {
    /// Creates a new CP result from motor scores.
    pub fn from_scores(scores: MotorScoreSet) -> Self {
        let result = scores.craft_performance();

        match result {
            CpResult::Valid { value, was_clamped, .. } => Self {
                scores,
                cp: value,
                vetoed: false,
                veto_sources: Vec::new(),
                valid: true,
                was_clamped,
            },
            CpResult::Vetoed { value: _, cause: _ } => {
                let sources = CraftPerformance::veto_sources(
                    scores.praxeological,
                    scores.nash,
                    scores.chaotic,
                    scores.meristic,
                )
                .iter()
                .map(|s| s.to_string())
                .collect();

                Self {
                    scores,
                    cp: 0.0,
                    vetoed: true,
                    veto_sources: sources,
                    valid: true,
                    was_clamped: false,
                }
            }
            CpResult::Invalid { .. } => Self {
                scores,
                cp: 0.0,
                vetoed: false,
                veto_sources: Vec::new(),
                valid: false,
                was_clamped: false,
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_perfect_scores() {
        let result = CraftPerformance::calculate(1.0, 1.0, 1.0, 1.0);
        assert!(matches!(result, CpResult::Valid { .. }));
        match result {
            CpResult::Valid { value, was_clamped, .. } => {
                assert!((value - 1.0).abs() < 1e-10);
                assert!(!was_clamped);
            }
            _ => panic!("Expected Valid result"),
        }
    }

    #[test]
    fn test_veto_exact_zero() {
        let result = CraftPerformance::calculate(1.0, 0.0, 1.0, 1.0);
        assert!(matches!(result, CpResult::Vetoed { cause: VetoCause::Nash, .. }));
    }

    #[test]
    fn test_small_but_non_zero_is_valid() {
       let result = CraftPerformance::calculate(1.0, 1e-16, 1.0, 1.0);
        assert!(matches!(result, CpResult::Valid { .. }));
    }

    #[test]
    fn test_valid_near_threshold() {
        // Just above threshold should be valid
        let result = CraftPerformance::calculate(1.0, 1.0, 1.0, 1e-14);
        assert!(matches!(result, CpResult::Valid { .. }));
    }

    #[test]
    fn test_invalid_nan() {
        let result = CraftPerformance::calculate(1.0, f64::NAN, 1.0, 1.0);
        match result {
            CpResult::Invalid { reason, source } => {
                assert_eq!(reason, InvalidReason::NaN);
                assert_eq!(source, Some(VetoCause::Nash));
            }
            _ => panic!("Expected Invalid result"),
        }
    }

    #[test]
    fn test_invalid_negative() {
        let result = CraftPerformance::calculate(1.0, -0.5, 1.0, 1.0);
        assert!(matches!(result, CpResult::Invalid { reason: InvalidReason::Negative, .. }));
    }

    #[test]
    fn test_invalid_greater_than_one() {
        let result = CraftPerformance::calculate(1.0, 1.5, 1.0, 1.0);
        assert!(matches!(result, CpResult::Invalid { reason: InvalidReason::GreaterThanOne, .. }));
    }

    #[test]
    fn test_veto_sources() {
        let sources = CraftPerformance::veto_sources(0.0, 1.0, 0.0, 1.0);
        assert_eq!(sources.len(), 2);
        assert!(sources.contains(&"Praxeological"));
        assert!(sources.contains(&"Chaotic"));
    }

    #[test]
    fn test_score_set() {
        let scores = MotorScoreSet::new(0.8, 0.7, 0.9, 0.6);
        let cp = scores.cp_value();

        // CP(h) = (0.8 × 0.7 × 0.9) × (0.85 + 0.15 × 0.6) = 0.504 × 0.94 = 0.47376
        assert!((cp - 0.47376).abs() < 1e-10);

        let (weakest, value) = scores.weakest_motor();
        assert_eq!(weakest, "Meristic");
        assert!((value - 0.6).abs() < 1e-10);
    }

    #[test]
    fn test_threshold_value_compat() {
        assert_eq!(CraftPerformance::threshold(), 0.0);
        assert_eq!(VETO_THRESHOLD, 0.0);
    }


    #[test]
    fn test_zero_ontologico_veto() {
        // v0.8.5: Zero ontológico - score EXATAMENTE 0.0 dispara veto
        let result = CraftPerformance::calculate(0.8, 0.0, 0.7, 0.9);
        assert!(matches!(result, CpResult::Vetoed { .. }));
        
        // Valor muito pequeno mas não zero NÃO dispara veto
        let result = CraftPerformance::calculate(0.8, 1e-20, 0.7, 0.9);
        assert!(matches!(result, CpResult::Valid { .. }));
    }

    #[test]
    fn test_try_new_validation() {
        // Valid
        assert!(MotorScoreSet::try_new(0.5, 0.5, 0.5, 0.5).is_some());
        // Invalid - negative
        assert!(MotorScoreSet::try_new(-0.1, 0.5, 0.5, 0.5).is_none());
        // Invalid - > 1
        assert!(MotorScoreSet::try_new(0.5, 1.1, 0.5, 0.5).is_none());
        // Invalid - NaN
        assert!(MotorScoreSet::try_new(0.5, f64::NAN, 0.5, 0.5).is_none());
    }

    #[test]
    fn test_was_clamped_in_result() {
        let scores = MotorScoreSet::new(0.8, 0.7, 0.9, 0.6);
        let result = CraftPerformanceResult::from_scores(scores);
        
        assert!(result.valid);
        assert!(!result.vetoed);
        assert!(!result.was_clamped);
    }

    #[test]
    fn test_meristic_is_consultative() {
        // Book, F47 and Prop. 7.1: M_M = 0 lowers CP to (1 − ρ) CP_del, it does not veto.
        let cp_del = 0.9 * 0.8 * 0.7;
        match CraftPerformance::calculate(0.9, 0.8, 0.7, 0.0) {
            CpResult::Valid { value, .. } => assert!((value - 0.85 * cp_del).abs() < 1e-12),
            other => panic!("expected Valid, got {:?}", other),
        }
        let full = CraftPerformance::calculate_value(0.9, 0.8, 0.7, 1.0);
        assert!((full - cp_del).abs() < 1e-12);
        // Book example: ρ = 0.3, CP_del = 0.6, M_M = 0 gives 0.42
        let v = CraftPerformance::calculate_with_rho(1.0, 0.6, 1.0, 0.0, 0.3);
        assert!(matches!(v, CpResult::Valid { value, .. } if (value - 0.42).abs() < 1e-12));
    }

    #[test]
    fn test_deliberative_veto_still_absolute() {
        for (p, n, c) in [(0.0, 0.5, 0.5), (0.5, 0.0, 0.5), (0.5, 0.5, 0.0)] {
            assert!(matches!(CraftPerformance::calculate(p, n, c, 1.0), CpResult::Vetoed { .. }));
        }
    }

    #[test]
    fn test_invalid_rho() {
        assert!(matches!(
            CraftPerformance::calculate_with_rho(0.5, 0.5, 0.5, 0.5, 1.5),
            CpResult::Invalid { .. }
        ));
    }

    #[test]
    fn test_g3_decision() {
        // Book, Prop. 2.6: ideal scenario CP_del = 0.92 × 0.88 × 0.85 = 0.688, G₃ = 0.883
        assert_eq!(CraftPerformance::decide(0.92 * 0.88 * 0.85), Decision::Approve);
        assert_eq!(CraftPerformance::decide(0.85_f64.powi(3)), Decision::Approve);
        assert_eq!(CraftPerformance::decide(0.6139), Decision::Review);
        assert_eq!(CraftPerformance::decide(0.216), Decision::Review);
        assert_eq!(CraftPerformance::decide(0.165), Decision::Reject);
    }
}

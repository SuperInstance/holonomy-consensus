//! INT8-saturated constraint boundaries for holonomy consensus
//!
//! A deviation is compared with a bound given in thousandths. The value
//! reported back is saturated to the INT8 range [-127, 127].

/// INT8 saturation: clamp to [-127, 127]
/// The result is always in [-127, 127].
#[inline]
pub fn sat8(v: i32) -> i32 {
    v.clamp(-127, 127)
}

/// Constraint bounds for holonomy deviation
#[derive(Clone, Copy, Debug)]
pub struct HolonomyBounds {
    /// Maximum allowed deviation from identity (×1000 for INT8 scaling)
    pub max_deviation: i32,
    /// Maximum number of cycles before recheck
    pub max_cycle_age: i32,
    /// Minimum number of agreeing cycles for consensus
    pub min_agreement: i32,
}

impl Default for HolonomyBounds {
    fn default() -> Self {
        Self {
            max_deviation: 10,  // 0.01 (×1000) — very tight for safety
            max_cycle_age: 100, // recheck after 100 cycles
            min_agreement: 7,   // need 7/12 agreeing neighbors (Laman threshold)
        }
    }
}

/// Result of constraint checking a holonomy cycle
#[derive(Clone, Copy, Debug)]
pub struct ConstraintResult {
    /// True if all constraints satisfied
    pub pass: bool,
    /// Bit mask of which constraints failed
    pub error_mask: u32,
    /// Saturated deviation value
    pub deviation: i32,
}

impl ConstraintResult {
    /// Check a holonomy deviation against bounds
    pub fn check(deviation: f64, bounds: &HolonomyBounds) -> Self {
        // Scale to thousandths
        let thousandths = deviation * 1000.0;
        // NaN counts as the worst case.
        let scaled = if thousandths.is_nan() {
            i32::MAX
        } else {
            thousandths as i32
        };
        let sat_dev = sat8(scaled);

        let mut mask = 0u32;
        let mut pass = true;

        // Check 1: deviation within bounds, before any rounding
        let within = thousandths.abs() <= f64::from(bounds.max_deviation);
        if !within {
            mask |= 0x01;
            pass = false;
        }

        // Check 2: saturation warning (information loss)
        if scaled != sat_dev {
            mask |= 0x02;
        }

        ConstraintResult {
            pass,
            error_mask: mask,
            deviation: sat_dev,
        }
    }

    /// Batch check multiple deviations
    pub fn check_batch(deviations: &[f64], bounds: &HolonomyBounds) -> Vec<Self> {
        deviations.iter().map(|d| Self::check(*d, bounds)).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_sat8_identity() {
        assert_eq!(sat8(0), 0);
        assert_eq!(sat8(127), 127);
        assert_eq!(sat8(-127), -127);
    }

    #[test]
    fn test_sat8_clamp() {
        assert_eq!(sat8(128), 127);
        assert_eq!(sat8(-128), -127);
        assert_eq!(sat8(1000), 127);
        assert_eq!(sat8(-1000), -127);
    }

    #[test]
    fn test_sat8_negation_symmetry() {
        // sat8(-n) = -sat8(n)
        assert_eq!(sat8(-128), -sat8(128));
        assert_eq!(sat8(-200), -sat8(200));
        assert_eq!(sat8(-50), -sat8(50));
    }

    #[test]
    fn test_sat8_monotonicity() {
        // a ≤ b → sat8(a) ≤ sat8(b)
        assert!(sat8(-200) <= sat8(-100));
        assert!(sat8(-100) <= sat8(0));
        assert!(sat8(0) <= sat8(100));
        assert!(sat8(100) <= sat8(200));
    }

    #[test]
    fn test_constraint_pass() {
        let bounds = HolonomyBounds::default();
        let result = ConstraintResult::check(0.005, &bounds); // 5 → within 10
        assert!(result.pass);
        assert_eq!(result.error_mask, 0);
        assert_eq!(result.deviation, 5);
    }

    #[test]
    fn test_constraint_fail() {
        let bounds = HolonomyBounds::default();
        let result = ConstraintResult::check(0.015, &bounds); // 15 → exceeds 10
        assert!(!result.pass);
        assert_ne!(result.error_mask & 0x01, 0);
    }

    #[test]
    fn test_constraint_saturation_warning() {
        let bounds = HolonomyBounds::default();
        let result = ConstraintResult::check(0.5, &bounds); // 500 → sat8 → 127
        assert!(!result.pass);
        assert_ne!(result.error_mask & 0x02, 0); // saturation warning
        assert_eq!(result.deviation, 127);
    }

    #[test]
    fn test_batch_check() {
        let bounds = HolonomyBounds::default();
        let deviations = [0.001, 0.005, 0.015, 0.5];
        let results = ConstraintResult::check_batch(&deviations, &bounds);

        assert!(results[0].pass); // 1 → within 10
        assert!(results[1].pass); // 5 → within 10
        assert!(!results[2].pass); // 15 → exceeds 10
        assert!(!results[3].pass); // 500 → saturated to 127
    }

    #[test]
    fn test_addition_closed() {
        // sat8(a) + sat8(b) is well-defined (via saturation)
        assert_eq!(sat8(sat8(100) + sat8(100)), 127);
        assert_eq!(sat8(sat8(-100) + sat8(-100)), -127);
    }
}

//! Conversions from floats to integers.

/// Two to the power 127, the least `f64` above every `i128`.
const I128_END: f64 = 1.701_411_834_604_692_3e38;

/// Returns the integer a float equals exactly, or `None` when the float is
/// not finite, has a fraction, or lies outside the range of `i128`.
pub(crate) fn truncate_f64_to_i128(value: f64) -> Option<i128> {
    if !value.is_finite() || value.fract() != 0.0_f64 {
        return None;
    }
    if value < -I128_END || value >= I128_END {
        return None;
    }
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        reason = "float to integer: value is finite, integral and lies in -2^127..2^127, checked above"
    )]
    let integer = value as i128;
    Some(integer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncate_f64_to_i128_returns_an_integral_float() {
        assert_eq!(truncate_f64_to_i128(256.0), Some(256));
        assert_eq!(truncate_f64_to_i128(-0.0), Some(0));
    }

    #[test]
    fn truncate_f64_to_i128_rejects_a_fraction_and_the_non_finite_values() {
        for value in [0.5_f64, f64::NAN, f64::INFINITY, f64::NEG_INFINITY, I128_END] {
            assert_eq!(truncate_f64_to_i128(value), None, "{value}");
        }
    }

    #[test]
    fn truncate_f64_to_i128_accepts_the_least_i128() {
        assert_eq!(truncate_f64_to_i128(-I128_END), Some(i128::MIN));
    }
}

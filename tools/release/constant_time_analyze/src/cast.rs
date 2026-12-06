//! The conversions between integers and floats that `From` does not provide.

use crate::RunError;

/// Two to the power 64, the least `f64` above every `usize`.
const USIZE_END: f64 = 18_446_744_073_709_552_000.0;

const _: () = assert!(
    usize::BITS <= u64::BITS,
    "lengths are widened to u64; a wider usize would be truncated"
);

const _: () =
    assert!(usize::BITS == u64::BITS, "USIZE_END is two to the power of the width of usize");

/// Widens an in-memory length to `u64`.
pub(crate) const fn widen_usize_to_u64(len: usize) -> u64 {
    #[expect(
        clippy::as_conversions,
        reason = "const fn: `From` is not callable here, and usize is at most 64 bits wide, asserted above"
    )]
    let wide = len as u64;
    wide
}

/// The `f64` nearest to `value`, ties to even: Python's `float(int)`.
pub(crate) const fn round_u64_to_f64(value: u64) -> f64 {
    #[expect(
        clippy::as_conversions,
        clippy::cast_precision_loss,
        reason = "integer to float: IEEE 754 rounding to nearest, ties to even, is the result"
    )]
    let float = value as f64;
    float
}

/// The integer part of `value`, a fraction dropped toward zero: Python's `int(float)`.
pub(crate) fn truncate_f64_to_usize(value: f64) -> Result<usize, RunError> {
    if value.is_nan() {
        return Err(RunError::InvalidFloat);
    }
    if value <= -1.0_f64 || value >= USIZE_END {
        return Err(RunError::IntegerOverflow);
    }
    #[expect(
        clippy::as_conversions,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "float to integer: value is not NaN and lies above -1 and below 2^64, checked above"
    )]
    let integer = value as usize;
    Ok(integer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_u64_to_f64_rounds_to_even_above_two_to_the_53() {
        assert_eq!(
            round_u64_to_f64((1 << 53) + 1).to_bits(),
            9_007_199_254_740_992.0_f64.to_bits()
        );
        assert_eq!(
            round_u64_to_f64((1 << 53) + 3).to_bits(),
            9_007_199_254_740_996.0_f64.to_bits()
        );
        assert_eq!(round_u64_to_f64(u64::MAX).to_bits(), USIZE_END.to_bits());
    }

    #[test]
    fn truncate_f64_to_usize_drops_the_fraction() {
        assert!(matches!(truncate_f64_to_usize(199_000.999_999), Ok(199_000)));
        assert!(matches!(truncate_f64_to_usize(-0.5), Ok(0)));
    }

    #[test]
    fn truncate_f64_to_usize_accepts_the_largest_float_below_two_to_the_64() {
        let largest = f64::from_bits(USIZE_END.to_bits() - 1);
        assert!(matches!(truncate_f64_to_usize(largest), Ok(18_446_744_073_709_549_568)));
    }

    #[test]
    fn truncate_f64_to_usize_rejects_two_to_the_64() {
        assert!(matches!(truncate_f64_to_usize(USIZE_END), Err(RunError::IntegerOverflow)));
    }

    #[test]
    fn truncate_f64_to_usize_rejects_minus_one() {
        assert!(matches!(truncate_f64_to_usize(-1.0), Err(RunError::IntegerOverflow)));
    }

    #[test]
    fn truncate_f64_to_usize_rejects_nan() {
        assert!(matches!(truncate_f64_to_usize(f64::NAN), Err(RunError::InvalidFloat)));
    }
}

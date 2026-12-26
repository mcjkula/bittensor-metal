//! Arithmetic on ML-KEM coefficients modulo q = 3329: Montgomery and Barrett reduction, and the
//! twiddle factors of the number-theoretic transform.
//!
//! A coefficient is an `i16`. The reductions keep every value the transform produces below 2^15
//! in magnitude, so the arithmetic of the callers never wraps; it is written with `wrapping_`
//! methods because those carry no overflow check.

use crate::cast;

/// The modulus q.
pub(crate) const MODULUS: i16 = 3329;

/// The modulus q as an `i32`, for products.
pub(crate) const MODULUS_WIDE: i32 = 3329;

const _: () =
    assert!(MODULUS_WIDE == cast::widen_i16_to_i32(MODULUS), "both forms of the modulus hold q");

/// Coefficients of one polynomial.
pub(crate) const N: usize = 256;

/// The inverse of q modulo the Montgomery radix 2^16, as the extended Euclidean algorithm gives
/// it: -3327.
const MODULUS_INVERSE: i32 = -3327;

const _: () = assert!(
    (MODULUS_INVERSE * MODULUS_WIDE) & 0xFFFF == 1,
    "q times its inverse is 1 modulo the radix"
);

/// The exponent of the Montgomery radix R = 2^16.
const MONTGOMERY_SHIFT: u32 = 16;

/// R^2 modulo q, which [`to_montgomery`] multiplies by.
const R_SQUARED: i32 = 1353;

const _: () = assert!(
    R_SQUARED
        == ((1 << MONTGOMERY_SHIFT) % MODULUS_WIDE) * ((1 << MONTGOMERY_SHIFT) % MODULUS_WIDE)
            % MODULUS_WIDE,
    "R_SQUARED is R^2 modulo q"
);

/// R^2 / 128 modulo q, which the inverse transform multiplies by to divide by 128 and leave the
/// Montgomery domain.
pub(crate) const R_SQUARED_OVER_128: i16 = 1441;

/// The final inverse-NTT twiddle `ZETAS[1]` fused with [`R_SQUARED_OVER_128`]:
/// `montgomery_multiply(1441, ZETAS[1]) = 17^64 * R^2 / 128 mod q`.
pub(crate) const FINAL_INVERSE_ZETA: i16 = montgomery_multiply(R_SQUARED_OVER_128, ZETAS[1]);

const _: () = assert!(
    matches!(
        (cast::widen_i16_to_i32(R_SQUARED_OVER_128) * 128).checked_rem_euclid(MODULUS_WIDE),
        Some(R_SQUARED)
    ),
    "R_SQUARED_OVER_128 times 128 is R^2 modulo q"
);

/// The multiplier of the Barrett reduction: round(2^26 / q).
const BARRETT_MULTIPLIER: i32 = 20159;

/// The shift of the Barrett reduction.
const BARRETT_SHIFT: u32 = 26;

/// The shift that moves the sign bit of an `i16` to every bit.
const SIGN_SHIFT: u32 = 15;

/// The powers of the primitive 256th root of unity 17, in Montgomery form, in the bit-reversed
/// order of their 7-bit index: entry `i` is `17^bitrev7(i) * R mod q`.
///
/// The transform uses entries 1 to 127 and the base multiplication entries 64 to 127; entry 0 is
/// R mod q.
#[rustfmt::skip]
pub(crate) static ZETAS: [i16; 128] = [
    2285, 2571, 2970, 1812, 1493, 1422, 287, 202, 3158, 622, 1577, 182, 962, 2127, 1855, 1468,
    573, 2004, 264, 383, 2500, 1458, 1727, 3199, 2648, 1017, 732, 608, 1787, 411, 3124, 1758,
    1223, 652, 2777, 1015, 2036, 1491, 3047, 1785, 516, 3321, 3009, 2663, 1711, 2167, 126, 1469,
    2476, 3239, 3058, 830, 107, 1908, 3082, 2378, 2931, 961, 1821, 2604, 448, 2264, 677, 2054,
    2226, 430, 555, 843, 2078, 871, 1550, 105, 422, 587, 177, 3094, 3038, 2869, 1574, 1653,
    3083, 778, 1159, 3182, 2552, 1483, 2727, 1119, 1739, 644, 2457, 349, 418, 329, 3173, 3254,
    817, 1097, 603, 610, 1322, 2044, 1864, 384, 2114, 3193, 1218, 1994, 2455, 220, 2142, 1670,
    2144, 1799, 2051, 794, 1819, 2475, 2459, 478, 3221, 3021, 996, 991, 958, 1869, 1522, 1628,
];

/// Returns `value * R^-1` modulo q, in (-q, q), for `value` in (-q * 2^15, q * 2^15).
pub(crate) const fn montgomery_reduce(value: i32) -> i16 {
    let multiple = cast::truncate_i32_to_i16(value.wrapping_mul(MODULUS_INVERSE));
    // reason: `multiple * q` is below 2^15 * q in magnitude, and so is `value`, so the difference
    // fits an `i32`.
    let reduced = value.wrapping_sub(cast::widen_i16_to_i32(multiple).wrapping_mul(MODULUS_WIDE));
    cast::truncate_i32_to_i16(reduced >> MONTGOMERY_SHIFT)
}

/// Returns `left * right * R^-1` modulo q, in (-q, q), for `|left * right| < q * 2^15`.
pub(crate) const fn montgomery_multiply(left: i16, right: i16) -> i16 {
    // reason: callers pass at least one operand in (-q, q), so the product stays below `q * 2^15`
    // in magnitude, inside the domain of `montgomery_reduce`.
    montgomery_reduce(cast::widen_i16_to_i32(left).wrapping_mul(cast::widen_i16_to_i32(right)))
}

/// Returns `value * R` modulo q, in (-q, q): the Montgomery form of `value`.
pub(crate) const fn to_montgomery(value: i16) -> i16 {
    // reason: `value * R_SQUARED` is below 2^15 * q in magnitude.
    montgomery_reduce(cast::widen_i16_to_i32(value).wrapping_mul(R_SQUARED))
}

/// Returns a value congruent to `value` modulo q, in [0, q].
pub(crate) const fn barrett_reduce(value: i16) -> i16 {
    // reason: `value * BARRETT_MULTIPLIER` is below 2^30 in magnitude, and the quotient is below
    // 2^5, so the product of quotient and q fits an `i16`.
    let product = cast::widen_i16_to_i32(value).wrapping_mul(BARRETT_MULTIPLIER);
    let quotient = cast::truncate_i32_to_i16(product >> BARRETT_SHIFT);
    value.wrapping_sub(quotient.wrapping_mul(MODULUS))
}

/// Returns `value - q` when `value` is at least q, and `value` otherwise, for `value` in [-2^15 + q, 2^15),
/// without a branch.
pub(crate) const fn subtract_modulus(value: i16) -> i16 {
    // reason: `value - q` stays above -2^15 for `value` in the domain, and adding q back stays below 2^15.
    let reduced = value.wrapping_sub(MODULUS);
    reduced.wrapping_add((reduced >> SIGN_SHIFT) & MODULUS)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rank of the root of unity in the order of the table.
    const ROOT: i32 = 17;

    /// `value` modulo q, in [0, q).
    fn residue(value: i32) -> i32 {
        value.checked_rem_euclid(MODULUS_WIDE).unwrap()
    }

    #[test]
    fn zetas_are_the_bit_reversed_powers_of_the_root_in_montgomery_form() {
        let mut powers = [0_i32; 128];
        powers[0] = residue(1_i32 << MONTGOMERY_SHIFT);
        for index in 1..128 {
            powers[index] = residue(powers[index - 1] * ROOT);
        }
        for (index, zeta) in ZETAS.iter().enumerate() {
            let reversed = usize::from(u8::try_from(index).unwrap().reverse_bits() >> 1_u32);
            assert_eq!(i32::from(*zeta), powers[reversed], "zeta {index}");
        }
    }

    #[test]
    fn q_inverse_is_what_the_extended_euclidean_algorithm_gives() {
        let (mut left, mut right) = (MODULUS_WIDE, 1_i32 << MONTGOMERY_SHIFT);
        let (mut coefficient, mut next) = (1_i32, 0_i32);
        while right != 0_i32 {
            let quotient = left / right;
            (left, right) = (right, left - quotient * right);
            (coefficient, next) = (next, coefficient - quotient * next);
        }
        assert_eq!((left, coefficient), (1_i32, MODULUS_INVERSE));
    }

    #[test]
    fn montgomery_reduce_preserves_residues_and_bounds() {
        let mut random = testing::SplitMix64::new(2);
        let bound = MODULUS_WIDE * (1_i32 << 15_u32);
        for _ in 0..4096_u32 {
            let span = u64::try_from(2_i32 * bound).unwrap();
            let input = i32::try_from(random.draw() % span).unwrap() - bound;
            let reduced = montgomery_reduce(input);
            assert!(-MODULUS < reduced && reduced < MODULUS, "input {input}");
            assert_eq!(residue(input), residue(i32::from(reduced) << MONTGOMERY_SHIFT));
        }
    }

    #[test]
    fn barrett_reduce_reduces_every_i16() {
        for input in i16::MIN..=i16::MAX {
            let reduced = barrett_reduce(input);
            let expected = i16::try_from(residue(i32::from(input))).unwrap();
            let exact = if input < 0 && i32::from(input) % MODULUS_WIDE == 0_i32 {
                reduced - MODULUS
            } else {
                reduced
            };
            assert_eq!(exact, expected, "input {input}");
            assert!(-MODULUS < reduced && reduced <= MODULUS, "input {input}");
        }
    }

    #[test]
    fn subtract_q_reduces_once_and_keeps_smaller_values() {
        for input in (i16::MIN + MODULUS)..=i16::MAX {
            let expected = if input >= MODULUS { input - MODULUS } else { input };
            assert_eq!(subtract_modulus(input), expected, "input {input}");
        }
    }

    #[test]
    fn to_montgomery_multiplies_by_the_radix() {
        for input in -MODULUS..MODULUS {
            let expected = residue(i32::from(input) << MONTGOMERY_SHIFT);
            assert_eq!(residue(i32::from(to_montgomery(input))), expected, "input {input}");
        }
    }
}

//! ristretto255, the prime-order group of RFC 9496, on Edwards25519 points.

use core::error::Error;
use core::fmt;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, Zeroizing};

use crate::curve25519::edwards::Edwards25519;
use crate::curve25519::field::{FieldElement, arithmetic};
use crate::curve25519::scalar::CanonicalScalar;

/// Bytes of an encoded element.
pub const ENCODED_BYTES: usize = 32;

/// Field elements that [`Ristretto255::decode`] keeps.
const DECODE_TEMPORARIES: usize = 9;

/// Field elements that [`Ristretto255::encode`] keeps.
const ENCODE_TEMPORARIES: usize = 8;

/// Field elements that [`inverse_square_root`] keeps.
const INVERSE_SQUARE_ROOT_TEMPORARIES: usize = 3;

/// Field elements that [`sqrt_ratio_m1`] keeps.
const SQRT_RATIO_TEMPORARIES: usize = 5;

/// An element of ristretto255, held as one of the Edwards points that
/// represent it.
#[derive(Debug, Clone)]
pub struct Ristretto255 {
    /// A representative of the element.
    pub point: Edwards25519,
}

/// Reasons [`Ristretto255::decode`] rejects an encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RistrettoDecodeError {
    /// The encoding is canonical, but no element has it.
    InvalidEncoding,
    /// The encoding is negative or not reduced modulo p.
    NonCanonical,
}

impl fmt::Display for RistrettoDecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidEncoding => "ristretto255 encoding names no group element",
            Self::NonCanonical => "ristretto255 encoding is negative or not reduced modulo p",
        })
    }
}

impl Error for RistrettoDecodeError {}

impl Ristretto255 {
    /// The identity element.
    pub const IDENTITY: Self = Self { point: Edwards25519::IDENTITY };

    /// Returns the element encoded by `bytes`, by the decoding of RFC 9496
    /// section 4.3.1, whose names the temporaries keep.
    #[expect(
        clippy::min_ident_chars,
        clippy::many_single_char_names,
        reason = "s, v, x, y and t are the names of RFC 9496"
    )]
    // reason: out of line, so that the decoding's temporaries are released before verification
    // goes on: sr25519 verification peaks 848 bytes of stack lower on Cortex-M33 with it.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Result<Self, RistrettoDecodeError> {
        let _timing_guard = DataIndependentTiming::enable();
        let [low, ..] = *bytes;
        if (low & 1) != 0 || !arithmetic::is_canonical(bytes) {
            return Err(RistrettoDecodeError::NonCanonical);
        }
        // One wiped set of temporaries; `work` holds s^2, u1^2, u2^2, v u2^2 and the inverse
        // square root in turn.
        let mut scratch = Zeroizing::new([FieldElement::ZERO; DECODE_TEMPORARIES]);
        let [s, u1, u2, work, v, den_x, x, y, t] = &mut *scratch;
        *s = arithmetic::from_bytes(bytes);
        *work = arithmetic::square(s);
        *u1 = arithmetic::sub(&FieldElement::ONE, work);
        *u2 = arithmetic::add(&FieldElement::ONE, work);
        *work = arithmetic::square(u1);
        *v = arithmetic::mul(&FieldElement::EDWARDS_D, work);
        *v = arithmetic::neg(v);
        *work = arithmetic::square(u2);
        *v = arithmetic::sub(v, work);
        *work = arithmetic::mul(v, work);
        let (invsqrt, was_square) = sqrt_ratio_m1(work);
        *work = invsqrt;
        *den_x = arithmetic::mul(work, u2);
        *y = arithmetic::mul(work, den_x);
        *y = arithmetic::mul(y, v);
        *y = arithmetic::mul(y, u1);
        *x = arithmetic::mul(den_x, s);
        *x = arithmetic::add(x, x);
        *x = arithmetic::abs(x);
        *t = arithmetic::mul(x, y);
        let rejected = u8::from(!was_square)
            | u8::from(arithmetic::is_negative(t))
            | u8::from(arithmetic::is_zero(y));
        if rejected != 0 {
            return Err(RistrettoDecodeError::InvalidEncoding);
        }
        Ok(Self { point: Edwards25519 { x: *x, y: *y, z: FieldElement::ONE, t: *t } })
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `scalar` times the generator to `output`, and returns `false` when the product
    /// has x = 0, as a zero scalar gives.
    #[must_use]
    pub fn mul_base(scalar: &CanonicalScalar, output: &mut Self) -> bool {
        Edwards25519::mul_base_checked(scalar, &mut output.point)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the canonical encoding of the element, by the encoding of RFC
    /// 9496 section 4.3.2, whose names the temporaries keep.
    #[expect(clippy::min_ident_chars, reason = "x and y are the names of RFC 9496")]
    #[must_use]
    pub fn encode(&self) -> [u8; ENCODED_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        let point = &self.point;
        // One wiped set of temporaries. `work` holds z + y, u2^2 times u1, the inverse square
        // root, t z_inv, x z_inv and s in turn; `u1` and `u2` then hold i x0 and i y0, `den1` the
        // enchanted denominator, and `den2` den_inv.
        let mut scratch = Zeroizing::new([FieldElement::ZERO; ENCODE_TEMPORARIES]);
        let [u1, u2, work, den1, den2, z_inv, x, y] = &mut *scratch;
        *work = arithmetic::add(&point.z, &point.y);
        *u1 = arithmetic::sub(&point.z, &point.y);
        *u1 = arithmetic::mul(work, u1);
        *u2 = arithmetic::mul(&point.x, &point.y);
        *work = arithmetic::square(u2);
        *work = arithmetic::mul(work, u1);
        *work = inverse_square_root(work);
        *den1 = arithmetic::mul(work, u1);
        *den2 = arithmetic::mul(work, u2);
        *z_inv = arithmetic::mul(den1, den2);
        *z_inv = arithmetic::mul(z_inv, &point.t);
        *u1 = arithmetic::mul(&point.x, &FieldElement::SQRT_M1);
        *u2 = arithmetic::mul(&point.y, &FieldElement::SQRT_M1);
        *den1 = arithmetic::mul(den1, &FieldElement::SQRT_A_MINUS_D);
        *work = arithmetic::mul(&point.t, z_inv);
        let rotate = Choice::from_low_bit(u8::from(arithmetic::is_negative(work)));
        *x = point.x;
        *y = point.y;
        arithmetic::conditional_assign(u2, rotate, x);
        arithmetic::conditional_assign(u1, rotate, y);
        arithmetic::conditional_assign(den1, rotate, den2);
        *work = arithmetic::mul(x, z_inv);
        *u1 = arithmetic::neg(y);
        let flip = Choice::from_low_bit(u8::from(arithmetic::is_negative(work)));
        arithmetic::conditional_assign(u1, flip, y);
        *work = arithmetic::sub(&point.z, y);
        *work = arithmetic::mul(work, den2);
        *work = arithmetic::abs(work);
        arithmetic::encode(work)
    }
}

impl Zeroize for Ristretto255 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        self.point.zeroize();
    }
}

/// Returns the nonnegative 1/sqrt(`ratio`) for a nonzero square `ratio`
/// whose root is 1 or -1 times it, as an encoding meets: ratio^3
/// (ratio^7)^((p-5)/8), multiplied by the square root of -1 when its check
/// ratio * root^2 has an even encoding, as -1 has and 1 has not.
fn inverse_square_root(ratio: &FieldElement) -> FieldElement {
    // One wiped set of temporaries; `power` holds ratio^2, ratio^6, ratio^7, its power
    // (p - 5) / 8, root^2, the check and the rotated root in turn.
    let mut scratch = Zeroizing::new([FieldElement::ZERO; INVERSE_SQUARE_ROOT_TEMPORARIES]);
    let [cubed, power, root] = &mut *scratch;
    *power = arithmetic::square(ratio);
    *cubed = arithmetic::mul(power, ratio);
    *power = arithmetic::square(cubed);
    *power = arithmetic::mul(power, ratio);
    *power = arithmetic::pow_p58(power);
    *root = arithmetic::mul(power, cubed);
    *power = arithmetic::square(root);
    *power = arithmetic::mul(power, ratio);
    let is_check_even = u8::from(!arithmetic::is_negative(power));
    *power = arithmetic::mul(root, &FieldElement::SQRT_M1);
    arithmetic::conditional_assign(power, Choice::from_low_bit(is_check_even), root);
    arithmetic::abs(root)
}

/// Returns `(sqrt(1/v), true)` when `v` is a nonzero square (taken nonnegative), and `(_, false)`
/// otherwise, as [`Ristretto255::decode`] requires of RFC 9496 `SQRT_RATIO_M1(1, v)`.
#[expect(clippy::min_ident_chars, reason = "v and r are the names of RFC 9496")]
fn sqrt_ratio_m1(v: &FieldElement) -> (FieldElement, bool) {
    // One wiped set of temporaries; `power` holds v^2, v^6, v^7, its power (p - 5) / 8 and r^2
    // in turn, and `work` each of the two squareness checks, then r times the square root of -1.
    let mut scratch = Zeroizing::new([FieldElement::ZERO; SQRT_RATIO_TEMPORARIES]);
    let [v3, power, r, check, work] = &mut *scratch;
    *power = arithmetic::square(v);
    *v3 = arithmetic::mul(power, v);
    *power = arithmetic::square(v3);
    *power = arithmetic::mul(power, v);
    *power = arithmetic::pow_p58(power);
    *r = arithmetic::mul(power, v3);
    *power = arithmetic::square(r);
    *check = arithmetic::mul(power, v);
    *work = arithmetic::sub(check, &FieldElement::ONE);
    let correct_sign_sqrt = arithmetic::is_zero(work);
    *work = arithmetic::add(check, &FieldElement::ONE);
    let flipped_sign_sqrt = arithmetic::is_zero(work);
    *work = arithmetic::mul(r, &FieldElement::SQRT_M1);
    arithmetic::conditional_assign(work, Choice::from_low_bit(u8::from(flipped_sign_sqrt)), r);
    let was_square = (u8::from(correct_sign_sqrt) | u8::from(flipped_sign_sqrt)) == 1;
    (arithmetic::abs(r), was_square)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Returns the 32 bytes of the hex text `text`.
    fn hex(text: &str) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        // reason: the text holds 64 hex digits, two per byte.
        for (byte, pair) in bytes.iter_mut().zip(text.as_bytes().as_chunks::<2>().0) {
            let digits = str::from_utf8(pair).expect("hex digits are ASCII");
            *byte = u8::from_str_radix(digits, 16).expect("the text is hex");
        }
        bytes
    }

    #[test]
    fn an_encoding_decodes_and_encodes_back() {
        let encoded = hex("6a493210f7499cd17fecb510ae0cea23a110e8d5b901f8acadd3095c73a3b919");
        assert_eq!(Ristretto255::decode(&encoded).unwrap().encode(), encoded);
    }

    #[test]
    fn a_multiple_of_the_generator_encodes_and_decodes_back() {
        let mut seven = [0_u8; 32];
        seven[0] = 7;
        let scalar = CanonicalScalar::decode(&seven).unwrap();
        let mut product = Ristretto255::IDENTITY;
        assert!(Ristretto255::mul_base(&scalar, &mut product));
        let expected = product.encode();
        assert_eq!(Ristretto255::decode(&expected).unwrap().encode(), expected);
        let zero = CanonicalScalar::decode(&[0; 32]).unwrap();
        assert!(!Ristretto255::mul_base(&zero, &mut product));
    }
}

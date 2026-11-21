//! Points of secp256k1, y^2 = x^3 + 7 over the field of p, in affine and Jacobian coordinates;
//! SEC1 encodings; and the fixed-base and double-scalar multiplications.
//!
//! The fixed-base multiplication is a six-tooth comb at 43-bit spacing over a table of 63
//! points, so 42 doublings replace 256. Its public operations hold the data-independent timing
//! mode while they run.

use core::array;

use timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, Zeroizing};

use crate::cast;
use crate::secp256k1::comb_table;
use crate::secp256k1::field::{self, FieldElement};
use crate::secp256k1::scalar::{self, GlvSplit, Scalar};

/// GLV endomorphism field cube root of unity `beta` (`beta^3 = 1 mod p`).
const GLV_BETA: FieldElement = field::from_words(&[
    0xC139_6C28_7195_01EE,
    0x9CF0_4975_12F5_8995,
    0x6E64_479E_AC34_34E9,
    0x7AE9_6A2B_657C_0710,
]);

/// Maximum wNAF-5 digit length for a 128-bit GLV half-scalar.
const GLV_WNAF_LEN: usize = 129;

/// Odd multiples of `P` (`1, 3, ..., 15`) for wNAF-5 public double-scalar multiplication.
const ODD_P_COUNT: usize = 8;

/// Position of bit 257, the fixed top `+1` sign bit of the signed 6-tooth comb.
const SIGNED_TOP_BIT: u32 = 257;

/// Bit offset of the top comb tooth (`5 * 43`).
const TOP_TOOTH_OFFSET: u32 = 5 * TOOTH_SPACING;

/// Lower teeth of the signed 6-tooth comb (relative to the top tooth).
const LOWER_TEETH: u32 = TEETH - 1;

/// Bytes of a compressed SEC1 encoding: the parity prefix, then x.
pub const COMPRESSED_BYTES: usize = 33;

/// Bytes of an uncompressed SEC1 encoding: the prefix 4, then x and y.
pub const UNCOMPRESSED_BYTES: usize = 65;

/// Entries in the signed 6-tooth comb table (`2^5`).
const COMB_ENTRIES: u8 = 32;

/// Mask of a 5-bit wNAF window (`2^5 - 1`).
const WNAF_WINDOW_MASK: u8 = 0x1F;

/// Half-modulus threshold for signed wNAF-5 digits (`2^4`).
const WNAF_HALF_MODULUS: u8 = 16;

/// Full modulus for signed wNAF-5 digits (`2^5`).
const WNAF_MODULUS: u8 = 32;

/// The prefix of a compressed encoding with even y.
pub(crate) const EVEN_PREFIX: u8 = 2;

/// The prefix of a compressed encoding with odd y.
const ODD_PREFIX: u8 = 3;

/// The prefix of an uncompressed encoding.
const UNCOMPRESSED_PREFIX: u8 = 4;

/// The spacing of the comb teeth, in scalar bits; also the number of digit positions.
const TOOTH_SPACING: u32 = 43;

/// The first digit position the comb reads, the most significant.
const FIRST_POSITION: u32 = TOOTH_SPACING - 1;

/// Teeth of the comb: bits of a digit.
const TEETH: u32 = 6;

/// Bits of a scalar limb, as a shift amount.
const LIMB_SHIFTS: u32 = u64::BITS;

/// The shift of the top bit of a 64-bit word.
const TOP_BIT_SHIFT: u32 = 63;

/// The field temporaries of [`double`].
const DOUBLING_TEMPORARIES: usize = 5;

/// The field temporaries of [`add_affine_distinct`].
const ADDITION_TEMPORARIES: usize = 7;

/// A point in affine coordinates: never the point at infinity.
#[derive(Debug, Clone)]
pub struct Affine {
    /// The x coordinate.
    x_coordinate: FieldElement,
    /// The y coordinate.
    y_coordinate: FieldElement,
}

impl Affine {
    /// Returns the compressed SEC1 encoding: 2 or 3 by the parity of y, then x big-endian.
    pub fn to_compressed(&self) -> [u8; COMPRESSED_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        let mut bytes = [0_u8; COMPRESSED_BYTES];
        let [prefix, x_bytes @ ..] = &mut bytes;
        *prefix = EVEN_PREFIX.wrapping_add(u8::from(field::is_odd(&self.y_coordinate)));
        *x_bytes = field::encode(&self.x_coordinate);
        bytes
    }

    /// Returns the uncompressed SEC1 encoding: 4, then x and y big-endian.
    pub fn to_uncompressed(&self) -> [u8; UNCOMPRESSED_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        let mut bytes = [0_u8; UNCOMPRESSED_BYTES];
        let [prefix, coordinates @ ..] = &mut bytes;
        *prefix = UNCOMPRESSED_PREFIX;
        let (halves, _) = coordinates.as_chunks_mut::<{ field::ENCODED_BYTES }>();
        // reason: the 64 coordinate bytes are two chunks of 32, x then y.
        for (half, coordinate) in halves.iter_mut().zip([&self.x_coordinate, &self.y_coordinate]) {
            *half = field::encode(coordinate);
        }
        bytes
    }

    /// The x coordinate.
    pub(crate) const fn x_coordinate(&self) -> &FieldElement {
        &self.x_coordinate
    }

    /// The y coordinate.
    pub(crate) const fn y_coordinate(&self) -> &FieldElement {
        &self.y_coordinate
    }
}

impl Zeroize for Affine {
    fn zeroize(&mut self) {
        self.x_coordinate.zeroize();
        self.y_coordinate.zeroize();
    }
}

/// A point in Jacobian coordinates (X, Y, Z), the affine point (X / Z^2, Y / Z^3); Z = 0 is the
/// point at infinity.
#[derive(Debug, Clone)]
pub struct Point {
    /// X.
    x_coordinate: FieldElement,
    /// Y.
    y_coordinate: FieldElement,
    /// Z, the factor that scales X by its square and Y by its cube.
    z_factor: FieldElement,
}

impl Point {
    /// The point at infinity.
    const INFINITY: Self = Self {
        x_coordinate: FieldElement::ZERO,
        y_coordinate: FieldElement::ONE,
        z_factor: FieldElement::ZERO,
    };

    /// Returns `scalar` times the generator, in affine coordinates.
    // reason: with EVM signing and address derivation as further callers, keeping this out of
    // line pushed `bittensor_metal_crypto_ecdsa_sign` to 3,088 bytes of stack on Cortex-M33;
    // inlined into the signer, it peaks at 2,864.
    #[inline]
    pub fn mul_generator_affine(scalar: &Scalar) -> Affine {
        let _timing_guard = DataIndependentTiming::enable();
        let point = Zeroizing::new(mul_generator(scalar));
        normalize(&point)
    }

    /// Returns the point of the compressed SEC1 encoding `bytes`.
    pub fn decode_compressed(
        bytes: &[u8; COMPRESSED_BYTES],
    ) -> Result<Self, CompressedDecodeError> {
        let _timing_guard = DataIndependentTiming::enable();
        let [prefix, x_bytes @ ..] = bytes;
        if *prefix != EVEN_PREFIX && *prefix != ODD_PREFIX {
            return Err(CompressedDecodeError::InvalidPrefix);
        }
        let x_coordinate =
            Zeroizing::new(field::decode(x_bytes).ok_or(CompressedDecodeError::NonCanonical)?);
        let rhs = Zeroizing::new(curve_rhs(&x_coordinate));
        let mut y_coordinate =
            Zeroizing::new(field::sqrt(&rhs).ok_or(CompressedDecodeError::MissingSquareRoot)?);
        let negated = Zeroizing::new(field::negate(&y_coordinate));
        let flip = u8::from(field::is_odd(&y_coordinate)) ^ (prefix & 1);
        field::conditional_assign(&negated, Choice::from_low_bit(flip), &mut y_coordinate);
        Ok(Self {
            x_coordinate: *x_coordinate,
            y_coordinate: *y_coordinate,
            z_factor: FieldElement::ONE,
        })
    }

    /// Returns the point of the uncompressed SEC1 encoding `bytes`.
    pub fn decode_uncompressed(
        bytes: &[u8; UNCOMPRESSED_BYTES],
    ) -> Result<Self, UncompressedDecodeError> {
        let _timing_guard = DataIndependentTiming::enable();
        let [prefix, coordinates @ ..] = bytes;
        if *prefix != UNCOMPRESSED_PREFIX {
            return Err(UncompressedDecodeError::InvalidPrefix);
        }
        let mut decoded = Zeroizing::new([FieldElement::ZERO, FieldElement::ZERO]);
        let (halves, _) = coordinates.as_chunks::<{ field::ENCODED_BYTES }>();
        // reason: the 64 coordinate bytes are two chunks of 32, x then y.
        for (slot, half) in decoded.iter_mut().zip(halves) {
            *slot = field::decode(half).ok_or(UncompressedDecodeError::NonCanonical)?;
        }
        let [x_coordinate, y_coordinate] = *decoded;
        let rhs = Zeroizing::new(curve_rhs(&x_coordinate));
        let squared = Zeroizing::new(field::square(&y_coordinate));
        if !field::is_equivalent(&squared, &rhs) {
            return Err(UncompressedDecodeError::InvalidPoint);
        }
        Ok(Self { x_coordinate, y_coordinate, z_factor: FieldElement::ONE })
    }

    /// Returns `left` times the generator plus `right` times `other`, in time that depends on
    /// the scalars: for verification and recovery, whose inputs are public.
    ///
    /// Splits both scalars with the secp256k1 GLV endomorphism into four 128-bit half-scalars
    /// and evaluates all four streams jointly via 4-stream interleaved wNAF-5 (Straus/Shamir).
    pub fn mul_double_scalar_public(left: &Scalar, right: &Scalar, other: &Self) -> Self {
        let g_split = left.split_lambda_public();
        let p_split = if is_infinity(other) { GlvSplit::ZERO } else { right.split_lambda_public() };
        let mut g1_naf = [0_i8; GLV_WNAF_LEN];
        let mut g2_naf = [0_i8; GLV_WNAF_LEN];
        let mut p1_naf = [0_i8; GLV_WNAF_LEN];
        let mut p2_naf = [0_i8; GLV_WNAF_LEN];
        let g1_len = wnaf5_128(g_split.first.magnitude, &mut g1_naf);
        let g2_len = wnaf5_128(g_split.second.magnitude, &mut g2_naf);
        let p1_len = wnaf5_128(p_split.first.magnitude, &mut p1_naf);
        let p2_len = wnaf5_128(p_split.second.magnitude, &mut p2_naf);
        let max_len = g1_len.max(g2_len).max(p1_len).max(p2_len);
        if max_len == 0 {
            return Self::INFINITY;
        }
        let mut p_table = [const { Self::INFINITY }; ODD_P_COUNT];
        if p1_len > 0 || p2_len > 0 {
            precompute_odd_multiples_public(other, &mut p_table);
        }
        let mut sum = Self::INFINITY;
        for bit in (0..max_len).rev() {
            double_public(&mut sum);
            if let Some(&digit) = g1_naf.get(bit)
                && digit != 0
            {
                let signed = if g_split.first.negative { digit.wrapping_neg() } else { digit };
                let entry = odd_g_affine(signed, Endomorphism::Identity);
                sum = add_mixed_public(&sum, &entry);
            }
            if let Some(&digit) = g2_naf.get(bit)
                && digit != 0
            {
                let signed = if g_split.second.negative { digit.wrapping_neg() } else { digit };
                let entry = odd_g_affine(signed, Endomorphism::Lambda);
                sum = add_mixed_public(&sum, &entry);
            }
            if let Some(&digit) = p1_naf.get(bit)
                && digit != 0
            {
                let signed = if p_split.first.negative { digit.wrapping_neg() } else { digit };
                let entry = odd_p_point(&p_table, signed, Endomorphism::Identity);
                sum = add_public(&sum, &entry);
            }
            if let Some(&digit) = p2_naf.get(bit)
                && digit != 0
            {
                let signed = if p_split.second.negative { digit.wrapping_neg() } else { digit };
                let entry = odd_p_point(&p_table, signed, Endomorphism::Lambda);
                sum = add_public(&sum, &entry);
            }
        }
        sum
    }

    /// Returns the affine point, or `None` for the point at infinity.
    pub fn to_affine(&self) -> Option<Affine> {
        let _timing_guard = DataIndependentTiming::enable();
        if is_infinity(self) {
            return None;
        }
        Some(normalize(self))
    }
}

impl Zeroize for Point {
    fn zeroize(&mut self) {
        self.x_coordinate.zeroize();
        self.y_coordinate.zeroize();
        self.z_factor.zeroize();
    }
}

/// Reasons bytes are no compressed point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompressedDecodeError {
    /// The prefix is neither 2 nor 3.
    InvalidPrefix,
    /// x has no y on the curve: x^3 + 7 has no square root.
    MissingSquareRoot,
    /// x is p or more.
    NonCanonical,
}

/// Reasons bytes are no uncompressed point.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UncompressedDecodeError {
    /// (x, y) is not on the curve.
    InvalidPoint,
    /// The prefix is not 4.
    InvalidPrefix,
    /// x or y is p or more.
    NonCanonical,
}

/// Returns `x^3 + 7`.
fn curve_rhs(x_coordinate: &FieldElement) -> FieldElement {
    let squared = Zeroizing::new(field::square(x_coordinate));
    let cubed = Zeroizing::new(field::mul(&squared, x_coordinate));
    field::add(&cubed, &FieldElement::SEVEN)
}

/// Returns whether `point` is the point at infinity.
fn is_infinity(point: &Point) -> bool {
    field::is_zero(&point.z_factor)
}

/// Doubles `point` in place, by the `dbl-2009-l` formulas for a = 0: with A = X^2, B = Y^2 and
/// C = B^2, D = 2((X + B)^2 - A - C) = 4 X Y^2, E = 3A, X' = E^2 - 2D, Y' = E(D - X') - 8C and
/// Z' = 2 Y Z.
// reason: out of line, so that the doubling's temporaries are no part of the ladder's frame:
// ECDSA signing peaks 192 bytes of stack lower on Cortex-M33 with it.
#[inline(never)]
fn double(point: &mut Point) {
    // Slots are reused in place: A becomes E^2 and B becomes 8C once each is spent.
    let mut scratch = Zeroizing::new([FieldElement::ZERO; DOUBLING_TEMPORARIES]);
    let [xx, yy, yyyy, d_term, e_term] = &mut *scratch;
    *xx = field::square(&point.x_coordinate);
    *yy = field::square(&point.y_coordinate);
    *yyyy = field::square(yy);
    *d_term = field::add(&point.x_coordinate, yy);
    *d_term = field::square(d_term);
    *d_term = field::sub(d_term, xx);
    *d_term = field::sub(d_term, yyyy);
    *d_term = field::add(d_term, d_term);
    *e_term = field::add(xx, xx);
    *e_term = field::add(e_term, xx);
    *xx = field::square(e_term);
    point.z_factor = field::mul(&point.y_coordinate, &point.z_factor);
    point.z_factor = field::add(&point.z_factor, &point.z_factor);
    point.x_coordinate = field::add(d_term, d_term);
    point.x_coordinate = field::sub(xx, &point.x_coordinate);
    *yy = field::add(yyyy, yyyy);
    *yy = field::add(yy, yy);
    *yy = field::add(yy, yy);
    point.y_coordinate = field::sub(d_term, &point.x_coordinate);
    point.y_coordinate = field::mul(e_term, &point.y_coordinate);
    point.y_coordinate = field::sub(&point.y_coordinate, yy);
}

/// Doubles `point` in place for public verification/recovery without wiping temporaries.
fn double_public(point: &mut Point) {
    if is_infinity(point) {
        return;
    }
    let xx = field::square(&point.x_coordinate);
    let yy = field::square(&point.y_coordinate);
    let yyyy = field::square(&yy);
    let x_plus_yy = field::add(&point.x_coordinate, &yy);
    let mut d_term = field::square(&x_plus_yy);
    d_term = field::sub(&d_term, &xx);
    d_term = field::sub(&d_term, &yyyy);
    d_term = field::add(&d_term, &d_term);
    let e_term = field::add(&field::add(&xx, &xx), &xx);
    let ee = field::square(&e_term);
    let yz = field::mul(&point.y_coordinate, &point.z_factor);
    point.z_factor = field::add(&yz, &yz);
    let two_d = field::add(&d_term, &d_term);
    point.x_coordinate = field::sub(&ee, &two_d);
    let two_yyyy = field::add(&yyyy, &yyyy);
    let four_yyyy = field::add(&two_yyyy, &two_yyyy);
    let eight_yyyy = field::add(&four_yyyy, &four_yyyy);
    let d_minus_x = field::sub(&d_term, &point.x_coordinate);
    let e_d_minus_x = field::mul(&e_term, &d_minus_x);
    point.y_coordinate = field::sub(&e_d_minus_x, &eight_yyyy);
}

/// Returns `left + right` with branches on public coordinates, by the `add-2007-bl` formulas.
fn add_public(left: &Point, right: &Point) -> Point {
    if is_infinity(left) {
        return right.clone();
    }
    if is_infinity(right) {
        return left.clone();
    }
    let z1z1 = field::square(&left.z_factor);
    let z2z2 = field::square(&right.z_factor);
    let x1_scaled = field::mul(&left.x_coordinate, &z2z2);
    let x2_scaled = field::mul(&right.x_coordinate, &z1z1);
    let y1_z2 = field::mul(&left.y_coordinate, &right.z_factor);
    let y1_scaled = field::mul(&y1_z2, &z2z2);
    let y2_z1 = field::mul(&right.y_coordinate, &left.z_factor);
    let y2_scaled = field::mul(&y2_z1, &z1z1);
    let x_difference = field::sub(&x2_scaled, &x1_scaled);
    let y_difference = field::sub(&y2_scaled, &y1_scaled);
    if field::is_zero(&x_difference) {
        if !field::is_zero(&y_difference) {
            return Point::INFINITY;
        }
        let mut doubled = left.clone();
        double_public(&mut doubled);
        return doubled;
    }
    let (x_coordinate, y_coordinate) =
        combine(&x_difference, &y_difference, &x1_scaled, &y1_scaled);
    let z1z2 = field::mul(&left.z_factor, &right.z_factor);
    Point { x_coordinate, y_coordinate, z_factor: field::mul(&z1z2, &x_difference) }
}

/// Returns `left + right` for a Jacobian `left` and an affine `right` on public coordinates.
fn add_mixed_public(left: &Point, right: &Affine) -> Point {
    if is_infinity(left) {
        return Point {
            x_coordinate: right.x_coordinate,
            y_coordinate: right.y_coordinate,
            z_factor: FieldElement::ONE,
        };
    }
    let z1z1 = field::square(&left.z_factor);
    let x2_scaled = field::mul(&right.x_coordinate, &z1z1);
    let y2_z1 = field::mul(&right.y_coordinate, &left.z_factor);
    let y2_scaled = field::mul(&y2_z1, &z1z1);
    let x_difference = field::sub(&x2_scaled, &left.x_coordinate);
    let y_difference = field::sub(&y2_scaled, &left.y_coordinate);
    if field::is_zero(&x_difference) {
        if !field::is_zero(&y_difference) {
            return Point::INFINITY;
        }
        let mut doubled = left.clone();
        double_public(&mut doubled);
        return doubled;
    }
    let (x_coordinate, y_coordinate) =
        combine(&x_difference, &y_difference, &left.x_coordinate, &left.y_coordinate);
    Point { x_coordinate, y_coordinate, z_factor: field::mul(&left.z_factor, &x_difference) }
}

/// The X and Y of a sum from H = X2 Z1^2 - X1 Z2^2, R = Y2 Z1^3 - Y1 Z2^3 and the scaled X1 and
/// Y1: X' = R^2 - H^3 - 2 X1 H^2 and Y' = R (X1 H^2 - X') - Y1 H^3.
fn combine(
    x_difference: &FieldElement,
    y_difference: &FieldElement,
    x1_scaled: &FieldElement,
    y1_scaled: &FieldElement,
) -> (FieldElement, FieldElement) {
    let hh = field::square(x_difference);
    let hhh = field::mul(x_difference, &hh);
    let x1_hh = field::mul(x1_scaled, &hh);
    let two_x1_hh = field::add(&x1_hh, &x1_hh);
    let rr = field::square(y_difference);
    let rr_less_hhh = field::sub(&rr, &hhh);
    let x_coordinate = field::sub(&rr_less_hhh, &two_x1_hh);
    let less_x = field::sub(&x1_hh, &x_coordinate);
    let slope_term = field::mul(y_difference, &less_x);
    let y1_hhh = field::mul(y1_scaled, &hhh);
    (x_coordinate, field::sub(&slope_term, &y1_hhh))
}

/// Adds `right` to `left` in place, for points that are not equal unless one is the point at
/// infinity, which `left_is_infinity` and `right_is_infinity` state; selects without a branch.
/// With H = X2 Z1^2 - X1 and R = Y2 Z1^3 - Y1: X' = R^2 - H^3 - 2 X1 H^2,
/// Y' = R (X1 H^2 - X') - Y1 H^3 and Z' = H Z1.
// reason: out of line, so that the addition's temporaries are no part of the ladder's frame:
// ECDSA signing peaks 300 bytes of stack lower on Cortex-M33 with it.
#[inline(never)]
fn add_affine_distinct(
    right: &Affine,
    left_is_infinity: u8,
    right_is_infinity: u8,
    left: &mut Point,
) {
    // Slots are reused in place: Z1^2 becomes the scratch term and X2 Z1^2 becomes X1 H^2
    // once each is spent.
    let mut scratch = Zeroizing::new([FieldElement::ZERO; ADDITION_TEMPORARIES]);
    let [z1z1, x2_scaled, y2_scaled, h_term, r_term, hh, hhh] = &mut *scratch;
    let mut result = Zeroizing::new(Point::INFINITY);
    *z1z1 = field::square(&left.z_factor);
    *x2_scaled = field::mul(&right.x_coordinate, z1z1);
    *y2_scaled = field::mul(&right.y_coordinate, &left.z_factor);
    *y2_scaled = field::mul(y2_scaled, z1z1);
    *h_term = field::sub(x2_scaled, &left.x_coordinate);
    *r_term = field::sub(y2_scaled, &left.y_coordinate);
    *hh = field::square(h_term);
    *hhh = field::mul(h_term, hh);
    let x1_hh = x2_scaled;
    *x1_hh = field::mul(&left.x_coordinate, hh);
    let term = z1z1;
    result.x_coordinate = field::add(x1_hh, x1_hh);
    *term = field::square(r_term);
    *term = field::sub(term, hhh);
    result.x_coordinate = field::sub(term, &result.x_coordinate);
    result.y_coordinate = field::sub(x1_hh, &result.x_coordinate);
    result.y_coordinate = field::mul(r_term, &result.y_coordinate);
    *term = field::mul(&left.y_coordinate, hhh);
    result.y_coordinate = field::sub(&result.y_coordinate, term);
    result.z_factor = field::mul(h_term, &left.z_factor);
    let take_right = Choice::from_low_bit(left_is_infinity);
    field::conditional_assign(&right.x_coordinate, take_right, &mut result.x_coordinate);
    field::conditional_assign(&right.y_coordinate, take_right, &mut result.y_coordinate);
    field::conditional_assign(&FieldElement::ONE, take_right, &mut result.z_factor);
    conditional_assign(left, Choice::from_low_bit(right_is_infinity), &mut result);
    left.x_coordinate = result.x_coordinate;
    left.y_coordinate = result.y_coordinate;
    left.z_factor = result.z_factor;
}

/// Replaces `target` by `source` when `choice` is 1, without a branch.
fn conditional_assign(source: &Point, choice: Choice, target: &mut Point) {
    field::conditional_assign(&source.x_coordinate, choice, &mut target.x_coordinate);
    field::conditional_assign(&source.y_coordinate, choice, &mut target.y_coordinate);
    field::conditional_assign(&source.z_factor, choice, &mut target.z_factor);
}

/// Returns the affine point of `point`, which is not the point at infinity.
fn normalize(point: &Point) -> Affine {
    let z_inverse = Zeroizing::new(field::invert(&point.z_factor));
    let z_inverse_squared = Zeroizing::new(field::square(&z_inverse));
    let x_coordinate = field::mul(&point.x_coordinate, &z_inverse_squared);
    let y_scaled = Zeroizing::new(field::mul(&point.y_coordinate, &z_inverse_squared));
    let y_coordinate = field::mul(&y_scaled, &z_inverse);
    Affine { x_coordinate, y_coordinate }
}

/// Encodes a 128-bit public scalar into width-5 non-adjacent form (digits in `[-15, 15]`,
/// odd or zero), returning `highest_nonzero_index + 1` (0 if `value == 0`).
fn wnaf5_128(mut value: u128, digits: &mut [i8; GLV_WNAF_LEN]) -> usize {
    let mut bit: usize = 0;
    let mut highest: usize = 0;
    // Bound: value shifts right by at least 1 bit each pass and reaches zero within 129 passes.
    while value != 0 {
        if (value & 1) == 0 {
            value >>= 1_u32;
        } else {
            let [low_byte, ..] = value.to_le_bytes();
            let window = low_byte & WNAF_WINDOW_MASK;
            let digit = if window >= WNAF_HALF_MODULUS {
                let addend = WNAF_MODULUS.wrapping_sub(window);
                value = (value >> 1_u32).wrapping_add(u128::from(addend >> 1_u32)).wrapping_add(1);
                window.wrapping_sub(WNAF_MODULUS).cast_signed()
            } else {
                value = value.wrapping_sub(u128::from(window)) >> 1_u32;
                window.cast_signed()
            };
            if let Some(slot) = digits.get_mut(bit) {
                *slot = digit;
            }
            highest = bit.wrapping_add(1);
        }
        bit = bit.wrapping_add(1);
    }
    highest
}

/// Precomputes `P, 3P, 5P, ..., 15P` in `table` for public wNAF-5 multiplication.
fn precompute_odd_multiples_public(point: &Point, table: &mut [Point; ODD_P_COUNT]) {
    let mut twice = point.clone();
    double_public(&mut twice);
    let [first, rest @ ..] = table;
    *first = point.clone();
    let mut prior = first.clone();
    for slot in rest {
        prior = add_public(&prior, &twice);
        *slot = prior.clone();
    }
}

/// Whether a GLV stream evaluates the identity map or the `lambda` endomorphism.
#[derive(Clone, Copy)]
enum Endomorphism {
    /// Leave `x` unchanged.
    Identity,
    /// Multiply `x` by [`GLV_BETA`] (`lambda * Q`).
    Lambda,
}

/// Loads `signed * G` (or `signed * lambda * G`) from [`comb_table::ODD_G_TABLE`].
fn odd_g_affine(signed: i8, map: Endomorphism) -> Affine {
    let index = usize::from(signed.unsigned_abs() >> 1_u32) & (comb_table::ODD_G_COUNT - 1);
    let Some(&[x0, x1, x2, x3, y0, y1, y2, y3]) = comb_table::ODD_G_TABLE.get(index) else {
        unreachable!("index is masked below ODD_G_COUNT")
    };
    let mut x_coordinate = field::from_words(&[x0, x1, x2, x3]);
    if matches!(map, Endomorphism::Lambda) {
        x_coordinate = field::mul(&x_coordinate, &GLV_BETA);
    }
    let mut y_coordinate = field::from_words(&[y0, y1, y2, y3]);
    if signed < 0 {
        y_coordinate = field::negate(&y_coordinate);
    }
    Affine { x_coordinate, y_coordinate }
}

/// Loads `signed * P` (or `signed * lambda * P`) from `table`.
fn odd_p_point(table: &[Point; ODD_P_COUNT], signed: i8, map: Endomorphism) -> Point {
    let index = usize::from(signed.unsigned_abs() >> 1_u32) & (ODD_P_COUNT - 1);
    let Some(entry) = table.get(index) else { unreachable!("index is masked below ODD_P_COUNT") };
    let mut point = entry.clone();
    if matches!(map, Endomorphism::Lambda) {
        point.x_coordinate = field::mul(&point.x_coordinate, &GLV_BETA);
    }
    if signed < 0 {
        point.y_coordinate = field::negate(&point.y_coordinate);
    }
    point
}

/// Returns `scalar` times the generator, by a constant-time 32-entry signed 6-tooth comb.
///
/// Takes `r = min(scalar, n - scalar) <= (n - 1) / 2 < 2^255`, adds `1` when `r` is even so
/// `k = r + is_even` is odd in `[1, (n + 1) / 2]`, recodes `k` into 258 signed `{+1, -1}`
/// digits across 6 teeth of 43 positions, subtracts `G` when `is_even == 1`, conditionally
/// negates `y` when `n - scalar` was used, and selects infinity when `scalar == 0`.
fn mul_generator(scalar: &Scalar) -> Point {
    let [w0, w1, w2, w3] = *scalar.limbs();
    let any_nonzero = w0 | w1 | w2 | w3;
    let [zero_low, ..] =
        (((any_nonzero | any_nonzero.wrapping_neg()) >> TOP_BIT_SHIFT) ^ 1).to_le_bytes();
    let is_zero = Choice::from_low_bit(zero_low);

    let (half, negate_result) = scalar.half_representative();
    let mut representative = Zeroizing::new(half);
    let [low_word, ..] = *representative;
    let [low_byte, ..] = low_word.to_le_bytes();
    let is_even = (low_byte & 1) ^ 1;
    let mut carry = u64::from(is_even);
    for limb in representative.iter_mut() {
        let (sum, next_carry) = limb.carrying_add(carry, false);
        *limb = sum;
        carry = u64::from(next_carry);
    }

    let mut output = Zeroizing::new(Point::INFINITY);
    {
        let (index, negate_entry) = signed_comb_digit(&representative, FIRST_POSITION);
        let first = Zeroizing::new(select_table(index, negate_entry));
        *output = Point {
            x_coordinate: first.x_coordinate,
            y_coordinate: first.y_coordinate,
            z_factor: FieldElement::ONE,
        };
    }
    for position in (0..FIRST_POSITION).rev() {
        let (index, negate_entry) = signed_comb_digit(&representative, position);
        let selected = Zeroizing::new(select_table(index, negate_entry));
        double(&mut output);
        // Every column sum `c_p` is odd and `|2*A_{p+1} +/- c_p| < n`, so `output` and
        // `selected` are never equal or opposite at any of the 42 steps.
        add_affine_distinct(&selected, 0, 0, &mut output);
    }
    let [gx0, gx1, gx2, gx3, gy0, gy1, gy2, gy3] = comb_table::ODD_G_TABLE[0];
    let neg_generator = Affine {
        x_coordinate: field::from_words(&[gx0, gx1, gx2, gx3]),
        y_coordinate: field::negate(&field::from_words(&[gy0, gy1, gy2, gy3])),
    };
    add_affine_distinct(&neg_generator, 0, is_even ^ 1, &mut output);
    let negated_y = Zeroizing::new(field::negate(&output.y_coordinate));
    field::conditional_assign(&negated_y, negate_result, &mut output.y_coordinate);
    conditional_assign(&Point::INFINITY, is_zero, &mut output);
    Point::clone(&output)
}

/// Returns `(index, negate_entry)` for column `position` of the signed 6-tooth comb: `index` in
/// `0..32` selects the relative signs of teeth `0..5` against tooth `5`, and `negate_entry` is
/// `1` when tooth `5` has sign `-1`.
fn signed_comb_digit(limbs: &[u64; scalar::LIMB_COUNT], position: u32) -> (u8, u8) {
    let top_bit = signed_bit(limbs, TOP_TOOTH_OFFSET.wrapping_add(position));
    let negate_entry = top_bit ^ 1;
    let mut index: u8 = 0;
    for tooth in 0..LOWER_TEETH {
        let bit_index = TOOTH_SPACING.wrapping_mul(tooth).wrapping_add(position);
        let rel = signed_bit(limbs, bit_index) ^ negate_entry;
        index |= rel.unbounded_shl(tooth);
    }
    (index, negate_entry)
}

/// Sign bit `s_j` (`1` for `+1`, `0` for `-1`) at digit position `j` of an odd integer `< 2^255`:
/// `s_257 = 1` and `s_j = bit(limbs, j + 1)` for `j < 257`.
fn signed_bit(limbs: &[u64; scalar::LIMB_COUNT], bit_pos: u32) -> u8 {
    if bit_pos == SIGNED_TOP_BIT {
        return 1;
    }
    let [low, ..] = bit_of(limbs, bit_pos.wrapping_add(1)).to_le_bytes();
    low
}

/// Bit `index` of the secret `limbs`; zero past bit 255.
///
/// The limb is read where its bit is taken, so that no limb is held in a register across the
/// calls between two digits, where a callee would save it to the stack.
fn bit_of(limbs: &[u64; scalar::LIMB_COUNT], index: u32) -> u64 {
    let Some(limb) = limbs.get(cast::widen_u32_to_usize(index / LIMB_SHIFTS)) else { return 0 };
    let [word] = timing::read_opaque(array::from_ref(limb));
    word.unbounded_shr(index % LIMB_SHIFTS) & 1
}

/// Returns the signed comb table entry of `index` (`0..32`), conditionally negated when
/// `negate_entry == 1`, reading every entry without branching.
fn select_table(index: u8, negate_entry: u8) -> Affine {
    let mut selected = Zeroizing::new([0_u64; comb_table::ENTRY_WORDS]);
    // reason: the 32 entries take indices 0 to 31.
    for (entry, entry_index) in comb_table::COMB_TABLE.iter().zip(0_u8..COMB_ENTRIES) {
        let matched = Choice::from_low_bit(equal_digit(index, entry_index));
        *selected = timing::select(*entry, *selected, matched);
    }
    let [x0, x1, x2, x3, y0, y1, y2, y3] = *selected;
    let x_coordinate = field::from_words(&[x0, x1, x2, x3]);
    let mut y_coordinate = field::from_words(&[y0, y1, y2, y3]);
    let negated_y = Zeroizing::new(field::negate(&y_coordinate));
    field::conditional_assign(&negated_y, Choice::from_low_bit(negate_entry), &mut y_coordinate);
    Affine { x_coordinate, y_coordinate }
}

/// Returns 1 when `left` equals `right`, else 0, without a branch: the top bit of `x | -x` is
/// zero exactly when x is zero.
fn equal_digit(left: u8, right: u8) -> u8 {
    let difference = u64::from(left ^ right);
    let [low, ..] = (((difference | difference.wrapping_neg()) >> TOP_BIT_SHIFT) ^ 1).to_le_bytes();
    low
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use testing::SplitMix64;
    use vectors::evm;
    use vectors::table::Row;

    use super::*;

    /// The x coordinate of the generator G, least significant word first.
    const GENERATOR_X: [u64; 4] = [
        0x59F2_815B_16F8_1798,
        0x029B_FCDB_2DCE_28D9,
        0x55A0_6295_CE87_0B07,
        0x79BE_667E_F9DC_BBAC,
    ];

    /// The y coordinate of the generator G, least significant word first.
    const GENERATOR_Y: [u64; 4] = [
        0x9C47_D08F_FB10_D4B8,
        0xFD17_B448_A685_5419,
        0x5DA4_FBFC_0E11_08A8,
        0x483A_DA77_26A3_C465,
    ];

    /// The generator G.
    const GENERATOR: Point = Point {
        x_coordinate: field::from_words(&GENERATOR_X),
        y_coordinate: field::from_words(&GENERATOR_Y),
        z_factor: FieldElement::ONE,
    };

    /// The fixed-length bytes of the hex cell `name` of `row`.
    fn bytes<const N: usize>(row: &Row, name: &str) -> [u8; N] {
        row.get(name).unwrap().parse_bytes().unwrap()
    }

    /// The compressed encoding of `point`, which is not the point at infinity.
    fn compressed(point: &Point) -> [u8; COMPRESSED_BYTES] {
        point.to_affine().unwrap().to_compressed()
    }

    fn doubled(point: &Point) -> Point {
        let mut output = point.clone();
        double(&mut output);
        output
    }

    fn added(left: &Point, right: &Affine, left_is_infinity: u8, right_is_infinity: u8) -> Point {
        let mut output = left.clone();
        add_affine_distinct(right, left_is_infinity, right_is_infinity, &mut output);
        output
    }

    /// Reference double-and-add scalar multiplication, sharing no step with the comb or GLV.
    fn reference_mul(scalar: &Scalar, point: &Point) -> Point {
        let mut output = Point::INFINITY;
        for limb in scalar.limbs().iter().rev() {
            for shift in (0..LIMB_SHIFTS).rev() {
                double(&mut output);
                if (limb.unbounded_shr(shift) & 1) != 0 {
                    output = add_public(&output, point);
                }
            }
        }
        output
    }

    /// `scalar` times G by double-and-add over `add_public`, which shares no step with the comb.
    fn reference_multiple(scalar: &Scalar) -> Point {
        reference_mul(scalar, &GENERATOR)
    }

    /// The basis G 2^(43 i) of the six teeth.
    fn basis() -> Vec<Point> {
        let mut points = Vec::from([GENERATOR]);
        for _ in 1..TEETH {
            let mut point = points.last().unwrap().clone();
            for _ in 0..TOOTH_SPACING {
                double(&mut point);
            }
            points.push(point);
        }
        points
    }

    /// The signed comb entry `G_5 + sum_{i=0..5} (2*bit_i - 1) * G_i`.
    fn signed_comb_entry(basis: &[Point], index: u32) -> Point {
        let mut expected = basis[5].clone();
        for (tooth, point) in (0_u32..5).zip(basis) {
            let term = if index.unbounded_shr(tooth) & 1 == 1 {
                point.clone()
            } else {
                Point { y_coordinate: field::negate(&point.y_coordinate), ..point.clone() }
            };
            expected = add_public(&expected, &term);
        }
        expected
    }

    #[test]
    fn the_comb_table_is_the_2_43_spaced_basis_of_g() {
        let basis = basis();
        for (entry, index) in comb_table::COMB_TABLE.iter().zip(0_u32..) {
            let affine = signed_comb_entry(&basis, index).to_affine().unwrap();
            let [x0, x1, x2, x3, y0, y1, y2, y3] = *entry;
            let x_expected = field::encode(&field::from_words(&[x0, x1, x2, x3]));
            let y_expected = field::encode(&field::from_words(&[y0, y1, y2, y3]));
            assert_eq!(field::encode(affine.x_coordinate()), x_expected);
            assert_eq!(field::encode(affine.y_coordinate()), y_expected);
        }
        let mut odd = GENERATOR;
        let twice = doubled(&GENERATOR);
        for entry in &comb_table::ODD_G_TABLE {
            let affine = odd.to_affine().unwrap();
            let [x0, x1, x2, x3, y0, y1, y2, y3] = *entry;
            let x_expected = field::encode(&field::from_words(&[x0, x1, x2, x3]));
            let y_expected = field::encode(&field::from_words(&[y0, y1, y2, y3]));
            assert_eq!(field::encode(affine.x_coordinate()), x_expected);
            assert_eq!(field::encode(affine.y_coordinate()), y_expected);
            odd = add_public(&odd, &twice);
        }
        let [x0, x1, x2, x3, y0, y1, y2, y3] = comb_table::ODD_G_TABLE[0];
        assert_eq!([x0, x1, x2, x3], GENERATOR_X);
        assert_eq!([y0, y1, y2, y3], GENERATOR_Y);
    }

    #[test]
    fn group_rows_give_their_multiples_and_encodings() {
        for row in evm::GROUP.rows() {
            let id = row.get("id").unwrap().as_str();
            let scalar = Scalar::decode(&bytes(&row, "scalar")).unwrap();
            let affine = Point::mul_generator_affine(&scalar);
            assert_eq!(affine.to_compressed(), bytes::<33>(&row, "compressed"), "{id}");
            assert_eq!(affine.to_uncompressed(), bytes::<65>(&row, "uncompressed"), "{id}");
            assert_eq!(field::encode(affine.x_coordinate()), bytes::<32>(&row, "x"), "{id}");
            assert_eq!(field::encode(affine.y_coordinate()), bytes::<32>(&row, "y"), "{id}");
            let from_compressed = Point::decode_compressed(&bytes(&row, "compressed")).unwrap();
            assert_eq!(compressed(&from_compressed), bytes::<33>(&row, "compressed"), "{id}");
            let from_uncompressed =
                Point::decode_uncompressed(&bytes(&row, "uncompressed")).unwrap();
            assert_eq!(compressed(&from_uncompressed), bytes::<33>(&row, "compressed"), "{id}");
        }
    }

    #[test]
    fn jacobian_arithmetic_and_sec1() {
        let rows: Vec<Row> = evm::GROUP.rows().collect();
        let generator = Point::decode_compressed(&bytes(&rows[0], "compressed")).unwrap();
        let uncompressed = generator.to_affine().unwrap().to_uncompressed();
        assert_eq!(uncompressed, bytes::<65>(&rows[0], "uncompressed"));
        let doubled_bytes = bytes::<33>(&rows[1], "compressed");
        assert_eq!(compressed(&doubled(&generator)), doubled_bytes);
        assert_eq!(compressed(&add_public(&generator, &generator)), doubled_bytes);
        let twice = Point::decode_compressed(&doubled_bytes).unwrap();
        let tripled = add_public(&generator, &twice);
        assert_eq!(compressed(&tripled), bytes::<33>(&rows[2], "compressed"));
        let generator_bytes = bytes::<33>(&rows[0], "compressed");
        assert_eq!(compressed(&add_public(&Point::INFINITY, &generator)), generator_bytes);
        assert_eq!(compressed(&add_public(&generator, &Point::INFINITY)), generator_bytes);
        assert!(is_infinity(&doubled(&Point::INFINITY)));
    }

    #[test]
    fn decoding_rejects_each_malformed_encoding() {
        let mut invalid = [0_u8; 33];
        let prefix_error = Point::decode_compressed(&invalid).err();
        assert_eq!(prefix_error, Some(CompressedDecodeError::InvalidPrefix));
        invalid[0] = EVEN_PREFIX;
        let root_error = Point::decode_compressed(&invalid).err();
        assert_eq!(root_error, Some(CompressedDecodeError::MissingSquareRoot));
        let mut beyond = [0xFF_u8; 33];
        beyond[0] = ODD_PREFIX;
        let canonical_error = Point::decode_compressed(&beyond).err();
        assert_eq!(canonical_error, Some(CompressedDecodeError::NonCanonical));
        let mut uncompressed = GENERATOR.to_affine().unwrap().to_uncompressed();
        uncompressed[0] = EVEN_PREFIX;
        let uncompressed_prefix_error = Point::decode_uncompressed(&uncompressed).err();
        assert_eq!(uncompressed_prefix_error, Some(UncompressedDecodeError::InvalidPrefix));
        uncompressed[0] = UNCOMPRESSED_PREFIX;
        uncompressed[64] ^= 1;
        let point_error = Point::decode_uncompressed(&uncompressed).err();
        assert_eq!(point_error, Some(UncompressedDecodeError::InvalidPoint));
        uncompressed[1..33].fill(0xFF);
        let uncompressed_canonical_error = Point::decode_uncompressed(&uncompressed).err();
        assert_eq!(uncompressed_canonical_error, Some(UncompressedDecodeError::NonCanonical));
    }

    #[test]
    fn zero_generator_multiplication_is_infinity() {
        assert!(is_infinity(&mul_generator(&Scalar::zero())));
        assert!(Point::INFINITY.to_affine().is_none());
    }

    #[test]
    fn selection_masks_are_one_hot() {
        for index in 0..32_u8 {
            let mut matches = 0_u32;
            for entry in 0..32_u8 {
                matches = matches.strict_add(u32::from(equal_digit(index, entry)));
            }
            assert_eq!(matches, 1);
            let positive = select_table(index, 0);
            let negative = select_table(index, 1);
            assert!(field::is_equivalent(positive.x_coordinate(), negative.x_coordinate()));
            assert!(field::is_zero(&field::add(positive.y_coordinate(), negative.y_coordinate())));
        }
    }

    #[test]
    fn the_comb_agrees_with_double_and_add_and_is_infinity_only_at_zero() {
        let mut generator = SplitMix64::new(0x5EC2_5611);
        let one = Scalar::one();
        let two = one.add(&one);
        let three = two.add(&one);
        let half_minus = Scalar::decode(&[
            0x7F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF,
            0xFF, 0xFF, 0x5D, 0x57, 0x6E, 0x73, 0x57, 0xA4, 0x50, 0x1D, 0xDF, 0xE9, 0x2F, 0x46,
            0x68, 0x1B, 0x20, 0xA0,
        ])
        .unwrap();
        let half_plus = half_minus.add(&one);
        let mut scalars = Vec::from([
            Scalar::one(),
            two,
            three,
            half_minus,
            half_plus,
            one.negate().sub(&one),
            one.negate(),
        ]);
        for _ in 0..64_u32 {
            let mut bytes = [0_u8; 32];
            for chunk in bytes.as_chunks_mut::<8>().0 {
                *chunk = generator.draw().to_le_bytes();
            }
            scalars.push(Scalar::reduce(&bytes));
        }
        for shift in [0_usize, 1, 42, 43, 127, 211, 214, 253, 254, 255] {
            let mut bytes = [0_u8; 32];
            bytes[31 - shift / 8] = 1_u8.unbounded_shl(u32::try_from(shift % 8).unwrap());
            scalars.push(Scalar::reduce(&bytes));
        }
        for scalar in &scalars {
            let comb = mul_generator(scalar);
            assert!(!is_infinity(&comb));
            assert_eq!(compressed(&comb), compressed(&reference_multiple(scalar)));
        }
    }

    #[test]
    fn glv_endomorphism_and_double_scalar_match_reference_on_random_draws() {
        // Verify beta^3 == 1 (mod p), lambda^3 == 1 (mod n), and lambda * G == (beta * G.x, G.y).
        let beta_cubed = field::mul(&field::square(&GLV_BETA), &GLV_BETA);
        assert!(field::is_equivalent(&beta_cubed, &FieldElement::ONE));
        let mut lambda_bytes = [0_u8; 32];
        for (chunk, word) in
            lambda_bytes.as_chunks_mut::<8>().0.iter_mut().zip(scalar::GLV_LAMBDA.iter().rev())
        {
            *chunk = word.to_be_bytes();
        }
        let lambda = Scalar::decode(&lambda_bytes).unwrap();
        assert_eq!(lambda.mul(&lambda).mul(&lambda).limbs(), Scalar::one().limbs());
        let lambda_g = reference_multiple(&lambda).to_affine().unwrap();
        assert!(field::is_equivalent(
            lambda_g.x_coordinate(),
            &field::mul(&GENERATOR.x_coordinate, &GLV_BETA)
        ));
        assert!(field::is_equivalent(lambda_g.y_coordinate(), &GENERATOR.y_coordinate));

        let mut rng = SplitMix64::new(0x6C76_5EC2);
        let mut other = reference_multiple(&Scalar::reduce(&[0x5A; 32]));
        for _ in 0..64_u32 {
            let mut b1 = [0_u8; 32];
            let mut b2 = [0_u8; 32];
            for chunk in b1.as_chunks_mut::<8>().0 {
                *chunk = rng.draw().to_le_bytes();
            }
            for chunk in b2.as_chunks_mut::<8>().0 {
                *chunk = rng.draw().to_le_bytes();
            }
            let u1 = Scalar::reduce(&b1);
            let u2 = Scalar::reduce(&b2);
            let expected = add_public(&reference_multiple(&u1), &reference_mul(&u2, &other));
            let actual = Point::mul_double_scalar_public(&u1, &u2, &other);
            assert_eq!(
                actual.to_affine().map(|affine| affine.to_compressed()),
                expected.to_affine().map(|affine| affine.to_compressed())
            );
            other = add_public(&other, &GENERATOR);
        }
    }

    #[test]
    fn public_addition_handles_equal_scaled_and_opposite_points() {
        let two = field::from_words(&[2, 0, 0, 0]);
        let four = field::square(&two);
        let eight = field::mul(&four, &two);
        let scaled = Point {
            x_coordinate: field::mul(&GENERATOR.x_coordinate, &four),
            y_coordinate: field::mul(&GENERATOR.y_coordinate, &eight),
            z_factor: two,
        };
        let expected = bytes::<33>(&evm::GROUP.rows().nth(1).unwrap(), "compressed");
        assert_eq!(compressed(&add_public(&GENERATOR, &scaled)), expected);
        assert_eq!(compressed(&add_public(&scaled, &GENERATOR)), expected);
        let opposite = Point { y_coordinate: field::negate(&GENERATOR.y_coordinate), ..GENERATOR };
        assert!(add_public(&GENERATOR, &opposite).to_affine().is_none());
        let one = Scalar::one();
        assert!(Point::mul_double_scalar_public(&one, &one, &opposite).to_affine().is_none());
        let zero = Scalar::zero();
        assert!(Point::mul_double_scalar_public(&zero, &zero, &GENERATOR).to_affine().is_none());
        let combined = Point::mul_double_scalar_public(&one, &one, &GENERATOR);
        assert_eq!(compressed(&combined), compressed(&mul_generator(&one.add(&one))));
    }

    #[test]
    fn public_double_scalar_multiplication_gives_the_recorded_multiples() {
        let rows: Vec<Row> = evm::GROUP.rows().collect();
        let zero = Scalar::zero();
        for row in &rows {
            let scalar = Scalar::decode(&bytes(row, "scalar")).unwrap();
            let product = Point::mul_double_scalar_public(&zero, &scalar, &GENERATOR);
            assert_eq!(compressed(&product), bytes::<33>(row, "compressed"));
        }
        let one = Scalar::one();
        let two = Scalar::decode(&bytes(&rows[1], "scalar")).unwrap();
        let three = Point::mul_double_scalar_public(&one, &two, &GENERATOR);
        assert_eq!(compressed(&three), bytes::<33>(&rows[2], "compressed"));
    }

    #[test]
    fn affine_distinct_addition_selects_the_present_operand() {
        let twice = doubled(&GENERATOR);
        let generator_affine = GENERATOR.to_affine().unwrap();
        let sum = added(&twice, &generator_affine, 0, 0);
        assert_eq!(compressed(&sum), compressed(&add_public(&twice, &GENERATOR)));
        let right_only = added(&Point::INFINITY, &generator_affine, 1, 0);
        assert_eq!(compressed(&right_only), compressed(&GENERATOR));
        let left_only = added(&twice, &generator_affine, 0, 1);
        assert_eq!(compressed(&left_only), compressed(&twice));
    }
}

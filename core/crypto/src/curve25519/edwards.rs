//! Points of Edwards25519, the twisted Edwards curve -x^2 + y^2 = 1 + d x^2 y^2
//! over the field, in extended coordinates.
//!
//! The methods of [`Edwards25519`] hold the data-independent timing mode
//! while they run.

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, Zeroizing};

use crate::curve25519::field::{FieldElement, FieldScratch, arithmetic};
use crate::curve25519::scalar::CanonicalScalar;
use crate::curve25519::{coordinates, double_base, fixed_base};
use crate::wipe::SecretBytes;

/// Bytes of an encoded point.
pub const ENCODED_BYTES: usize = 32;

/// Doublings that multiply a point by the cofactor 8.
const COFACTOR_DOUBLINGS: u32 = 3;

/// Position of the sign of x in the top byte of an encoding.
const SIGN_SHIFT: u32 = u8::BITS - 1;

/// A point (X : Y : Z : T) of Edwards25519 with x = X/Z, y = Y/Z and
/// xy = T/Z.
///
/// The coordinates need not be reduced: the operations keep them within the
/// bounds of the field arithmetic, and [`Edwards25519::encode`] normalizes.
#[derive(Debug, Clone)]
#[expect(
    clippy::min_ident_chars,
    reason = "x, y, z and t are the extended coordinates of Hisil, Wong, Carter and Dawson, 2008"
)]
pub struct Edwards25519 {
    /// X.
    pub x: FieldElement,
    /// Y.
    pub y: FieldElement,
    /// Z.
    pub z: FieldElement,
    /// T.
    pub t: FieldElement,
}

impl Edwards25519 {
    /// The generator of RFC 8032, x positive and y = 4/5.
    pub const BASE_POINT: Self = Self {
        x: FieldElement::from_radix51(&[
            1_738_742_601_995_546,
            1_146_398_526_822_698,
            2_070_867_633_025_821,
            562_264_141_797_630,
            587_772_402_128_613,
        ]),
        y: FieldElement::from_radix51(&[
            1_801_439_850_948_184,
            1_351_079_888_211_148,
            450_359_962_737_049,
            900_719_925_474_099,
            1_801_439_850_948_198,
        ]),
        z: FieldElement::ONE,
        t: FieldElement::from_radix51(&[
            1_841_354_044_333_475,
            16_398_895_984_059,
            755_974_180_946_558,
            900_171_276_175_154,
            1_821_297_809_914_039,
        ]),
    };
    /// The neutral element (0 : 1 : 1 : 0).
    pub const IDENTITY: Self = Self {
        x: FieldElement::ZERO,
        y: FieldElement::ONE,
        z: FieldElement::ONE,
        t: FieldElement::ZERO,
    };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the point whose compressed encoding is `bytes`, the
    /// little-endian y with the sign of x in the top bit, or `None` when no
    /// point has that y.
    ///
    /// A y of p or more is reduced. With u = y^2 - 1 and v = d y^2 + 1, the
    /// candidate x is u (u v)^((p-5)/8), kept when v x^2 = u, multiplied by
    /// the square root of -1 when v x^2 = -u, and rejected otherwise.
    #[must_use]
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Option<Self> {
        let _timing_guard = DataIndependentTiming::enable();
        let mut scratch = Zeroizing::new(FieldScratch::<5>::ZERO);
        let [affine_y, numerator, denominator, root, work] = scratch.elements_mut();
        *affine_y = arithmetic::from_bytes(bytes);
        *work = arithmetic::square(affine_y);
        *numerator = arithmetic::sub(work, &FieldElement::ONE);
        *work = arithmetic::mul(work, &FieldElement::EDWARDS_D);
        *denominator = arithmetic::add(work, &FieldElement::ONE);
        *work = arithmetic::mul(numerator, denominator);
        *work = arithmetic::pow_p58(work);
        *root = arithmetic::mul(work, numerator);
        *work = arithmetic::square(root);
        *work = arithmetic::mul(work, denominator);
        *denominator = arithmetic::sub(work, numerator);
        let is_root = arithmetic::is_zero(denominator);
        *denominator = arithmetic::add(work, numerator);
        let is_rotated_root = arithmetic::is_zero(denominator);
        if (u8::from(is_root) | u8::from(is_rotated_root)) == 0 {
            return None;
        }
        *work = arithmetic::mul(root, &FieldElement::SQRT_M1);
        arithmetic::conditional_assign(work, Choice::from_low_bit(u8::from(!is_root)), root);
        *work = arithmetic::neg(root);
        let [.., top] = *bytes;
        let flip = u8::from(arithmetic::is_negative(root)) ^ (top >> SIGN_SHIFT);
        arithmetic::conditional_assign(work, Choice::from_low_bit(flip), root);
        let product = arithmetic::mul(root, affine_y);
        Some(Self { x: *root, y: *affine_y, z: FieldElement::ONE, t: product })
    }

    /// Encodes two points with one shared field inversion via Montgomery's batch trick, for a
    /// caller already holding data-independent timing mode.
    pub(crate) fn encode_pair_in_timing(
        first: &Self,
        second: &Self,
    ) -> ([u8; ENCODED_BYTES], [u8; ENCODED_BYTES]) {
        let mut scratch = Zeroizing::new(FieldScratch::<3>::ZERO);
        let [product_z, first_inv, second_inv] = scratch.elements_mut();
        *product_z = arithmetic::mul(&first.z, &second.z);
        *product_z = arithmetic::invert(product_z);
        *first_inv = arithmetic::mul(product_z, &second.z);
        *second_inv = arithmetic::mul(product_z, &first.z);
        (encode_with_inverse(first, first_inv), encode_with_inverse(second, second_inv))
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `scalar` times the base point, through every signed radix-16
    /// digit of `scalar` and a constant-time selection from the table.
    #[must_use]
    pub fn mul_base(scalar: &CanonicalScalar) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        fixed_base::mul_base(scalar)
    }

    /// Writes `scalar` times the base point to `output`, and returns `false` when the product
    /// has x = 0, as a zero scalar gives.
    // reason: the product is written in place; returned in an `Option`, it was copied four
    // times through the caller's frame, which made sr25519 signing 624 bytes deeper.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[must_use]
    pub fn mul_base_checked(scalar: &CanonicalScalar, output: &mut Self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        *output = fixed_base::mul_base(scalar);
        !arithmetic::is_zero(&output.x)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the base point times `bytes` clamped as X25519 does, and
    /// leaves `bytes` unchanged.
    ///
    /// The clamped value is a multiple of 8 between 2^254 and 2^255, below
    /// 8L, so its reduction modulo L gives the same point.
    #[must_use]
    pub fn clamped_mul_base(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut clamped = Zeroizing::new(SecretBytes::<ENCODED_BYTES>::ZERO);
        clamped.init_in_place(|slot| *slot = *bytes);
        let canonical = CanonicalScalar::from_clamped(clamped.expose_secret_mut());
        fixed_base::mul_base(&canonical)
    }

    // laws: unverified -- wipes secret state through foreign zeroize crate
    /// Returns `base_scalar` times the base point plus `point_scalar` times
    /// `point`, in time that depends on both scalars.
    ///
    /// Signature verification uses it, where both scalars are public.
    #[must_use]
    pub fn mul_double_base_vartime(
        base_scalar: &CanonicalScalar,
        point: &Self,
        point_scalar: &CanonicalScalar,
    ) -> Self {
        double_base::mul_double_base_vartime(base_scalar, point, point_scalar)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the compressed encoding: the canonical little-endian y with
    /// the sign of x in the top bit.
    #[must_use]
    pub fn encode(&self) -> [u8; ENCODED_BYTES] {
        let _timing_guard = DataIndependentTiming::enable();
        let inverse = Zeroizing::new(arithmetic::invert(&self.z));
        encode_with_inverse(self, &inverse)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns whether the point is the identity: X = 0 and Y = Z.
    #[must_use]
    pub fn is_identity(&self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        let is_x_zero = u8::from(arithmetic::is_zero(&self.x));
        let is_y_z = u8::from(arithmetic::is_equivalent(&self.y, &self.z));
        arithmetic::opaque_predicate(is_x_zero & is_y_z)
    }

    /// Returns the point multiplied by the cofactor 8.
    // reason: out of line, so that the doublings' frame is released before verification goes
    // on: ed25519 verification peaks 160 bytes of stack lower on Cortex-M33 with it.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    #[must_use]
    pub fn clear_cofactor(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let mut output = self.clone();
        coordinates::double_repeated(COFACTOR_DOUBLINGS, &mut output);
        output
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the negated point: x and xy negated.
    #[must_use]
    pub fn neg(&self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        coordinates::neg(self)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the sum, by the complete addition law of extended
    /// coordinates.
    #[must_use]
    pub fn add(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        coordinates::add(self, other)
    }

    /// Returns the difference: the sum with the negation of `other`.
    // reason: out of line, so that the addition's temporaries are released before verification
    // goes on: ed25519 verification peaks 560 bytes of stack lower on Cortex-M33 with it.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    #[must_use]
    pub fn sub(&self, other: &Self) -> Self {
        let _timing_guard = DataIndependentTiming::enable();
        let negated = Zeroizing::new(coordinates::neg(other));
        coordinates::add(self, &negated)
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the point, or `None` when x is zero: the identity and the
    /// point of order two that signing and key generation reject.
    #[must_use]
    pub fn into_non_identity(self) -> Option<Self> {
        let _timing_guard = DataIndependentTiming::enable();
        if arithmetic::is_zero(&self.x) { None } else { Some(self) }
    }
}

/// Encodes `point` given `inverse = point.z^-1`, wiping affine temporaries on return.
fn encode_with_inverse(point: &Edwards25519, inverse: &FieldElement) -> [u8; ENCODED_BYTES] {
    let mut scratch = Zeroizing::new(FieldScratch::<2>::ZERO);
    let [affine_y, affine_x] = scratch.elements_mut();
    *affine_y = arithmetic::mul(&point.y, inverse);
    *affine_x = arithmetic::mul(&point.x, inverse);
    let mut bytes = arithmetic::encode(affine_y);
    let [.., top] = &mut bytes;
    *top ^= u8::from(arithmetic::is_negative(affine_x)) << SIGN_SHIFT;
    bytes
}

impl Zeroize for Edwards25519 {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        self.x.zeroize();
        self.y.zeroize();
        self.z.zeroize();
        self.t.zeroize();
    }
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    /// The base point times 2^254, the clamped value of every input below 8
    /// whose bits 3 to 253 are clear.
    const CLAMPED_LOW: &str = "693e47972caf527c7883ad1b39822f026f47db2ab0e1919955b8993aa04411d1";

    /// The base point times 2^254 + 8.
    const CLAMPED_EIGHT: &str = "c9877dfd1ccda6393a15aed8aba06798456798355f2a9da4e182fecd40290157";

    /// The base point times 2^254 + L - 5, the clamped value of L - 1, L
    /// and L + 1.
    const CLAMPED_ORDER: &str = "973eed452a012e957b8a9e22c1bbaa991c90d73514d8072cf85d952f5d64c6d2";

    /// The base point times 2^255 - 8, the largest clamped value.
    const CLAMPED_HIGH: &str = "12e9a68b73fd5aacdbcaf3e88c46fea6ebedb1aa84eed1842f07f8edab65e3a7";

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

    /// Returns the bytes of the little-endian hex text `text`, zero-padded to
    /// 32 bytes.
    fn hex_padded(text: &str) -> [u8; 32] {
        let mut padded = [b'0'; 64];
        // reason: the text holds at most 64 digits, which fill the front of the padding.
        for (digit, byte) in padded.iter_mut().zip(text.as_bytes()) {
            *digit = *byte;
        }
        hex(str::from_utf8(&padded).expect("hex digits are ASCII"))
    }

    /// Returns the canonical scalar of a small integer.
    fn small(value: u8) -> CanonicalScalar {
        let mut bytes = [0_u8; 32];
        bytes[0] = value;
        CanonicalScalar::decode(&bytes).expect("a small integer is below L")
    }

    /// Returns the limbs of the four coordinates of `point`.
    fn limbs(point: &Edwards25519) -> [[u64; 5]; 4] {
        [point.x.limbs, point.y.limbs, point.z.limbs, point.t.limbs]
    }

    #[test]
    fn packing_encodes_a_multiple_and_small_order_points_clear_to_the_identity() {
        let mut bytes = [0_u8; 32];
        bytes[0] = 170;
        let scalar = CanonicalScalar::decode(&bytes).unwrap();
        let mut public = Edwards25519::IDENTITY;
        assert!(Edwards25519::mul_base_checked(&scalar, &mut public));
        assert_eq!(
            public.encode(),
            hex("074bc7e0fcbd587fdbc0969444245fadc562809c8f6e97e949af62484b5b81a6")
        );
        let small_order = [
            "0000000000000000000000000000000000000000000000000000000000000000",
            "0100000000000000000000000000000000000000000000000000000000000000",
            "26e8958fc2b227b045c3f489f2ef98f0d5dfac05d3c63339b13802886d53fc05",
            "c7176a703d4dd84fba3c0b760d10670f2a2053fa2c39ccc64ec7fd7792ac037a",
            "ecffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "edffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
            "eeffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f",
        ];
        for text in small_order {
            let point = Edwards25519::decode(&hex(text)).unwrap();
            assert!(point.clear_cofactor().into_non_identity().is_none(), "{text}");
        }
    }

    #[test]
    fn the_clamped_maximum_reduces_before_multiplication() {
        let mut clamped_max = [0xFF_u8; 32];
        clamped_max[31] = 0x7F;
        let actual = Edwards25519::clamped_mul_base(&clamped_max);
        assert_eq!(
            actual.encode(),
            hex("12e9a68b73fd5aacdbcaf3e88c46fea6ebedb1aa84eed1842f07f8edab65e3a7")
        );
        assert!(CanonicalScalar::decode(&clamped_max).is_none());
        let mut at_bit_255 = [0_u8; 32];
        at_bit_255[31] = 0x80;
        assert!(CanonicalScalar::decode(&at_bit_255).is_none());
    }

    #[test]
    fn addition_and_subtraction_cancel_on_drawn_points() {
        let mut random = SplitMix64::new(0x4544_5741_5244_5331);
        for _ in 0_u32..16 {
            let mut first = [0_u8; 32];
            let mut second = [0_u8; 32];
            for byte in first.iter_mut().chain(second.iter_mut()) {
                *byte = random.draw().to_le_bytes()[0];
            }
            let left = Edwards25519::clamped_mul_base(&first);
            let right = Edwards25519::clamped_mul_base(&second);
            let mut result = left.add(&right);
            result = result.add(&right);
            result = result.sub(&right);
            result = result.sub(&right);
            assert!(result.clone().into_non_identity().is_some());
            result = result.sub(&left);
            assert!(result.into_non_identity().is_none());
            assert!(left.sub(&left).into_non_identity().is_none());
            let round_trip = left.sub(&right).add(&right).sub(&left);
            assert!(round_trip.into_non_identity().is_none());
        }
    }

    #[test]
    fn the_base_point_encodes_as_rfc_8032_gives_it() {
        let mut expected = [0x66_u8; 32];
        expected[0] = 0x58;
        assert_eq!(Edwards25519::BASE_POINT.encode(), expected);
    }

    #[test]
    fn a_zero_scalar_is_rejected_and_point_operations_agree_in_place() {
        let zero = CanonicalScalar::decode(&[0; 32]).unwrap();
        let mut point = Edwards25519::IDENTITY;
        assert!(!Edwards25519::mul_base_checked(&zero, &mut point));
        assert!(Edwards25519::mul_base_checked(&small(7), &mut point));
        let mut doubled = point.clone();
        coordinates::double_repeated(1, &mut doubled);
        assert_eq!(doubled.encode(), point.add(&point).encode());
        let negated = point.neg();
        let mut in_place = point;
        in_place = in_place.neg();
        assert_eq!(limbs(&negated), limbs(&in_place));
    }

    #[test]
    fn addition_subtraction_and_cofactor_clearing_match_independent_points() {
        let seven = Edwards25519::mul_base(&small(7));
        let thirteen = Edwards25519::mul_base(&small(13));
        let p_bytes = hex("b862409fb5c4c4123df2abf7462b88f041ad36dd6864ce872fd5472be363c5b1");
        assert_eq!(seven.encode(), p_bytes);
        assert_eq!(
            seven.add(&thirteen).encode(),
            hex("385a3c6fda7b31ddb960a916becf71bef035c571313e6a5e9d0a26b6aceb6c93")
        );
        assert_eq!(
            seven.sub(&thirteen).encode(),
            hex("f47e49f9d07ad2c1606b4d94067c41f9777d4ffda709b71da1d88628fce34d05")
        );
        assert_eq!(
            seven.clear_cofactor().encode(),
            hex("4449b48c894dc290e956c18cf525448699d6795ad6aaf6bfe5e695fa9eb535d7")
        );
        assert_eq!(Edwards25519::decode(&p_bytes).unwrap().encode(), p_bytes);
        let mut invalid = [0_u8; 32];
        invalid[0] = 2;
        assert!(Edwards25519::decode(&invalid).is_none());
        let identity_cases = [
            (Edwards25519::IDENTITY, true),
            (
                Edwards25519 {
                    x: FieldElement::ZERO,
                    y: FieldElement::ZERO,
                    z: FieldElement::ONE,
                    t: FieldElement::ZERO,
                },
                false,
            ),
            (
                Edwards25519 {
                    x: FieldElement::ONE,
                    y: FieldElement::ONE,
                    z: FieldElement::ONE,
                    t: FieldElement::ONE,
                },
                false,
            ),
        ];
        for (point, expected) in identity_cases {
            assert_eq!(point.is_identity(), expected);
        }
    }

    #[test]
    fn clamped_multiplication_agrees_with_the_independent_boundary_oracle() {
        let cases = [
            ("0000000000000000000000000000000000000000000000000000000000000000", CLAMPED_LOW),
            ("0100000000000000000000000000000000000000000000000000000000000000", CLAMPED_LOW),
            ("0700000000000000000000000000000000000000000000000000000000000000", CLAMPED_LOW),
            ("0800000000000000000000000000000000000000000000000000000000000000", CLAMPED_EIGHT),
            ("ecd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010", CLAMPED_ORDER),
            ("edd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010", CLAMPED_ORDER),
            ("eed3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010", CLAMPED_ORDER),
            ("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff3f", CLAMPED_HIGH),
            ("0000000000000000000000000000000000000000000000000000000000000040", CLAMPED_LOW),
            ("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff7f", CLAMPED_HIGH),
            ("0000000000000000000000000000000000000000000000000000000000000080", CLAMPED_LOW),
            ("ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff", CLAMPED_HIGH),
        ];
        for (input, expected) in cases {
            let bytes = hex(input);
            let before = bytes;
            assert_eq!(Edwards25519::clamped_mul_base(&bytes).encode(), hex(expected), "{input}");
            assert_eq!(bytes, before);
        }
    }

    #[test]
    fn radix16_multiplication_agrees_with_independent_point_multiplication() {
        let cases = [
            ("00", "0100000000000000000000000000000000000000000000000000000000000000"),
            ("01", "5866666666666666666666666666666666666666666666666666666666666666"),
            ("07", "b862409fb5c4c4123df2abf7462b88f041ad36dd6864ce872fd5472be363c5b1"),
            ("08", "b4b937fca95b2f1e93e41e62fc3c78818ff38a66096fad6e7973e5c90006d321"),
            ("0f", "df5c2eadc44c6d94a19a9aa118afe5ac3193d26401f76251f522ff042dfbcb92"),
            ("10", "eb2767c137ab7ad8279c078eff116ab0786ead3a2e0f989f72c37f82f2969670"),
            ("ff", "cc613540cd8c99fa4647e6e83e969761b17515dbe1896fd0a3e4358ebca65c31"),
            ("0001", "c7f66c563120140ea8d927c19a3d1b7d0e26d381aaebf56b7902f1515c75550f"),
            (
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
                "f1aa66f1ae7dc0bf301279a9bad58b5585486dc9bd05a5e45cc2fad753e06853",
            ),
            (
                "0000000000000000000000000000000000000000000000000000000000000001",
                "1ed49357e217e79dab3c5503822f2bdb561e302e24476ee6ff33242c7551d4e7",
            ),
            (
                "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff0f",
                "ee16e4099cbf9b5d456ece254ded2b241d1f5de8476d79d733cde687ef1025c9",
            ),
            (
                "0000000000000000000000000000000000000000000000000000000000000010",
                "b8421c03ad2c038eacd7982913c60229b5d4e7cfcc8b83ec35c79c74b7ad855f",
            ),
            (
                "ecd3f55c1a631258d69cf7a2def9de1400000000000000000000000000000010",
                "58666666666666666666666666666666666666666666666666666666666666e6",
            ),
        ];
        for (scalar_hex, expected) in cases {
            let scalar = CanonicalScalar::decode(&hex_padded(scalar_hex)).unwrap();
            assert_eq!(Edwards25519::mul_base(&scalar).encode(), hex(expected), "{scalar_hex}");
        }
    }

    #[test]
    fn double_base_multiplication_agrees_with_fixed_base_multiplication() {
        let mut random = SplitMix64::new(0x4442_4153_4531_3233);
        for _ in 0_u32..8 {
            let mut draws = [[0_u8; 32]; 3];
            for byte in draws.iter_mut().flatten() {
                *byte = random.draw().to_le_bytes()[0];
            }
            let [base_bytes, point_bytes, discrete_log_bytes] = draws;
            let base_scalar = CanonicalScalar::add(&base_bytes, &[0; 32]);
            let point_scalar = CanonicalScalar::add(&point_bytes, &[0; 32]);
            let discrete_log = CanonicalScalar::add(&discrete_log_bytes, &[0; 32]);
            let point = Edwards25519::mul_base(&discrete_log);
            let combined = CanonicalScalar::mul_add(
                point_scalar.expose_secret(),
                discrete_log.expose_secret(),
                base_scalar.expose_secret(),
            );
            let actual = Edwards25519::mul_double_base_vartime(&base_scalar, &point, &point_scalar);
            assert_eq!(actual.encode(), Edwards25519::mul_base(&combined).encode());
        }
        let zero = CanonicalScalar::decode(&[0; 32]).unwrap();
        let identity =
            Edwards25519::mul_double_base_vartime(&zero, &Edwards25519::BASE_POINT, &zero);
        assert!(identity.is_identity());
        let seven = Edwards25519::mul_base(&small(7));
        for (base_factor, point_factor) in [(1_u8, 0_u8), (0, 1), (1, 1), (2, 0), (0, 2), (2, 3)] {
            let expected = Edwards25519::mul_base(&small(base_factor + point_factor * 7));
            let actual = Edwards25519::mul_double_base_vartime(
                &small(base_factor),
                &seven,
                &small(point_factor),
            );
            assert_eq!(actual.encode(), expected.encode(), "base={base_factor}, pt={point_factor}");
        }
    }
}

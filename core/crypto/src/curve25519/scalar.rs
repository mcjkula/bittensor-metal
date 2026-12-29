//! The field of scalars modulo L = 2^252 + 27742317777372353535851937790883648493,
//! the order of Edwards25519's prime subgroup.
//!
//! A [`CanonicalScalar`] is a scalar below L in its 32-byte little-endian
//! encoding. Every way to obtain one checks or reduces, and the bytes are
//! wiped when it is dropped. The arithmetic works in limbs of 56 bits and
//! reduces with one Barrett step.

use core::fmt;

use bittensor_timing::{Choice, DataIndependentTiming};
use zeroize::{Zeroize, ZeroizeOnDrop, Zeroizing};

use crate::cast;
use crate::wipe::SecretBytes;

/// Bytes of an encoded scalar.
pub const ENCODED_BYTES: usize = 32;

/// Bytes of the wide integer that [`CanonicalScalar::from_wide_bytes`]
/// reduces.
pub const WIDE_BYTES: usize = 64;

/// L, little-endian.
const ORDER_BYTES: [u8; ENCODED_BYTES] = [
    0xED, 0xD3, 0xF5, 0x5C, 0x1A, 0x63, 0x12, 0x58, 0xD6, 0x9C, 0xF7, 0xA2, 0xDE, 0xF9, 0xDE, 0x14,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0x10,
];

/// Limbs of a scalar.
const LIMB_COUNT: usize = 5;

/// Limbs of a wide integer of up to 512 bits.
const WIDE_LIMB_COUNT: usize = 10;

/// Index of the top limb of a scalar, which holds the bits from 224 up.
const TOP_LIMB: usize = LIMB_COUNT - 1;

/// Coefficients of the product of two scalars in limbs.
const COEFFICIENT_COUNT: usize = 2 * LIMB_COUNT - 1;

/// Limbs of a normalized partial product: one more than a scalar's.
const NORMALIZED_COUNT: usize = LIMB_COUNT + 1;

/// Bits of a limb.
const LIMB_BITS: u32 = 56;

/// The bits of a limb.
const LIMB_MASK: u64 = (1 << LIMB_BITS) - 1;

/// Bytes of a limb.
const LIMB_BYTES: usize = 7;

/// L in limbs of 56 bits.
const ORDER_LIMBS: [u64; LIMB_COUNT] =
    [0x0012_631A_5CF5_D3ED, 0x00F9_DEA2_F79C_D658, 0x0000_0000_0000_14DE, 0, 0x0000_0000_1000_0000];

/// floor(2^512 / L) in limbs of 56 bits, the factor of the Barrett estimate.
const BARRETT_FACTOR: [u64; LIMB_COUNT] = [
    44_162_584_779_952_923,
    9_390_964_836_247_533,
    72_057_594_036_560_134,
    0x00FF_FFFF_FFFF_FFFF,
    68_719_476_735,
];

/// Bits of limb 4 below bit 248, where the estimate's dividend starts.
const ESTIMATE_SHIFT: u32 = 24;

/// Bits of the next limb that complete a limb of the estimate's dividend.
const ESTIMATE_HIGH_MASK: u64 = (1 << ESTIMATE_SHIFT) - 1;

/// Position of those bits in the limb of the dividend.
const ESTIMATE_HIGH_SHIFT: u32 = LIMB_BITS - ESTIMATE_SHIFT;

/// Bits of a limb of the product below bit 264, where the quotient starts.
const QUOTIENT_SHIFT: u32 = 40;

/// Bits of the next limb that complete a limb of the quotient.
const QUOTIENT_HIGH_MASK: u64 = (1 << QUOTIENT_SHIFT) - 1;

/// Position of those bits in the limb of the quotient.
const QUOTIENT_HIGH_SHIFT: u32 = LIMB_BITS - QUOTIENT_SHIFT;

/// Bits of limb 4 of a remainder modulo 2^264.
const TOP_LIMB_BITS: u32 = 40;

/// The bits of limb 4 of a remainder modulo 2^264.
const TOP_LIMB_MASK: u64 = (1 << TOP_LIMB_BITS) - 1;

/// Moves the sign bit of a 64-bit difference to bit 0: the borrow.
const BORROW_SHIFT: u32 = u64::BITS - 1;

/// Moves bit 15 of a byte difference to bit 0: the borrow.
const BYTE_BORROW_SHIFT: u32 = u16::BITS - 1;

/// The bits of the top byte below bit 252.
const LOW_252_TOP_MASK: u8 = 0x0F;

/// Bits of limb 4 below bit 252 (`252 - 4 * 56`), where the 4-bit quotient starts.
const TOP_QUOTIENT_SHIFT: u32 = 28;

/// Mask of the low 28 bits of limb 4 (`0..2^252`).
const TOP_LOW_MASK: u64 = (1_u64 << TOP_QUOTIENT_SHIFT) - 1;

/// The bits of the lowest byte that clamping keeps: a multiple of the
/// cofactor 8.
const CLAMP_LOW_MASK: u8 = 0xF8;

/// The bits of the top byte that clamping keeps.
const CLAMP_HIGH_MASK: u8 = 0x7F;

/// The bit of the top byte that clamping sets: bit 254.
const CLAMP_HIGH_BIT: u8 = 0x40;

/// Words of stack below the caller's frame that [`CanonicalScalar::mul_add`]'s reduction
/// reaches on the Cortex-M33, which [`bittensor_timing::wipe_stack`] clears after it.
const MUL_ADD_STACK_WORDS: usize = 304;

/// A scalar below L in its 32-byte little-endian encoding.
///
/// The bytes are wiped when the value is dropped. The type is neither
/// `Clone` nor `PartialEq`, and its `Debug` output holds no byte of it.
#[clippy::has_significant_drop]
pub struct CanonicalScalar {
    /// The encoding, below L. Wiped on drop.
    bytes: SecretBytes<ENCODED_BYTES>,
}

impl CanonicalScalar {
    /// The scalar zero, to be overwritten in its place.
    pub const ZERO: Self = Self { bytes: SecretBytes::ZERO };

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the scalar encoded by `bytes`, or `None` when the value is L
    /// or more.
    #[must_use]
    pub fn decode(bytes: &[u8; ENCODED_BYTES]) -> Option<Self> {
        let mut scalar = Self::ZERO;
        if Self::decode_into(bytes, &mut scalar) { Some(scalar) } else { None }
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the scalar encoded by `bytes` into `output`, returning `true`
    /// when the value is below L and `false` otherwise without modifying `output`.
    #[must_use]
    pub fn decode_into(bytes: &[u8; ENCODED_BYTES], output: &mut Self) -> bool {
        let _timing_guard = DataIndependentTiming::enable();
        if !is_canonical(bytes) {
            return false;
        }
        *output.bytes.expose_secret_mut() = *bytes;
        true
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the scalar of the low 252 bits of the little-endian `bytes`, which lie below
    /// 2^252 < L and need no reduction.
    #[must_use]
    pub fn from_low_252_bits(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let mut scalar = Self::ZERO;
        Self::from_low_252_bits_into(bytes, &mut scalar);
        scalar
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the scalar of the low 252 bits of the little-endian `bytes` into `output`.
    pub fn from_low_252_bits_into(bytes: &[u8; ENCODED_BYTES], output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        let target = output.bytes.expose_secret_mut();
        *target = *bytes;
        let [.., top] = target;
        *top &= LOW_252_TOP_MASK;
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns the 512-bit little-endian integer `bytes` modulo L.
    #[must_use]
    pub fn from_wide_bytes(bytes: &[u8; WIDE_BYTES]) -> Self {
        let mut scalar = Self::ZERO;
        Self::from_wide_bytes_into(bytes, &mut scalar);
        scalar
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes the 512-bit little-endian integer `bytes` modulo L into `output`.
    pub fn from_wide_bytes_into(bytes: &[u8; WIDE_BYTES], output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        let wide = Zeroizing::new(WideScalarLimbs::from_wide_bytes(bytes));
        let reduced = Zeroizing::new(wide.reduce());
        reduced.write_to_scalar(output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Clamps `bytes` in place as X25519 does, then returns its value
    /// modulo L.
    ///
    /// Clamping clears the three low bits and the top bit and sets bit 254,
    /// so the clamped value is a multiple of the cofactor.
    #[must_use]
    pub fn from_clamped(bytes: &mut [u8; ENCODED_BYTES]) -> Self {
        let mut scalar = Self::ZERO;
        Self::from_clamped_into(bytes, &mut scalar);
        scalar
    }

    /// Clamps `bytes` in place as X25519 does, then writes its value modulo L
    /// into `output`.
    // reason: barrier so that the reduction's temporaries lie in a dead frame that the
    // caller's stack wipe reaches; inlined in `Seed::public_key` on the Cortex-M33, a word of the
    // scalar stayed in that function's own frame.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn from_clamped_into(bytes: &mut [u8; ENCODED_BYTES], output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        clamp_in_place(bytes);
        let reduced = Zeroizing::new(ScalarLimbs::reduced_from_bytes(bytes));
        reduced.write_to_scalar(output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `left + right` modulo L, for any two 256-bit little-endian
    /// integers.
    #[must_use]
    pub fn add(left: &[u8; ENCODED_BYTES], right: &[u8; ENCODED_BYTES]) -> Self {
        let mut scalar = Self::ZERO;
        Self::add_into(left, right, &mut scalar);
        scalar
    }

    /// Writes `left + right` modulo L into `output`, for any two 256-bit
    /// little-endian integers.
    // reason: barrier so that spills stay out of `Keypair::derive_soft`; inlined on Cortex-M33,
    // spills left 7 words of the child scalar in that function's frame, and the soft derivation
    // export took 2,232 bytes of stack against 2,160 out of line.
    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    #[inline(never)]
    pub fn add_into(left: &[u8; ENCODED_BYTES], right: &[u8; ENCODED_BYTES], output: &mut Self) {
        let _timing_guard = DataIndependentTiming::enable();
        let left_limbs = Zeroizing::new(ScalarLimbs::reduced_from_bytes(left));
        let right_limbs = Zeroizing::new(ScalarLimbs::reduced_from_bytes(right));
        let sum = Zeroizing::new(left_limbs.add(&right_limbs));
        sum.write_to_scalar(output);
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Returns `left * right + addend` modulo L, for any three 256-bit
    /// little-endian integers.
    #[must_use]
    pub fn mul_add(
        left: &[u8; ENCODED_BYTES],
        right: &[u8; ENCODED_BYTES],
        addend: &[u8; ENCODED_BYTES],
    ) -> Self {
        let mut scalar = Self::ZERO;
        Self::mul_add_into(left, right, addend, &mut scalar);
        scalar
    }

    // laws: unverified -- runs under bittensor_timing data-independent timing barrier
    /// Writes `left * right + addend` modulo L into `output`, for any three
    /// 256-bit little-endian integers.
    pub fn mul_add_into(
        left: &[u8; ENCODED_BYTES],
        right: &[u8; ENCODED_BYTES],
        addend: &[u8; ENCODED_BYTES],
        output: &mut Self,
    ) {
        Self::mul_add_reduced_into(left, right, addend, output);
        // The reduction leaves words of its operands in the dead frame of the call.
        bittensor_timing::wipe_stack::<MUL_ADD_STACK_WORDS>();
    }

    /// Writes `left * right + addend` modulo L to `output` without running the stack wipe; for
    /// callers in this crate that run a single wider stack wipe on return.
    // reason: barrier so that its frame lies below the caller's, where the stack wipe reaches it.
    #[inline(never)]
    pub(crate) fn mul_add_reduced_into(
        left: &[u8; ENCODED_BYTES],
        right: &[u8; ENCODED_BYTES],
        addend: &[u8; ENCODED_BYTES],
        output: &mut Self,
    ) {
        let _timing_guard = DataIndependentTiming::enable();
        let left_limbs = Zeroizing::new(ScalarLimbs::unreduced_from_bytes(left));
        let right_limbs = Zeroizing::new(ScalarLimbs::unreduced_from_bytes(right));
        let addend_limbs = Zeroizing::new(ScalarLimbs::unreduced_from_bytes(addend));
        let sum = Zeroizing::new(ScalarLimbs::mul_add(&left_limbs, &right_limbs, &addend_limbs));
        sum.write_to_scalar(output);
    }

    // laws: unverified -- uses bittensor_timing constant-time mask and barrier primitives
    /// Returns `L - self`, or zero for zero.
    #[must_use]
    pub fn negate(&self) -> Self {
        let mut negated = Self::ZERO;
        self.select_negated(Choice::from_low_bit(1), negated.bytes.expose_secret_mut());
        negated
    }

    /// Writes to `output` `L - self`, or zero for zero, when `choice` is 1, and `self` when it
    /// is 0.
    ///
    /// Each byte of the difference is selected as it is computed, so that `L - self` is never
    /// held whole in registers, from where a spill or a callee's register save would put it on
    /// the stack.
    pub(crate) fn select_negated(&self, choice: Choice, output: &mut [u8; ENCODED_BYTES]) {
        let _timing_guard = DataIndependentTiming::enable();
        let mut nonzero: u8 = 0;
        for byte in self.expose_secret() {
            nonzero |= byte;
        }
        let observed = bittensor_timing::opaque(nonzero);
        let is_nonzero = (observed | observed.wrapping_neg()).wrapping_shr(u8::BITS - 1);
        let zero: u8 = 0;
        let mask = zero.wrapping_sub(bittensor_timing::opaque(is_nonzero));
        let mut borrow: u16 = 0;
        // reason: the three arrays hold 32 bytes each. A byte difference lies in [-256, 255],
        // so bit 15 of the 16-bit difference is the borrow.
        for ((result, order), byte) in output.iter_mut().zip(&ORDER_BYTES).zip(self.expose_secret())
        {
            let difference = u16::from(*order).wrapping_sub(u16::from(*byte)).wrapping_sub(borrow);
            borrow = difference >> BYTE_BORROW_SHIFT;
            *result = bittensor_timing::select(low_byte(difference) & mask, *byte, choice);
        }
    }

    /// Exposes the encoding to the one operation that needs its bytes.
    #[must_use]
    pub const fn expose_secret(&self) -> &[u8; ENCODED_BYTES] {
        self.bytes.expose_secret()
    }
}

impl Zeroize for CanonicalScalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        self.bytes.zeroize();
    }
}

impl Drop for CanonicalScalar {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn drop(&mut self) {
        self.zeroize();
    }
}

impl ZeroizeOnDrop for CanonicalScalar {}

impl fmt::Debug for CanonicalScalar {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("CanonicalScalar(<redacted>)")
    }
}

/// A scalar in limbs of 56 bits, the top limb holding the bits from 224 up.
struct ScalarLimbs {
    /// The value is the sum of limb i times 2^(56 i).
    limbs: [u64; LIMB_COUNT],
}

impl ScalarLimbs {
    /// Returns the 256-bit little-endian integer `bytes` modulo L via exact 4-bit quotient
    /// reduction.
    ///
    /// Writing `x = q * 2^252 + r` with `q in [0, 15]` and `r < 2^252`, `x == r - q * C (mod L)`
    /// where `C = L - 2^252 < 2^125`. Since `-L < -15C <= r - q * C < 2^252 < L`, one conditional
    /// addition of `L` yields the canonical residue.
    fn reduced_from_bytes(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let mut value = Zeroizing::new(Self::unreduced_from_bytes(bytes));
        let [limb0, limb1, limb2, limb3, limb4] = &mut value.limbs;
        let quotient = *limb4 >> TOP_QUOTIENT_SHIFT;
        *limb4 &= TOP_LOW_MASK;
        let prod0 = quotient.wrapping_mul(ORDER_LIMBS[0]);
        let prod1 = quotient.wrapping_mul(ORDER_LIMBS[1]).wrapping_add(prod0 >> LIMB_BITS);
        let prod2 = quotient.wrapping_mul(ORDER_LIMBS[2]).wrapping_add(prod1 >> LIMB_BITS);
        let mut borrow = sub_limb(limb0, prod0 & LIMB_MASK, 0);
        borrow = sub_limb(limb1, prod1 & LIMB_MASK, borrow);
        borrow = sub_limb(limb2, prod2, borrow);
        borrow = sub_limb(limb3, 0, borrow);
        borrow = sub_limb(limb4, 0, borrow);
        let mask = bittensor_timing::opaque_u64(0_u64.wrapping_sub(borrow));
        let mut carry: u64 = 0;
        // reason: both arrays hold five 56-bit limbs.
        for (limb, &order) in value.limbs.iter_mut().zip(&ORDER_LIMBS) {
            let sum = limb.wrapping_add(order & mask).wrapping_add(carry);
            *limb = sum & LIMB_MASK;
            carry = sum >> LIMB_BITS;
        }
        Self { limbs: value.limbs }
    }

    /// Returns the 256-bit little-endian integer `bytes` in limbs, without
    /// reduction.
    fn unreduced_from_bytes(bytes: &[u8; ENCODED_BYTES]) -> Self {
        let mut limbs = [0_u64; LIMB_COUNT];
        load_limbs(bytes, &mut limbs);
        limbs[TOP_LIMB] = top_limb(bytes);
        Self { limbs }
    }

    /// Writes the canonical scalar of limbs that hold a value below L into `output`.
    fn write_to_scalar(&self, output: &mut CanonicalScalar) {
        let (chunks, _) = output.bytes.expose_secret_mut().as_chunks_mut::<LIMB_BYTES>();
        // reason: the encoding holds four whole chunks of seven bytes, one per limb below the
        // top one.
        for (chunk, limb) in chunks.iter_mut().zip(&self.limbs) {
            let [low @ .., _] = limb.to_le_bytes();
            *chunk = low;
        }
        let [.., byte_28, byte_29, byte_30, byte_31] = output.bytes.expose_secret_mut();
        // reason: a value below L < 2^253 leaves only 29 bits for the top limb.
        let [top_0, top_1, top_2, top_3, ..] = self.limbs[TOP_LIMB].to_le_bytes();
        *byte_28 = top_0;
        *byte_29 = top_1;
        *byte_30 = top_2;
        *byte_31 = top_3;
    }

    /// Returns `self + other` modulo L for two values below L.
    fn add(&self, other: &Self) -> Self {
        let mut sum = Zeroizing::new([0_u64; LIMB_COUNT]);
        let mut subtracted = Zeroizing::new([0_u64; LIMB_COUNT]);
        let mut carry: u64 = 0;
        // reason: the three arrays hold five limbs each. Limbs below 2^56 and a carry of 0 or 1
        // give sums below 2^57.
        for ((total, left), right) in sum.iter_mut().zip(&self.limbs).zip(&other.limbs) {
            *total = left.wrapping_add(*right).wrapping_add(carry);
            carry = *total >> LIMB_BITS;
            *total &= LIMB_MASK;
        }
        let borrow = subtract_order(&sum, &mut subtracted);
        Self { limbs: bittensor_timing::select(*subtracted, *sum, choice_from_bit(borrow ^ 1)) }
    }

    /// Returns `left * right + addend` modulo L for three unreduced 256-bit
    /// values.
    ///
    /// At most five 56-bit products and a 56-bit limb of the addend meet in
    /// one coefficient, so a coefficient and its incoming carry fit 116
    /// bits; the product fits the 512 bits of the reduction.
    fn mul_add(left: &Self, right: &Self, addend: &Self) -> Self {
        let mut coefficients = Zeroizing::new([0_u128; COEFFICIENT_COUNT]);
        // reason: the five low coefficients take the five limbs of the addend.
        for (coefficient, limb) in coefficients.iter_mut().zip(&addend.limbs) {
            *coefficient = coefficient.wrapping_add(u128::from(*limb));
        }
        multiply_into(&left.limbs, &right.limbs, &mut coefficients);
        let mut product = Zeroizing::new(WideScalarLimbs { limbs: [0; WIDE_LIMB_COUNT] });
        let mut carry: u128 = 0;
        // reason: nine coefficients carry into the nine low limbs, and the last carry is the
        // tenth.
        for (limb, coefficient) in product.limbs.iter_mut().zip(coefficients.iter()) {
            let row = coefficient.wrapping_add(carry);
            *limb = cast::truncate_u128_to_u64(row) & LIMB_MASK;
            carry = row >> LIMB_BITS;
        }
        let [.., top] = &mut product.limbs;
        *top = cast::truncate_u128_to_u64(carry);
        product.reduce()
    }
}

impl Zeroize for ScalarLimbs {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        crate::wipe::u64s(&mut self.limbs);
    }
}

/// An integer of up to 512 bits in limbs of 56 bits, the top limb holding
/// the bits from 504 up.
struct WideScalarLimbs {
    /// The value is the sum of limb i times 2^(56 i).
    limbs: [u64; WIDE_LIMB_COUNT],
}

impl WideScalarLimbs {
    /// Returns the 512-bit little-endian integer `bytes` in limbs.
    fn from_wide_bytes(bytes: &[u8; WIDE_BYTES]) -> Self {
        let mut limbs = [0_u64; WIDE_LIMB_COUNT];
        load_limbs(bytes, &mut limbs);
        let [.., top_byte] = *bytes;
        let [.., top] = &mut limbs;
        *top = u64::from(top_byte);
        Self { limbs }
    }

    /// Returns the value modulo L by one Barrett reduction.
    ///
    /// The factor is floor(2^512 / L) and (2^512 mod L) + 2^248 < L, so the
    /// quotient falls short by at most one and the remainder is below 2L;
    /// one conditional subtraction ends it.
    fn reduce(&self) -> ScalarLimbs {
        let mut quotient = Zeroizing::new([0_u64; LIMB_COUNT]);
        let [_, _, _, _, high_limbs @ ..] = &self.limbs;
        // reason: limbs 4 to 9 give five overlapping pairs, one per limb of the quotient.
        for (estimate, [low, high]) in quotient.iter_mut().zip(high_limbs.array_windows()) {
            *estimate =
                (low >> ESTIMATE_SHIFT) | ((high & ESTIMATE_HIGH_MASK) << ESTIMATE_HIGH_SHIFT);
        }
        let mut coefficients = Zeroizing::new([0_u128; COEFFICIENT_COUNT]);
        multiply_into(&quotient, &BARRETT_FACTOR, &mut coefficients);
        let mut normalized = Zeroizing::new([0_u64; NORMALIZED_COUNT]);
        carry_high_coefficients(&coefficients, &mut normalized);
        // reason: the six normalized limbs give five overlapping pairs, one per limb of the
        // quotient.
        for (estimate, [low, high]) in quotient.iter_mut().zip(normalized.array_windows()) {
            *estimate =
                (low >> QUOTIENT_SHIFT) | ((high & QUOTIENT_HIGH_MASK) << QUOTIENT_HIGH_SHIFT);
        }
        let [low_coefficients @ .., _, _, _, _] = &mut *coefficients;
        low_coefficients.fill(0);
        multiply_low_into(&quotient, &mut coefficients);
        carry_low_coefficients(&coefficients, &mut normalized);
        let mut remainder = Zeroizing::new([0_u64; LIMB_COUNT]);
        self.subtract_product(&normalized, &mut remainder);
        let mut subtracted = Zeroizing::new([0_u64; LIMB_COUNT]);
        let borrow = subtract_order(&remainder, &mut subtracted);
        ScalarLimbs {
            limbs: bittensor_timing::select(*subtracted, *remainder, choice_from_bit(borrow ^ 1)),
        }
    }

    /// Writes the five low limbs of the value minus `product`, modulo
    /// 2^264, to `remainder`.
    fn subtract_product(
        &self,
        product: &[u64; NORMALIZED_COUNT],
        remainder: &mut [u64; LIMB_COUNT],
    ) {
        let mut borrow: u64 = 0;
        let [low_remainder @ .., top_remainder] = remainder;
        let [low_limbs @ .., limb4, _, _, _, _, _] = &self.limbs;
        let [low_product @ .., product4, _] = product;
        // reason: the three arrays hold the four low limbs of 56 bits.
        for ((result, limb), subtrahend) in low_remainder.iter_mut().zip(low_limbs).zip(low_product)
        {
            *result = limb & LIMB_MASK;
            let difference = result.wrapping_sub(subtrahend.wrapping_add(borrow));
            borrow = difference >> BORROW_SHIFT;
            *result = difference.wrapping_add(borrow << LIMB_BITS);
        }
        *top_remainder = limb4 & TOP_LIMB_MASK;
        let difference = top_remainder.wrapping_sub(product4.wrapping_add(borrow));
        borrow = difference >> BORROW_SHIFT;
        *top_remainder = difference.wrapping_add(borrow << TOP_LIMB_BITS);
    }
}

impl Zeroize for WideScalarLimbs {
    // laws: unverified -- wipes secret state through foreign zeroize crate
    fn zeroize(&mut self) {
        crate::wipe::u64s(&mut self.limbs);
    }
}

// laws: unverified -- runs under bittensor_timing data-independent timing barrier
/// Clamps `bytes` in place as X25519 does: the three low bits and the top
/// bit cleared, bit 254 set.
pub fn clamp(bytes: &mut [u8; ENCODED_BYTES]) {
    let _timing_guard = DataIndependentTiming::enable();
    clamp_in_place(bytes);
}

/// Clamps `bytes` in place.
const fn clamp_in_place(bytes: &mut [u8; ENCODED_BYTES]) {
    let [first, .., last] = bytes;
    *first &= CLAMP_LOW_MASK;
    *last = (*last & CLAMP_HIGH_MASK) | CLAMP_HIGH_BIT;
}

/// Returns the top limb of the 256-bit little-endian integer `bytes`: its
/// last four bytes.
fn top_limb(bytes: &[u8; ENCODED_BYTES]) -> u64 {
    let [.., byte_28, byte_29, byte_30, byte_31] = *bytes;
    u64::from(u32::from_le_bytes([byte_28, byte_29, byte_30, byte_31]))
}

/// Returns whether the little-endian `bytes` is below L, after reading every
/// byte.
// reason: one out-of-line copy keeps code size down; the Cortex-M33 `keys` signing closure
// measured 48,952 bytes of .text with it and 49,076 without.
#[inline(never)]
fn is_canonical(bytes: &[u8; ENCODED_BYTES]) -> bool {
    let mut below: u8 = 0;
    let mut equal: u8 = 1;
    // reason: both arrays hold 32 bytes, compared from the most significant.
    for (byte, order) in bytes.iter().rev().zip(ORDER_BYTES.iter().rev()) {
        let value = u16::from(*byte);
        let bound = u16::from(*order);
        below |= low_byte(value.wrapping_sub(bound) >> u8::BITS) & equal;
        equal &= low_byte((value ^ bound).wrapping_sub(1) >> u8::BITS);
    }
    bittensor_timing::opaque_predicate(below)
}

/// Writes the limbs of the whole chunks of seven bytes of `bytes` to the
/// front of `limbs`.
fn load_limbs(bytes: &[u8], limbs: &mut [u64]) {
    let (chunks, _) = bytes.as_chunks::<LIMB_BYTES>();
    // reason: the caller passes one limb for each whole chunk and more; the extra limbs are
    // written by the caller from the bytes after the last chunk.
    for (limb, chunk) in limbs.iter_mut().zip(chunks) {
        let [byte_0, byte_1, byte_2, byte_3, byte_4, byte_5, byte_6] = *chunk;
        *limb = u64::from_le_bytes([byte_0, byte_1, byte_2, byte_3, byte_4, byte_5, byte_6, 0]);
    }
}

/// Adds the products of the five limbs of `left` and of `right` into the
/// nine coefficients of `output`.
// reason: one out-of-line loop prevents full unrolling across `WideScalarLimbs::reduce` and
// `ScalarLimbs::mul_add` (-4.0 to 4.8 KB on Cortex-M33).
#[inline(never)]
fn multiply_into(
    left: &[u64; LIMB_COUNT],
    right: &[u64; LIMB_COUNT],
    output: &mut [u128; COEFFICIENT_COUNT],
) {
    for (row, left_limb) in left.iter().enumerate() {
        // reason: row `row` adds the five products of `right` from coefficient `row` on; the nine
        // coefficients hold every row.
        for (coefficient, right_limb) in output.iter_mut().skip(row).zip(right) {
            *coefficient = coefficient.wrapping_add(wide_product(*left_limb, *right_limb));
        }
    }
}

/// Adds the products of `quotient` and L that fall below 2^280 into the five
/// low coefficients of `output`.
// reason: barrier keeping 1 out-of-line 5-limb loop out of `WideScalarLimbs::reduce`.
#[inline(never)]
fn multiply_low_into(quotient: &[u64; LIMB_COUNT], output: &mut [u128; COEFFICIENT_COUNT]) {
    let [low_output @ .., _, _, _, _] = output;
    for (row, quotient_limb) in quotient.iter().enumerate() {
        // reason: row `row` stops at the fifth coefficient, so it adds the first five minus
        // `row` limbs of L: the product modulo 2^280.
        for (coefficient, order_limb) in low_output.iter_mut().skip(row).zip(&ORDER_LIMBS) {
            *coefficient = coefficient.wrapping_add(wide_product(*quotient_limb, *order_limb));
        }
    }
}

/// Carries the nine coefficients of the estimate's product and writes the
/// limbs from bit 224 up to `normalized`.
///
/// Each coefficient is at most five 56-bit products with a carry of at most
/// 60 bits, so the sum fits 128 bits.
fn carry_high_coefficients(
    coefficients: &[u128; COEFFICIENT_COUNT],
    normalized: &mut [u64; NORMALIZED_COUNT],
) {
    let mut carry: u128 = 0;
    let [low_coefficients @ .., _, _, _, _, _] = coefficients;
    let [_, _, _, _, high_coefficients @ ..] = coefficients;
    for coefficient in low_coefficients {
        let row = coefficient.wrapping_add(carry);
        carry = row >> LIMB_BITS;
    }
    let [low_normalized @ .., top] = normalized;
    // reason: the five high coefficients fill the five low limbs of `normalized`.
    for (limb, coefficient) in low_normalized.iter_mut().zip(high_coefficients) {
        let row = coefficient.wrapping_add(carry);
        carry = row >> LIMB_BITS;
        *limb = cast::truncate_u128_to_u64(row) & LIMB_MASK;
    }
    *top = cast::truncate_u128_to_u64(carry);
}

/// Carries the five low coefficients of the quotient's product into the
/// five low limbs of `normalized`, modulo 2^264.
fn carry_low_coefficients(
    coefficients: &[u128; COEFFICIENT_COUNT],
    normalized: &mut [u64; NORMALIZED_COUNT],
) {
    let mut carry: u128 = 0;
    let [low_coefficients @ .., _, _, _, _] = coefficients;
    // reason: the five low coefficients fill the five low limbs of `normalized`.
    for (limb, coefficient) in normalized.iter_mut().zip(low_coefficients) {
        let row = coefficient.wrapping_add(carry);
        carry = row >> LIMB_BITS;
        *limb = cast::truncate_u128_to_u64(row) & LIMB_MASK;
    }
    let [_, _, _, _, limb4, _] = normalized;
    *limb4 &= TOP_LIMB_MASK;
}

/// Subtracts `subtrahend + borrow` from `*limb` in radix 2^56, returning the next borrow (0 or 1).
const fn sub_limb(limb: &mut u64, subtrahend: u64, borrow: u64) -> u64 {
    let difference = limb.wrapping_sub(subtrahend.wrapping_add(borrow));
    let next_borrow = difference >> BORROW_SHIFT;
    *limb = difference.wrapping_add(next_borrow << LIMB_BITS);
    next_borrow
}

/// Writes `value - L`, with a borrow into each limb, to `output`, and
/// returns the final borrow: 1 when `value` is below L.
fn subtract_order(value: &[u64; LIMB_COUNT], output: &mut [u64; LIMB_COUNT]) -> u64 {
    let mut borrow: u64 = 0;
    // reason: the three arrays hold five limbs each. Limbs and limbs of L are below 2^56 and
    // the borrow is 0 or 1.
    for ((result, limb), order) in output.iter_mut().zip(value).zip(&ORDER_LIMBS) {
        let difference = limb.wrapping_sub(order.wrapping_add(borrow));
        borrow = difference >> BORROW_SHIFT;
        *result = difference.wrapping_add(borrow << LIMB_BITS);
    }
    borrow
}

/// Returns the choice of the lowest bit of `word`.
const fn choice_from_bit(word: u64) -> Choice {
    let [low, ..] = word.to_le_bytes();
    Choice::from_low_bit(low)
}

/// Returns the low byte of `word`.
const fn low_byte(word: u16) -> u8 {
    let [low, _] = word.to_le_bytes();
    low
}

/// Returns the 128-bit product of two limbs.
fn wide_product(left: u64, right: u64) -> u128 {
    u128::from(left).wrapping_mul(u128::from(right))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;

    use testing::SplitMix64;
    use vectors::crypto;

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

    /// Returns the scalar of a small integer.
    fn small(value: u8) -> [u8; 32] {
        let mut bytes = [0_u8; 32];
        bytes[0] = value;
        bytes
    }

    #[test]
    fn reduction_validation_negation_and_addition_agree_on_a_known_value() {
        let bytes = [
            1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5, 6, 7, 8, 1, 2, 3, 4, 5,
            6, 7, 255,
        ];
        let mut reduced = CanonicalScalar::ZERO;
        ScalarLimbs::reduced_from_bytes(&bytes).write_to_scalar(&mut reduced);
        let admitted = CanonicalScalar::decode(reduced.expose_secret()).unwrap();
        assert_eq!(
            *admitted.expose_secret(),
            hex("1e979b917937f3de71d18077f961f6ceff01030405060708010203040506070f")
        );
        let zero = CanonicalScalar::decode(&[0; 32]).unwrap();
        assert_eq!(*zero.negate().expose_secret(), [0; 32]);
        let one = CanonicalScalar::decode(&small(1)).unwrap();
        let minus_one = one.negate();
        let sum = CanonicalScalar::add(one.expose_secret(), minus_one.expose_secret());
        assert_eq!(*sum.expose_secret(), [0; 32]);
    }

    #[test]
    fn mul_add_reduces_the_largest_operands() {
        let all_ones = [0xFF; 32];
        let result = CanonicalScalar::mul_add(&all_ones, &all_ones, &all_ones);
        assert_eq!(
            *result.expose_secret(),
            hex("d14df91389432c25ad60ff9791b9fd1d67bef517d273ecce3d9a307c1b419903")
        );
    }

    #[test]
    fn boundary_rows_reduce_and_validate_as_recorded() {
        for row in crypto::CURVE25519_SCALAR.rows() {
            let input: [u8; 32] = row.get("input").unwrap().parse_bytes().unwrap();
            let expected: [u8; 32] = row.get("reduced").unwrap().parse_bytes().unwrap();
            let canonical = row.get("canonical").unwrap().as_str() == "true";
            let mut reduced = CanonicalScalar::ZERO;
            ScalarLimbs::reduced_from_bytes(&input).write_to_scalar(&mut reduced);
            assert_eq!(*reduced.expose_secret(), expected, "{input:02x?}");
            assert_eq!(CanonicalScalar::decode(&input).is_some(), canonical, "{input:02x?}");
        }
    }

    #[test]
    fn mul_add_matches_a_recorded_byte_product() {
        let left = hex("0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef");
        let right = hex("ffeeddccbbaa9988ffeeddccbbaa9988ffeeddccbbaa9988ffeeddccbbaa9988");
        let addend = hex("0011223344556677001122334455667700112233445566770011223344556677");
        let result = CanonicalScalar::mul_add(&left, &right, &addend);
        assert_eq!(
            *result.expose_secret(),
            hex("cd6627c74efe9980c14dd560b66c3e2b3a16b9509dbe0a01eec16f0430753104")
        );
    }

    #[test]
    fn mul_add_accumulates_at_the_two_to_the_fifty_two_boundary() {
        let left = hex("ffffffffffff0fffffffffffff0fffffffffffff0fffffffffffff0fffffff0f");
        let right = hex("0100000000001000000000000010ffffffffffff0f0100000000001000000008");
        let addend = hex("0000000000001001000000000010feffffffffff0f0000000000001000000004");
        let result = CanonicalScalar::mul_add(&left, &right, &addend);
        assert_eq!(
            *result.expose_secret(),
            hex("e0586704d6828b76d8645af9b9b730922cacc46061d7645a1a44c2bbb372e20c")
        );
    }

    #[test]
    fn decode_rejects_the_order_and_the_largest_encoding() {
        assert!(CanonicalScalar::decode(&ORDER_BYTES).is_none());
        assert!(CanonicalScalar::decode(&[0xFF; 32]).is_none());
        let mut below_order = ORDER_BYTES;
        below_order[0] -= 1;
        assert!(CanonicalScalar::decode(&below_order).is_some());
    }

    #[test]
    fn arithmetic_on_one_scalar_gives_the_expected_small_values() {
        let one = CanonicalScalar::decode(&small(1)).unwrap();
        let two = CanonicalScalar::add(one.expose_secret(), one.expose_secret());
        assert_eq!(*two.expose_secret(), small(2));
        let five =
            CanonicalScalar::mul_add(two.expose_secret(), two.expose_secret(), one.expose_secret());
        assert_eq!(*five.expose_secret(), small(5));
        let mut order_minus_five = ORDER_BYTES;
        order_minus_five[0] -= 5;
        assert_eq!(*five.negate().expose_secret(), order_minus_five);
        let wide = CanonicalScalar::from_wide_bytes(&[0xFF; 64]);
        assert_eq!(
            *wide.expose_secret(),
            hex("000f9c44e31106a447938568a71b0ed065bef517d273ecce3d9a307c1b419903")
        );
        let mut clamped = [0xFF; 32];
        let reduced = CanonicalScalar::from_clamped(&mut clamped);
        let mut expected_clamped = [0xFF; 32];
        expected_clamped[0] = 0xF8;
        expected_clamped[31] = 0x7F;
        assert_eq!(clamped, expected_clamped);
        assert_eq!(
            *reduced.expose_secret(),
            hex("7d344775474a7f9723b63a8be92ae76dffffffffffffffffffffffffffffff0f")
        );
    }

    #[test]
    fn clamp_clears_the_low_bits_and_the_top_bit_and_sets_bit_254() {
        let mut bytes = [0xFF; 32];
        clamp(&mut bytes);
        assert_eq!(bytes[0], 0xF8);
        assert_eq!(bytes[31], 0x7F);
        let mut zero = [0; 32];
        clamp(&mut zero);
        assert_eq!(zero[31], 0x40);
    }

    #[test]
    fn the_limbs_of_the_order_are_its_bytes() {
        let limbs = ScalarLimbs::unreduced_from_bytes(&ORDER_BYTES);
        assert_eq!(limbs.limbs, ORDER_LIMBS);
    }

    #[test]
    fn the_debug_output_holds_no_byte() {
        let scalar = CanonicalScalar::decode(&small(7)).unwrap();
        assert_eq!(format!("{scalar:?}"), "CanonicalScalar(<redacted>)");
    }

    #[test]
    fn in_place_scalar_methods_match_and_zeroize_on_drop() {
        assert!(core::mem::needs_drop::<CanonicalScalar>());
        let mut scalar = CanonicalScalar::ZERO;
        assert!(CanonicalScalar::decode_into(&small(7), &mut scalar));
        assert_eq!(*scalar.expose_secret(), small(7));
        assert!(!CanonicalScalar::decode_into(&ORDER_BYTES, &mut scalar));
        assert_eq!(*scalar.expose_secret(), small(7));

        let mut low = CanonicalScalar::ZERO;
        let high_bits = [0xFF; ENCODED_BYTES];
        CanonicalScalar::from_low_252_bits_into(&high_bits, &mut low);
        assert_eq!(
            low.expose_secret(),
            CanonicalScalar::from_low_252_bits(&high_bits).expose_secret()
        );

        let mut wide = CanonicalScalar::ZERO;
        CanonicalScalar::from_wide_bytes_into(&[0xFF; WIDE_BYTES], &mut wide);
        assert_eq!(
            wide.expose_secret(),
            CanonicalScalar::from_wide_bytes(&[0xFF; WIDE_BYTES]).expose_secret()
        );

        let mut sum = CanonicalScalar::ZERO;
        CanonicalScalar::add_into(&small(3), &small(4), &mut sum);
        assert_eq!(*sum.expose_secret(), small(7));

        let mut product = CanonicalScalar::ZERO;
        CanonicalScalar::mul_add_into(&small(2), &small(3), &small(1), &mut product);
        assert_eq!(*product.expose_secret(), small(7));

        let mut negated = [0xA5; ENCODED_BYTES];
        CanonicalScalar::ZERO.select_negated(Choice::from_low_bit(1), &mut negated);
        assert_eq!(negated, [0; ENCODED_BYTES]);
        product.select_negated(Choice::from_low_bit(0), &mut negated);
        assert_eq!(negated, small(7));

        product.zeroize();
        assert_eq!(*product.expose_secret(), [0; ENCODED_BYTES]);
    }

    /// Adds two 256-bit little-endian byte arrays modulo 2^256.
    fn add_le_bytes(
        left: &[u8; ENCODED_BYTES],
        right: &[u8; ENCODED_BYTES],
    ) -> [u8; ENCODED_BYTES] {
        let mut output = [0_u8; ENCODED_BYTES];
        let mut carry = 0_u16;
        // reason: all three arrays hold 32 bytes.
        for (slot, (&left_byte, &right_byte)) in output.iter_mut().zip(left.iter().zip(right)) {
            let sum = u16::from(left_byte) + u16::from(right_byte) + carry;
            *slot = low_byte(sum);
            carry = sum >> u8::BITS;
        }
        output
    }

    /// Subtracts `right` from `left` modulo 2^256.
    fn sub_le_bytes(
        left: &[u8; ENCODED_BYTES],
        right: &[u8; ENCODED_BYTES],
    ) -> [u8; ENCODED_BYTES] {
        let mut output = [0_u8; ENCODED_BYTES];
        let mut borrow = 0_u16;
        // reason: all three arrays hold 32 bytes.
        for (slot, (&left_byte, &right_byte)) in output.iter_mut().zip(left.iter().zip(right)) {
            let diff =
                u16::from(left_byte).wrapping_sub(u16::from(right_byte)).wrapping_sub(borrow);
            *slot = low_byte(diff);
            borrow = diff >> BYTE_BORROW_SHIFT;
        }
        output
    }

    /// Verifies exact 4-bit reduction agrees with 512-bit Barrett reduction on `input`.
    fn assert_reduced_matches_wide(input: &[u8; ENCODED_BYTES]) {
        let mut fast = CanonicalScalar::ZERO;
        ScalarLimbs::reduced_from_bytes(input).write_to_scalar(&mut fast);
        let mut wide = [0_u8; WIDE_BYTES];
        *wide.first_chunk_mut::<ENCODED_BYTES>().unwrap() = *input;
        let expected = CanonicalScalar::from_wide_bytes(&wide);
        assert_eq!(fast.expose_secret(), expected.expose_secret(), "input={input:02x?}");
        assert!(CanonicalScalar::decode(fast.expose_secret()).is_some());
    }

    #[test]
    fn exact_4bit_reduction_matches_wide_barrett_on_boundaries_and_random_draws() {
        let one = small(1);
        let l_minus_1 = sub_le_bytes(&ORDER_BYTES, &one);
        let l_plus_1 = add_le_bytes(&ORDER_BYTES, &one);
        let mut two_pow_252 = [0_u8; ENCODED_BYTES];
        two_pow_252[31] = 0x10;
        let two_pow_252_minus_1 = sub_le_bytes(&two_pow_252, &one);
        let two_pow_252_plus_1 = add_le_bytes(&two_pow_252, &one);
        let mut fifteen_l = [0_u8; ENCODED_BYTES];
        for _ in 0..15_u8 {
            fifteen_l = add_le_bytes(&fifteen_l, &ORDER_BYTES);
        }
        let fifteen_l_minus_1 = sub_le_bytes(&fifteen_l, &one);
        let fifteen_l_plus_1 = add_le_bytes(&fifteen_l, &one);
        let two_l = add_le_bytes(&ORDER_BYTES, &ORDER_BYTES);
        let two_l_minus_1 = sub_le_bytes(&two_l, &one);

        let boundaries = [
            [0_u8; ENCODED_BYTES],
            one,
            two_pow_252_minus_1,
            two_pow_252,
            two_pow_252_plus_1,
            l_minus_1,
            ORDER_BYTES,
            l_plus_1,
            two_l_minus_1,
            two_l,
            fifteen_l_minus_1,
            fifteen_l,
            fifteen_l_plus_1,
            [0xFF_u8; ENCODED_BYTES],
        ];

        for boundary in &boundaries {
            assert_reduced_matches_wide(boundary);
        }
        let mut reduced_fifteen_l = CanonicalScalar::ZERO;
        ScalarLimbs::reduced_from_bytes(&fifteen_l).write_to_scalar(&mut reduced_fifteen_l);
        assert_eq!(*reduced_fifteen_l.expose_secret(), [0_u8; ENCODED_BYTES]);

        let mut rng = SplitMix64::new(0x2551_95CA_1A40_0001);
        for _ in 0..1_000_u32 {
            let mut input = [0_u8; ENCODED_BYTES];
            for chunk in input.as_chunks_mut::<8>().0 {
                *chunk = rng.draw().to_le_bytes();
            }
            assert_reduced_matches_wide(&input);
        }
    }
}

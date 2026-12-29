//! The products of the six-limb base field Fp: 64-bit CIOS and 32-bit UMAAL CIOS
//! multiplication, squaring, double-width unreduced accumulators (`FpDouble`), and
//! slice-based sum of products.

use bittensor_timing::Choice;

use crate::bls12_381::field::{self, Fp, montgomery};

mod narrow;

/// Limbs of a double-width product.
pub(crate) const WIDE_LIMBS: usize = 2 * field::FP_LIMBS;

/// Limbs of the double-width square that one limb of the operand squares into.
const WIDE_PER_LIMB: usize = WIDE_LIMBS / field::FP_LIMBS;

/// Shifts the top bit of a limb down to bit 0.
const TOP_BIT: u32 = u64::BITS - 1;

/// Maximum number of terms [`sum_products`] accepts without overflowing the top accumulator word
/// (for 9 terms, `(9 + 1) * p_5 > 2^64`).
const MAX_SUM_PRODUCT_TERMS: usize = 8;

/// Target-specific `Fp` Montgomery multiplication and wide-reduction backend.
trait ProductBackend {
    /// Returns `left * right / R` modulo p, reduced.
    fn mul(left: &[u64; field::FP_LIMBS], right: &[u64; field::FP_LIMBS])
    -> [u64; field::FP_LIMBS];

    /// Returns `value^2 / R` modulo p, reduced.
    fn square(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS];

    /// Returns the unreduced 12-limb product `left * right`.
    fn mul_unreduced(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
    ) -> [u64; WIDE_LIMBS];

    /// Returns `wide / R` modulo p, reduced.
    fn reduce_wide(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS];
}

/// 64-bit CIOS multiplication and unrolled squaring/reduction backend.
struct WideBackend;

/// 32-bit `UMAAL` CIOS multiplication and reduction backend.
struct NarrowBackend;

impl ProductBackend for WideBackend {
    // laws: unverified -- multiplies multi-limb Montgomery arrays via CIOS loops
    fn mul(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
    ) -> [u64; field::FP_LIMBS] {
        mul_wide(left, right)
    }

    // laws: unverified -- squares multi-limb Montgomery arrays via CIOS loops
    fn square(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
        square_wide(value)
    }

    // laws: unverified -- unrolled 6x6 multi-limb product exceeds SMT step bound
    fn mul_unreduced(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
    ) -> [u64; WIDE_LIMBS] {
        mul_unreduced_wide(left, right)
    }

    // laws: unverified -- unrolled 12-limb Montgomery reduction exceeds SMT step bound
    fn reduce_wide(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
        reduce_wide_64(wide)
    }
}

impl ProductBackend for NarrowBackend {
    // laws: unverified -- multiplies 32-bit limb slices via UMAAL CIOS loops
    fn mul(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
    ) -> [u64; field::FP_LIMBS] {
        narrow::mul(left, right)
    }

    // laws: unverified -- squares 32-bit limb slices via UMAAL CIOS loops
    fn square(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
        narrow::mul(value, value)
    }

    // laws: unverified -- computes 32-bit unreduced product via array iteration
    fn mul_unreduced(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
    ) -> [u64; WIDE_LIMBS] {
        narrow::mul_unreduced(left, right)
    }

    // laws: unverified -- reduces 32-bit wide limbs via mutable slice splitting
    fn reduce_wide(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
        narrow::reduce_wide(wide)
    }
}

const _: (WideBackend, NarrowBackend) = (WideBackend, NarrowBackend);

/// Unreduced double-width Fp accumulator in `[0, p * 2^384)` (768 bits).
///
/// Because `2^384 / p > 9.84`, sums and Karatsuba products up to `9 * p^2` stay strictly below
/// `p * 2^384` and reduce in one Montgomery pass plus one conditional subtraction.
#[derive(Debug, Clone, Copy)]
pub(crate) struct FpDouble {
    /// Twelve little-endian 64-bit limbs, strictly below `p * 2^384`.
    limbs: [u64; WIDE_LIMBS],
}

impl FpDouble {
    /// Zero accumulator.
    pub(crate) const ZERO: Self = Self { limbs: [0; WIDE_LIMBS] };

    /// Writes the unreduced 12-limb product `left * right < p^2 < p * 2^384` into `output`.
    pub(crate) fn mul_into(left: &Fp, right: &Fp, output: &mut Self) {
        Self::mul_raw_into(left.montgomery_limbs(), right.montgomery_limbs(), output);
    }

    /// Writes the unreduced 12-limb product `left * right` into `output`, valid for operands
    /// `< 2p`.
    pub(crate) fn mul_raw_into(
        left: &[u64; field::FP_LIMBS],
        right: &[u64; field::FP_LIMBS],
        output: &mut Self,
    ) {
        output.limbs = mul_unreduced(left, right);
    }

    /// Reduces `self` by one Montgomery reduction `(self / R) mod p` into a canonical [`Fp`].
    pub(crate) fn reduce(&self) -> Fp {
        Fp::from_montgomery(&reduce_wide(&self.limbs))
    }

    /// Adds `other` into `self` modulo `p * 2^384`, keeping `self` in `[0, p * 2^384)`.
    pub(crate) fn add_mod_assign(&mut self, other: &Self) {
        add_wide_assign(&mut self.limbs, &other.limbs);
        let [_, _, _, _, _, _, h0, h1, h2, h3, h4, h5] = self.limbs;
        let reduced =
            montgomery::conditional_subtract(&[h0, h1, h2, h3, h4, h5], &montgomery::FP_MODULUS);
        if let Some(high) = self.limbs.last_chunk_mut::<{ field::FP_LIMBS }>() {
            *high = reduced;
        }
    }

    /// Subtracts `other` from `self` modulo `p * 2^384`, keeping `self` in `[0, p * 2^384)`.
    pub(crate) fn sub_mod_assign(&mut self, other: &Self) {
        let borrow = sub_wide_assign(&mut self.limbs, &other.limbs);
        let addend = bittensor_timing::select(
            *montgomery::FP_MODULUS.limbs(),
            [0; field::FP_LIMBS],
            Choice::from_low_bit(u8::from(borrow)),
        );
        let [_, _, _, _, _, _, h0, h1, h2, h3, h4, h5] = self.limbs;
        let adjusted = montgomery::add_unreduced_fp(&[h0, h1, h2, h3, h4, h5], &addend);
        if let Some(high) = self.limbs.last_chunk_mut::<{ field::FP_LIMBS }>() {
            *high = adjusted;
        }
    }

    /// Subtracts `other` from `self` without modular adjustment, for callers proving `self >= other`.
    pub(crate) fn sub_raw_assign(&mut self, other: &Self) {
        let _: bool = sub_wide_assign(&mut self.limbs, &other.limbs);
    }
}

/// Adds `right` into `left` in place (operands `< p * 2^384` never overflow 12 limbs).
#[cfg(target_pointer_width = "64")]
fn add_wide_assign(left: &mut [u64; WIDE_LIMBS], right: &[u64; WIDE_LIMBS]) {
    let mut carry = false;
    // reason: both arrays hold `WIDE_LIMBS` limbs by their types.
    for (slot, &right_word) in left.iter_mut().zip(right) {
        (*slot, carry) = slot.carrying_add(right_word, carry);
    }
}

/// Adds `right` into `left` in place (operands `< p * 2^384` never overflow 12 limbs).
#[cfg(not(target_pointer_width = "64"))]
fn add_wide_assign(left: &mut [u64; WIDE_LIMBS], right: &[u64; WIDE_LIMBS]) {
    let mut carry: u64 = 0;
    // reason: both arrays hold `WIDE_LIMBS` limbs by their types.
    for (slot, &right_word) in left.iter_mut().zip(right) {
        *slot = montgomery::add_with_carry(*slot, right_word, &mut carry);
    }
}

/// Subtracts `right` from `left` in place and returns whether the subtraction borrowed.
#[cfg(target_pointer_width = "64")]
fn sub_wide_assign(left: &mut [u64; WIDE_LIMBS], right: &[u64; WIDE_LIMBS]) -> bool {
    let mut borrow = false;
    // reason: both arrays hold `WIDE_LIMBS` limbs by their types.
    for (slot, &right_word) in left.iter_mut().zip(right) {
        (*slot, borrow) = slot.borrowing_sub(right_word, borrow);
    }
    borrow
}

/// Subtracts `right` from `left` in place and returns whether the subtraction borrowed.
#[cfg(not(target_pointer_width = "64"))]
fn sub_wide_assign(left: &mut [u64; WIDE_LIMBS], right: &[u64; WIDE_LIMBS]) -> bool {
    let mut carry: u64 = 1;
    // reason: both arrays hold `WIDE_LIMBS` limbs by their types.
    for (slot, &right_word) in left.iter_mut().zip(right) {
        *slot = montgomery::add_with_carry(*slot, !right_word, &mut carry);
    }
    carry == 0
}

/// Returns `left * right / R` modulo p, reduced.
#[cfg(target_pointer_width = "64")]
pub(crate) fn mul(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    WideBackend::mul(left, right)
}

/// Returns `left * right / R` modulo p, reduced.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn mul(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    NarrowBackend::mul(left, right)
}

/// Returns `value^2 / R` modulo p, reduced.
#[cfg(target_pointer_width = "64")]
pub(crate) fn square(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    WideBackend::square(value)
}

/// Returns `value^2 / R` modulo p, reduced.
#[cfg(not(target_pointer_width = "64"))]
pub(crate) fn square(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    NarrowBackend::square(value)
}

/// Returns the unreduced 12-limb product `left * right`.
#[cfg(target_pointer_width = "64")]
fn mul_unreduced(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; WIDE_LIMBS] {
    WideBackend::mul_unreduced(left, right)
}

/// Returns the unreduced 12-limb product `left * right`.
#[cfg(not(target_pointer_width = "64"))]
fn mul_unreduced(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; WIDE_LIMBS] {
    NarrowBackend::mul_unreduced(left, right)
}

/// Returns `wide / R` modulo p, reduced.
#[cfg(target_pointer_width = "64")]
fn reduce_wide(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
    WideBackend::reduce_wide(wide)
}

/// Returns `wide / R` modulo p, reduced.
#[cfg(not(target_pointer_width = "64"))]
fn reduce_wide(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
    NarrowBackend::reduce_wide(wide)
}

/// Returns `left * right / R` modulo p, reduced, via 64-bit CIOS.
fn mul_wide(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; field::FP_LIMBS] {
    let mut r0: u64 = 0;
    let mut r1: u64 = 0;
    let mut r2: u64 = 0;
    let mut r3: u64 = 0;
    let mut r4: u64 = 0;
    let mut r5: u64 = 0;
    let [l0, l1, l2, l3, l4, l5] = *left;
    let [m0, m1, m2, m3, m4, m5] = *montgomery::FP_MODULUS.limbs();
    for &word in right {
        let mut carry1: u64 = 0;
        r0 = montgomery::multiply_accumulate(r0, l0, word, &mut carry1);
        // reason: the Montgomery reduction factor intentionally wraps modulo 2^64.
        let factor = r0.wrapping_mul(montgomery::FP_MODULUS.inverse());
        let mut carry2: u64 = 0;
        let _: u64 = montgomery::multiply_accumulate(r0, factor, m0, &mut carry2);
        r1 = montgomery::multiply_accumulate(r1, l1, word, &mut carry1);
        r0 = montgomery::multiply_accumulate(r1, factor, m1, &mut carry2);
        r2 = montgomery::multiply_accumulate(r2, l2, word, &mut carry1);
        r1 = montgomery::multiply_accumulate(r2, factor, m2, &mut carry2);
        r3 = montgomery::multiply_accumulate(r3, l3, word, &mut carry1);
        r2 = montgomery::multiply_accumulate(r3, factor, m3, &mut carry2);
        r4 = montgomery::multiply_accumulate(r4, l4, word, &mut carry1);
        r3 = montgomery::multiply_accumulate(r4, factor, m4, &mut carry2);
        r5 = montgomery::multiply_accumulate(r5, l5, word, &mut carry1);
        r4 = montgomery::multiply_accumulate(r5, factor, m5, &mut carry2);
        // reason: `p < 2^381`, so `carry1 + carry2 < 2^62 < 2^64`.
        r5 = carry1.wrapping_add(carry2);
    }
    montgomery::conditional_subtract(&[r0, r1, r2, r3, r4, r5], &montgomery::FP_MODULUS)
}

/// Returns `value^2 / R` modulo p, reduced: the cross products once, doubled, then the squares
/// of the limbs.
fn square_wide(value: &[u64; field::FP_LIMBS]) -> [u64; field::FP_LIMBS] {
    let mut wide = [0_u64; WIDE_LIMBS];
    {
        let [_, w1, w2, w3, w4, w5, w6, w7, w8, w9, w10, _] = &mut wide;
        let [v0, v1, v2, v3, v4, v5] = *value;
        let mut carry: u64 = 0;
        *w1 = montgomery::multiply_accumulate(*w1, v0, v1, &mut carry);
        *w2 = montgomery::multiply_accumulate(*w2, v0, v2, &mut carry);
        *w3 = montgomery::multiply_accumulate(*w3, v0, v3, &mut carry);
        *w4 = montgomery::multiply_accumulate(*w4, v0, v4, &mut carry);
        *w5 = montgomery::multiply_accumulate(*w5, v0, v5, &mut carry);
        *w6 = carry;
        carry = 0;
        *w3 = montgomery::multiply_accumulate(*w3, v1, v2, &mut carry);
        *w4 = montgomery::multiply_accumulate(*w4, v1, v3, &mut carry);
        *w5 = montgomery::multiply_accumulate(*w5, v1, v4, &mut carry);
        *w6 = montgomery::multiply_accumulate(*w6, v1, v5, &mut carry);
        *w7 = carry;
        carry = 0;
        *w5 = montgomery::multiply_accumulate(*w5, v2, v3, &mut carry);
        *w6 = montgomery::multiply_accumulate(*w6, v2, v4, &mut carry);
        *w7 = montgomery::multiply_accumulate(*w7, v2, v5, &mut carry);
        *w8 = carry;
        carry = 0;
        *w7 = montgomery::multiply_accumulate(*w7, v3, v4, &mut carry);
        *w8 = montgomery::multiply_accumulate(*w8, v3, v5, &mut carry);
        *w9 = carry;
        carry = 0;
        *w9 = montgomery::multiply_accumulate(*w9, v4, v5, &mut carry);
        *w10 = carry;
    }
    let mut carry_bit: u64 = 0;
    for slot in wide.iter_mut().skip(1) {
        let next = *slot >> TOP_BIT;
        *slot = (*slot << 1_u32) | carry_bit;
        carry_bit = next;
    }
    let mut carry: u64 = 0;
    let (pairs, _) = wide.as_chunks_mut::<WIDE_PER_LIMB>();
    // reason: the square holds two limbs for each limb of the operand.
    for ([low, high], &limb) in pairs.iter_mut().zip(value) {
        *low = montgomery::multiply_accumulate(*low, limb, limb, &mut carry);
        let (sum, overflow) = high.overflowing_add(carry);
        *high = sum;
        carry = u64::from(overflow);
    }
    reduce_wide_64(&wide)
}

/// Returns the unreduced 12-limb product `left * right`.
fn mul_unreduced_wide(
    left: &[u64; field::FP_LIMBS],
    right: &[u64; field::FP_LIMBS],
) -> [u64; WIDE_LIMBS] {
    let [l0, l1, l2, l3, l4, l5] = *left;
    let [r0, r1, r2, r3, r4, r5] = *right;

    let mut carry: u64 = 0;
    let w0 = montgomery::multiply_accumulate(0, l0, r0, &mut carry);
    let mut w1 = montgomery::multiply_accumulate(0, l1, r0, &mut carry);
    let mut w2 = montgomery::multiply_accumulate(0, l2, r0, &mut carry);
    let mut w3 = montgomery::multiply_accumulate(0, l3, r0, &mut carry);
    let mut w4 = montgomery::multiply_accumulate(0, l4, r0, &mut carry);
    let mut w5 = montgomery::multiply_accumulate(0, l5, r0, &mut carry);
    let mut w6 = carry;

    carry = 0;
    w1 = montgomery::multiply_accumulate(w1, l0, r1, &mut carry);
    w2 = montgomery::multiply_accumulate(w2, l1, r1, &mut carry);
    w3 = montgomery::multiply_accumulate(w3, l2, r1, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, l3, r1, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, l4, r1, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, l5, r1, &mut carry);
    let mut w7 = carry;

    carry = 0;
    w2 = montgomery::multiply_accumulate(w2, l0, r2, &mut carry);
    w3 = montgomery::multiply_accumulate(w3, l1, r2, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, l2, r2, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, l3, r2, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, l4, r2, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, l5, r2, &mut carry);
    let mut w8 = carry;

    carry = 0;
    w3 = montgomery::multiply_accumulate(w3, l0, r3, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, l1, r3, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, l2, r3, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, l3, r3, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, l4, r3, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, l5, r3, &mut carry);
    let mut w9 = carry;

    carry = 0;
    w4 = montgomery::multiply_accumulate(w4, l0, r4, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, l1, r4, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, l2, r4, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, l3, r4, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, l4, r4, &mut carry);
    w9 = montgomery::multiply_accumulate(w9, l5, r4, &mut carry);
    let mut w10 = carry;

    carry = 0;
    w5 = montgomery::multiply_accumulate(w5, l0, r5, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, l1, r5, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, l2, r5, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, l3, r5, &mut carry);
    w9 = montgomery::multiply_accumulate(w9, l4, r5, &mut carry);
    w10 = montgomery::multiply_accumulate(w10, l5, r5, &mut carry);
    let w11 = carry;

    [w0, w1, w2, w3, w4, w5, w6, w7, w8, w9, w10, w11]
}

/// Returns `wide / R` modulo p, reduced.
#[expect(
    clippy::too_many_lines,
    reason = "fully unrolled 6-step Montgomery reduction keeps all 12 limbs in registers"
)]
fn reduce_wide_64(wide: &[u64; WIDE_LIMBS]) -> [u64; field::FP_LIMBS] {
    let [m0, m1, m2, m3, m4, m5] = *montgomery::FP_MODULUS.limbs();
    let inv = montgomery::FP_MODULUS.inverse();
    let [
        w0,
        mut w1,
        mut w2,
        mut w3,
        mut w4,
        mut w5,
        mut w6,
        mut w7,
        mut w8,
        mut w9,
        mut w10,
        mut w11,
    ] = *wide;

    let mut carry: u64 = 0;
    // reason: the Montgomery reduction factors intentionally wrap modulo 2^64.
    let f0 = w0.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w0, f0, m0, &mut carry);
    w1 = montgomery::multiply_accumulate(w1, f0, m1, &mut carry);
    w2 = montgomery::multiply_accumulate(w2, f0, m2, &mut carry);
    w3 = montgomery::multiply_accumulate(w3, f0, m3, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, f0, m4, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, f0, m5, &mut carry);
    let mut carry2: bool;
    (w6, carry2) = w6.carrying_add(carry, false);

    carry = 0;
    let f1 = w1.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w1, f1, m0, &mut carry);
    w2 = montgomery::multiply_accumulate(w2, f1, m1, &mut carry);
    w3 = montgomery::multiply_accumulate(w3, f1, m2, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, f1, m3, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, f1, m4, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, f1, m5, &mut carry);
    (w7, carry2) = w7.carrying_add(carry, carry2);

    carry = 0;
    let f2 = w2.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w2, f2, m0, &mut carry);
    w3 = montgomery::multiply_accumulate(w3, f2, m1, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, f2, m2, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, f2, m3, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, f2, m4, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, f2, m5, &mut carry);
    (w8, carry2) = w8.carrying_add(carry, carry2);

    carry = 0;
    let f3 = w3.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w3, f3, m0, &mut carry);
    w4 = montgomery::multiply_accumulate(w4, f3, m1, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, f3, m2, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, f3, m3, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, f3, m4, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, f3, m5, &mut carry);
    (w9, carry2) = w9.carrying_add(carry, carry2);

    carry = 0;
    let f4 = w4.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w4, f4, m0, &mut carry);
    w5 = montgomery::multiply_accumulate(w5, f4, m1, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, f4, m2, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, f4, m3, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, f4, m4, &mut carry);
    w9 = montgomery::multiply_accumulate(w9, f4, m5, &mut carry);
    (w10, carry2) = w10.carrying_add(carry, carry2);

    carry = 0;
    let f5 = w5.wrapping_mul(inv);
    let _: u64 = montgomery::multiply_accumulate(w5, f5, m0, &mut carry);
    w6 = montgomery::multiply_accumulate(w6, f5, m1, &mut carry);
    w7 = montgomery::multiply_accumulate(w7, f5, m2, &mut carry);
    w8 = montgomery::multiply_accumulate(w8, f5, m3, &mut carry);
    w9 = montgomery::multiply_accumulate(w9, f5, m4, &mut carry);
    w10 = montgomery::multiply_accumulate(w10, f5, m5, &mut carry);
    (w11, _) = w11.carrying_add(carry, carry2);

    montgomery::conditional_subtract(&[w6, w7, w8, w9, w10, w11], &montgomery::FP_MODULUS)
}

/// Returns the sum of the products `left[i] * right[i]` divided by R modulo p, reduced once at
/// the end.
pub(crate) fn sum_products<const T: usize>(
    left: &[&Fp; T],
    right: &[&Fp; T],
) -> [u64; field::FP_LIMBS] {
    const {
        assert!(
            T <= MAX_SUM_PRODUCT_TERMS,
            "sum_products accepts at most eight terms without overflowing u64"
        );
    }
    sum_products_slices(left, right)
}

/// Shared non-generic implementation of [`sum_products`] so all term counts compile to one body.
// reason: collapses monomorphized `N=2` and `N=6` sum-of-products loops into one compact slice
// implementation (-2.1 KB Cortex-M33 flash).
#[inline(never)]
fn sum_products_slices(left: &[&Fp], right: &[&Fp]) -> [u64; field::FP_LIMBS] {
    let mut row = [0_u64; field::FP_LIMBS + 1];
    let [m0, m1, m2, m3, m4, m5] = *montgomery::FP_MODULUS.limbs();
    for limb_index in 0..field::FP_LIMBS {
        // reason: callers pass equal-length arrays via `sum_products::<T>`.
        for (left_term, right_term) in left.iter().zip(right) {
            let Some(&word) = left_term.montgomery_limbs().get(limb_index) else { continue };
            let mut carry: u64 = 0;
            let [body @ .., top] = &mut row;
            // reason: `body` and `right_term` both have `FP_LIMBS` limbs.
            for (slot, &right_word) in body.iter_mut().zip(right_term.montgomery_limbs().iter()) {
                *slot = montgomery::multiply_accumulate(*slot, word, right_word, &mut carry);
            }
            // reason: at most `MAX_SUM_PRODUCT_TERMS = 8` terms, so top word stays below `2^64`.
            *top = top.wrapping_add(carry);
        }
        let [r0, r1, r2, r3, r4, r5, r6] = row;
        // reason: the Montgomery reduction factor intentionally wraps modulo 2^64.
        let factor = r0.wrapping_mul(montgomery::FP_MODULUS.inverse());
        let mut carry: u64 = 0;
        let _: u64 = montgomery::multiply_accumulate(r0, factor, m0, &mut carry);
        let n0 = montgomery::multiply_accumulate(r1, factor, m1, &mut carry);
        let n1 = montgomery::multiply_accumulate(r2, factor, m2, &mut carry);
        let n2 = montgomery::multiply_accumulate(r3, factor, m3, &mut carry);
        let n3 = montgomery::multiply_accumulate(r4, factor, m4, &mut carry);
        let n4 = montgomery::multiply_accumulate(r5, factor, m5, &mut carry);
        // reason: top carry stays below `2^64` for up to `MAX_SUM_PRODUCT_TERMS` terms.
        let n5 = r6.wrapping_add(carry);
        row = [n0, n1, n2, n3, n4, n5, 0];
    }
    let [r0, r1, r2, r3, r4, r5, _] = row;
    montgomery::conditional_subtract(&[r0, r1, r2, r3, r4, r5], &montgomery::FP_MODULUS)
}

#[cfg(test)]
mod tests {
    use testing::SplitMix64;

    use super::*;

    #[test]
    fn narrow_u32_cios_matches_64bit_mul_and_wide_reduction() {
        let mut rng = SplitMix64::new(0x554D_4141_4C33_3231);
        for _ in 0_u32..128_u32 {
            let left = montgomery::conditional_subtract(
                &[rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw() >> 4_u32],
                &montgomery::FP_MODULUS,
            );
            let right = montgomery::conditional_subtract(
                &[rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw(), rng.draw() >> 4_u32],
                &montgomery::FP_MODULUS,
            );
            assert_eq!(narrow::mul(&left, &right), mul_wide(&left, &right));
            let wide_64 = mul_unreduced_wide(&left, &right);
            let wide_32 = narrow::mul_unreduced(&left, &right);
            assert_eq!(wide_32, wide_64);
            assert_eq!(narrow::reduce_wide(&wide_32), reduce_wide_64(&wide_64));
        }
    }
}

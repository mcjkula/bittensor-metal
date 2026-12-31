//! Shared 6-limb (384-bit) constant-time modular and Montgomery CIOS arithmetic for P-384 `Fp`
//! and `Fn`.

use crate::cast;

/// Number of 64-bit limbs in a 384-bit integer.
pub(crate) const LIMBS: usize = 6;

/// Bytes in a 384-bit big-endian integer.
pub(crate) const ENCODED_BYTES: usize = 48;

/// `(a + b * c + carry) -> (lo, hi)` using widening 128-bit arithmetic.
#[inline]
fn mac(accumulator: u64, left: u64, right: u64, carry: u64) -> (u64, u64) {
    let wide = u128::from(accumulator)
        .wrapping_add(u128::from(left).wrapping_mul(u128::from(right)))
        .wrapping_add(u128::from(carry));
    (cast::truncate_u128_to_u64(wide), cast::truncate_u128_to_u64(wide >> 64_u32))
}

/// Returns `u64::MAX` iff `flag != 0` and `0` iff `flag == 0`, without branches.
#[inline]
pub(crate) const fn mask_from_nonzero(flag: u64) -> u64 {
    let bit = (flag | flag.wrapping_neg()) >> 63_u32;
    0_u64.wrapping_sub(bit)
}

/// Returns `u64::MAX` iff `value == 0` and `0` otherwise, without branches.
#[inline]
pub(crate) const fn is_zero_mask(value: &[u64; LIMBS]) -> u64 {
    let combined = value[0] | value[1] | value[2] | value[3] | value[4] | value[5];
    !mask_from_nonzero(combined)
}

/// Returns `true` iff all 6 limbs are zero, in constant time.
#[inline]
pub(crate) fn is_zero(value: &[u64; LIMBS]) -> bool {
    let combined = value[0] | value[1] | value[2] | value[3] | value[4] | value[5];
    bittensor_timing::is_zero_u64(combined)
}

/// Returns `true` iff `left == right`, in constant time.
#[inline]
pub(crate) fn ct_eq(left: &[u64; LIMBS], right: &[u64; LIMBS]) -> bool {
    let diff = (left[0] ^ right[0])
        | (left[1] ^ right[1])
        | (left[2] ^ right[2])
        | (left[3] ^ right[3])
        | (left[4] ^ right[4])
        | (left[5] ^ right[5]);
    bittensor_timing::is_zero_u64(diff)
}

/// Constant-time selection: returns `if_true` when `mask == u64::MAX`, `if_false` when `mask == 0`.
#[inline]
pub(crate) const fn ct_select(
    if_false: &[u64; LIMBS],
    if_true: &[u64; LIMBS],
    mask: u64,
) -> [u64; LIMBS] {
    [
        if_false[0] ^ (mask & (if_false[0] ^ if_true[0])),
        if_false[1] ^ (mask & (if_false[1] ^ if_true[1])),
        if_false[2] ^ (mask & (if_false[2] ^ if_true[2])),
        if_false[3] ^ (mask & (if_false[3] ^ if_true[3])),
        if_false[4] ^ (mask & (if_false[4] ^ if_true[4])),
        if_false[5] ^ (mask & (if_false[5] ^ if_true[5])),
    ]
}

/// Subtracts `right` from `left`, returning `(difference, borrow)` (`borrow in {0, 1}`).
#[inline]
pub(crate) fn sbb_limbs(left: &[u64; LIMBS], right: &[u64; LIMBS]) -> ([u64; LIMBS], u64) {
    let mut output = [0_u64; LIMBS];
    let mut borrow: u64 = 0;
    // reason: `left` and `right` both have `LIMBS` (6) elements.
    let operands = left.iter().zip(right.iter());
    // reason: `output` and `operands` both have `LIMBS` (6) elements.
    for (slot, (&lhs, &rhs)) in output.iter_mut().zip(operands) {
        let (diff1, b1) = lhs.overflowing_sub(rhs);
        let (diff2, b2) = diff1.overflowing_sub(borrow);
        *slot = diff2;
        borrow = u64::from(b1).wrapping_add(u64::from(b2));
    }
    (output, borrow)
}

/// Adds `right` to `left`, returning `(sum, carry)` (`carry in {0, 1}`).
#[inline]
pub(crate) fn adc_limbs(left: &[u64; LIMBS], right: &[u64; LIMBS]) -> ([u64; LIMBS], u64) {
    let mut output = [0_u64; LIMBS];
    let mut carry: u64 = 0;
    // reason: `left` and `right` both have `LIMBS` (6) elements.
    let operands = left.iter().zip(right.iter());
    // reason: `output` and `operands` both have `LIMBS` (6) elements.
    for (slot, (&lhs, &rhs)) in output.iter_mut().zip(operands) {
        let (sum1, c1) = lhs.overflowing_add(rhs);
        let (sum2, c2) = sum1.overflowing_add(carry);
        *slot = sum2;
        carry = u64::from(c1).wrapping_add(u64::from(c2));
    }
    (output, carry)
}

/// Returns `true` iff `left < right`, in constant time.
#[inline]
pub(crate) fn lt(left: &[u64; LIMBS], right: &[u64; LIMBS]) -> bool {
    let (_, borrow) = sbb_limbs(left, right);
    !bittensor_timing::is_zero_u64(borrow)
}

/// Returns `u64::MAX` iff `left > right` and `0` otherwise, without branches.
#[inline]
pub(crate) fn gt_mask(left: &[u64; LIMBS], right: &[u64; LIMBS]) -> u64 {
    let (_, borrow) = sbb_limbs(right, left);
    mask_from_nonzero(borrow)
}

/// Reduces `(value, top_carry)` strictly into `[0, modulus - 1]` assuming
/// `value + top_carry * 2^384 < 2 * modulus`.
#[inline]
pub(crate) fn reduce_once(
    value: &[u64; LIMBS],
    top_carry: u64,
    modulus: &[u64; LIMBS],
) -> [u64; LIMBS] {
    let (reduced, borrow) = sbb_limbs(value, modulus);
    let (_, underflow) = top_carry.overflowing_sub(borrow);
    let keep_original_mask = mask_from_nonzero(u64::from(underflow));
    ct_select(&reduced, value, keep_original_mask)
}

/// Constant-time modular addition `(left + right) mod modulus`.
#[inline]
pub(crate) fn add_mod(
    left: &[u64; LIMBS],
    right: &[u64; LIMBS],
    modulus: &[u64; LIMBS],
) -> [u64; LIMBS] {
    let (sum, carry) = adc_limbs(left, right);
    reduce_once(&sum, carry, modulus)
}

/// Constant-time modular subtraction `(left - right) mod modulus`.
#[inline]
pub(crate) fn sub_mod(
    left: &[u64; LIMBS],
    right: &[u64; LIMBS],
    modulus: &[u64; LIMBS],
) -> [u64; LIMBS] {
    let (diff, borrow) = sbb_limbs(left, right);
    let mask = mask_from_nonzero(borrow);
    let masked_mod = [
        modulus[0] & mask,
        modulus[1] & mask,
        modulus[2] & mask,
        modulus[3] & mask,
        modulus[4] & mask,
        modulus[5] & mask,
    ];
    let (fixed, _) = adc_limbs(&diff, &masked_mod);
    fixed
}

/// Constant-time modular negation `-value mod modulus`.
#[inline]
pub(crate) fn neg_mod(value: &[u64; LIMBS], modulus: &[u64; LIMBS]) -> [u64; LIMBS] {
    let (diff, _) = sbb_limbs(modulus, value);
    let zero_mask = is_zero_mask(value);
    ct_select(&diff, &[0_u64; LIMBS], zero_mask)
}

/// Constant-time 6-limb CIOS Montgomery multiplication `(left * right * R^-1) mod modulus` safe
/// for full-width 384-bit moduli (`modulus >= 2^383`, handling the 7th accumulator word cleanly).
pub(crate) fn mont_mul(
    left: &[u64; LIMBS],
    right: &[u64; LIMBS],
    modulus: &[u64; LIMBS],
    m_inv: u64,
) -> [u64; LIMBS] {
    let mut accumulator = [0_u64; LIMBS];
    let mut acc6: u64 = 0;
    let [m0, m1, m2, m3, m4, m5] = *modulus;
    for &ai in left {
        let mut carry: u64 = 0;
        // reason: `accumulator` and `right` both have `LIMBS` (6) elements.
        for (slot, &bj) in accumulator.iter_mut().zip(right.iter()) {
            let (lo, hi) = mac(*slot, ai, bj, carry);
            *slot = lo;
            carry = hi;
        }
        let (new_acc6, acc7_flag) = acc6.overflowing_add(carry);
        let acc7 = u64::from(acc7_flag);

        let [a0, a1, a2, a3, a4, a5] = accumulator;
        let quotient = a0.wrapping_mul(m_inv);
        let (_, carry0) = mac(a0, quotient, m0, 0);
        let (r0, carry1) = mac(a1, quotient, m1, carry0);
        let (r1, carry2) = mac(a2, quotient, m2, carry1);
        let (r2, carry3) = mac(a3, quotient, m3, carry2);
        let (r3, carry4) = mac(a4, quotient, m4, carry3);
        let (r4, carry5) = mac(a5, quotient, m5, carry4);
        let (r5, last_carry) = new_acc6.overflowing_add(carry5);
        accumulator = [r0, r1, r2, r3, r4, r5];
        acc6 = acc7.wrapping_add(u64::from(last_carry));
    }
    reduce_once(&accumulator, acc6, modulus)
}

/// Converts a 6-limb Montgomery residue `value` back to canonical integer form `value * R^-1 mod m`.
pub(crate) fn mont_from(value: &[u64; LIMBS], modulus: &[u64; LIMBS], m_inv: u64) -> [u64; LIMBS] {
    mont_mul(value, &[1, 0, 0, 0, 0, 0], modulus, m_inv)
}

/// Decodes 48 big-endian bytes into 6 little-endian `u64` limbs.
pub(crate) fn from_be_bytes(bytes: &[u8; ENCODED_BYTES]) -> [u64; LIMBS] {
    let mut limbs = [0_u64; LIMBS];
    let (chunks, _) = bytes.as_chunks::<8>();
    // reason: 48 bytes split into 6 eight-byte chunks matching `LIMBS` (6).
    for (slot, &chunk) in limbs.iter_mut().rev().zip(chunks) {
        *slot = u64::from_be_bytes(chunk);
    }
    limbs
}

/// Encodes 6 little-endian `u64` limbs into 48 big-endian bytes.
pub(crate) fn to_be_bytes(limbs: &[u64; LIMBS]) -> [u8; ENCODED_BYTES] {
    let mut bytes = [0_u8; ENCODED_BYTES];
    let (chunks, _) = bytes.as_chunks_mut::<8>();
    // reason: 48 bytes split into 6 eight-byte chunks matching `LIMBS` (6).
    for (chunk, &word) in chunks.iter_mut().zip(limbs.iter().rev()) {
        *chunk = word.to_be_bytes();
    }
    bytes
}

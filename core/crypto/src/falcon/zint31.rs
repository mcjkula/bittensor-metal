//! Multi-limb base-`2^31` integer arithmetic, CRT rebuild, and extended binary GCD for keygen.

use crate::cast;
use crate::falcon::mp31::{self, SmallPrime};

/// 31-bit limb mask (`2^31 - 1`).
pub(crate) const LIMB_MASK: u32 = 0x7FFF_FFFF;

/// Bits per limb in base-`2^31` representation.
pub(crate) const LIMB_BITS: u32 = 31;

/// Sign bit position inside the top 31-bit limb.
pub(crate) const LIMB_SIGN_SHIFT: u32 = 30;

/// Controls whether [`zint_rebuild_crt`] centers rebuilt integers into signed form.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum CrtSignedness {
    /// Center rebuilt integers into `[-M/2, +M/2]`.
    Signed,
    /// Leave rebuilt integers in `[0, M - 1]`.
    Unsigned,
}

/// Linear-combination update factors `(xa, xb, ya, yb)` for 31-bit binary GCD steps.
#[derive(Clone, Copy)]
struct CoLinFactors {
    /// Multiplier for `first` in updated `first`.
    xa: i64,
    /// Multiplier for `second` in updated `first`.
    xb: i64,
    /// Multiplier for `first` in updated `second`.
    ya: i64,
    /// Multiplier for `second` in updated `second`.
    yb: i64,
}

/// Strided multi-limb integer layout parameters.
#[derive(Clone, Copy)]
pub(crate) struct StridedLayout {
    /// Number of 31-bit limbs.
    len: usize,
    /// Word stride between consecutive limbs.
    stride: usize,
}

impl StridedLayout {
    /// Constructs a strided multi-limb layout.
    pub(crate) const fn new(len: usize, stride: usize) -> Self {
        Self { len, stride }
    }
}

/// Bit-shift split into whole 31-bit words and intra-word bit offset (`0..31`).
#[derive(Clone, Copy)]
pub(crate) struct ScaleShift {
    /// Whole 31-bit limb shift.
    words: usize,
    /// Bit shift within a limb (`0..31`).
    bits: u32,
}

impl ScaleShift {
    /// Constructs a limb-and-bit shift pair.
    pub(crate) const fn new(words: usize, bits: u32) -> Self {
        Self { words, bits }
    }
}

/// Multiplies `limbs` (stride 1, base `2^31`) in place by `factor < 2^31`, returning the carry.
pub(crate) fn zint_mul_small(limbs: &mut [u32], factor: u32) -> u32 {
    let mut carry: u32 = 0;
    for word in limbs.iter_mut() {
        let prod = u64::from(*word).wrapping_mul(u64::from(factor)).wrapping_add(u64::from(carry));
        *word = cast::truncate_u64_to_u32(prod) & LIMB_MASK;
        carry = cast::truncate_u64_to_u32(prod >> LIMB_BITS);
    }
    carry
}

/// Reduces an unsigned strided base-`2^31` integer modulo `spec.prime()`.
pub(crate) fn zint_mod_small_unsigned(
    limbs: &[u32],
    layout: StridedLayout,
    spec: &SmallPrime,
) -> u32 {
    let mut reduced: u32 = 0;
    let prime = spec.prime();
    let base_mont = mp31::mp_half(spec.r2(), prime);
    let mut offset = layout.len.wrapping_mul(layout.stride);
    // Bound: `offset` steps down by `layout.stride` exactly `layout.len` times.
    while offset > 0 {
        offset = offset.wrapping_sub(layout.stride);
        reduced = mp31::mp_mmul(reduced, base_mont, prime, spec.p0i());
        let word = limbs.get(offset).copied().unwrap_or(0);
        reduced = mp31::mp_add(reduced, mp31::mp_set_u(word, prime), prime);
    }
    reduced
}

/// Reduces a signed strided base-`2^31` integer modulo `spec.prime()` using
/// `rx = 2^(31*len) mod p`.
pub(crate) fn zint_mod_small_signed(
    limbs: &[u32],
    layout: StridedLayout,
    spec: &SmallPrime,
    rx: u32,
) -> u32 {
    if layout.len == 0 {
        return 0;
    }
    let unsigned_mod = zint_mod_small_unsigned(limbs, layout, spec);
    let top_offset = layout.stride.wrapping_mul(layout.len.wrapping_sub(1));
    let top_word = limbs.get(top_offset).copied().unwrap_or(0);
    let sign_mask = (top_word >> LIMB_SIGN_SHIFT).wrapping_neg();
    mp31::mp_sub(unsigned_mod, rx & sign_mask, spec.prime())
}

/// Adds `source * factor` into strided `target`, writing the carry into the next limb slot.
fn zint_add_mul_small(target: &mut [u32], stride: usize, source: &[u32], factor: u32) {
    let mut carry: u32 = 0;
    let mut offset: usize = 0;
    for &src_word in source {
        let cur_word = target.get(offset).copied().unwrap_or(0);
        let prod = u64::from(factor)
            .wrapping_mul(u64::from(src_word))
            .wrapping_add(u64::from(cur_word))
            .wrapping_add(u64::from(carry));
        if let Some(slot) = target.get_mut(offset) {
            *slot = cast::truncate_u64_to_u32(prod) & LIMB_MASK;
        }
        offset = offset.wrapping_add(stride);
        carry = cast::truncate_u64_to_u32(prod >> LIMB_BITS);
    }
    if let Some(slot) = target.get_mut(offset) {
        *slot = carry;
    }
}

/// Centers a strided non-negative integer `target < modulus` into `[-modulus/2, +modulus/2]`.
fn zint_norm_zero(target: &mut [u32], stride: usize, modulus: &[u32]) {
    let mut cmp_state: u32 = 0;
    let mut borrow_bit: u32 = 0;
    let mut offset = modulus.len().wrapping_mul(stride);
    let mut index = modulus.len();
    // Bound: `index` decrements by 1 from `modulus.len()` down to 0.
    while index > 0 {
        index = index.wrapping_sub(1);
        let mod_word = modulus.get(index).copied().unwrap_or(0);
        let half_word = (mod_word >> 1_u32) | (borrow_bit << LIMB_SIGN_SHIFT);
        borrow_bit = mod_word & 1;
        offset = offset.wrapping_sub(stride);
        let val_word = target.get(offset).copied().unwrap_or(0);
        let diff = half_word.wrapping_sub(val_word);
        let sign = (diff.wrapping_neg() >> LIMB_BITS) | mp31::tbmask(diff);
        cmp_state |= sign & (cmp_state & 1).wrapping_sub(1);
    }
    let sub_mask = mp31::tbmask(cmp_state);
    let mut borrow: u32 = 0;
    offset = 0;
    for &mod_word in modulus {
        let cur_word = target.get(offset).copied().unwrap_or(0);
        let diff = cur_word.wrapping_sub(mod_word & sub_mask).wrapping_sub(borrow);
        if let Some(slot) = target.get_mut(offset) {
            *slot = diff & LIMB_MASK;
        }
        offset = offset.wrapping_add(stride);
        borrow = diff >> LIMB_BITS;
    }
}

/// Applies one CRT lifting pass for `limb_index` across one set of `stride` strided integers.
fn crt_fold_set(
    set_slice: &mut [u32],
    limb_index: usize,
    stride: usize,
    spec: &SmallPrime,
    prod_prefix: &[u32],
) {
    let prime = spec.prime();
    let p0i = spec.p0i();
    let crt_inv = spec.crt_inv();
    let layout = StridedLayout::new(limb_index, stride);
    for coeff_index in 0..stride {
        let Some(entry) = set_slice.get_mut(coeff_index..) else { return };
        let residue = entry.get(limb_index.wrapping_mul(stride)).copied().unwrap_or(0);
        let current_mod = zint_mod_small_unsigned(entry, layout, spec);
        let factor = mp31::mp_mmul(crt_inv, mp31::mp_sub(residue, current_mod, prime), prime, p0i);
        zint_add_mul_small(entry, stride, prod_prefix, factor);
    }
}

/// Centers one set of `stride` strided integers modulo `modulus`.
fn crt_norm_set(set_slice: &mut [u32], stride: usize, modulus: &[u32]) {
    for coeff_index in 0..stride {
        if let Some(entry) = set_slice.get_mut(coeff_index..) {
            zint_norm_zero(entry, stride, modulus);
        }
    }
}

/// Rebuilds `num_sets` sets of `stride` interleaved RNS integers (`xlen` limbs each) into plain
/// base-`2^31` representation, optionally normalizing into signed form.
pub(crate) fn zint_rebuild_crt(
    values: &mut [u32],
    xlen: usize,
    stride: usize,
    num_sets: usize,
    signedness: CrtSignedness,
    product_buf: &mut [u32],
) {
    if let Some(first) = product_buf.first_mut() {
        *first = mp31::FIRST_PRIME.prime();
    }
    let set_words = stride.wrapping_mul(xlen);
    for limb_index in 1..xlen {
        let Some(spec) = mp31::PRIMES.get(limb_index) else { return };
        let Some(prod_prefix) = product_buf.get(..limb_index) else { return };
        for set_index in 0..num_sets {
            let set_base = set_index.wrapping_mul(set_words);
            if let Some(set_slice) = values.get_mut(set_base..) {
                crt_fold_set(set_slice, limb_index, stride, spec, prod_prefix);
            }
        }
        if let Some((prefix, rest)) = product_buf.split_at_mut_checked(limb_index) {
            let carry = zint_mul_small(prefix, spec.prime());
            if let Some(next_slot) = rest.first_mut() {
                *next_slot = carry;
            }
        }
    }
    if signedness == CrtSignedness::Signed {
        let Some(modulus) = product_buf.get(..xlen) else { return };
        for set_index in 0..num_sets {
            let set_base = set_index.wrapping_mul(set_words);
            if let Some(set_slice) = values.get_mut(set_base..) {
                crt_norm_set(set_slice, stride, modulus);
            }
        }
    }
}

/// Conditionally negates `limbs` in place when `control == 0xFFFF_FFFF`.
fn zint_negate(limbs: &mut [u32], control: u32) {
    let xor_mask = control >> 1_u32;
    let mut borrow = control;
    for word in limbs.iter_mut() {
        let diff = (*word ^ xor_mask).wrapping_sub(borrow);
        borrow = diff >> LIMB_BITS;
        *word = diff & LIMB_MASK;
    }
}

/// Replaces `(first, second)` with `|(first*xa + second*xb) / 2^31|` and
/// `|(first*ya + second*yb) / 2^31|`, returning `(neg_first, neg_second)` masks.
fn zint_co_lin_div31_abs(
    first: &mut [u32],
    second: &mut [u32],
    factors: &CoLinFactors,
) -> (u32, u32) {
    let mut carry_a: i64 = 0;
    let mut carry_b: i64 = 0;
    let len = first.len();
    for index in 0..len {
        let word_a = u64::from(first.get(index).copied().unwrap_or(0));
        let word_b = u64::from(second.get(index).copied().unwrap_or(0));
        let sum_a = word_a
            .wrapping_mul(factors.xa.cast_unsigned())
            .wrapping_add(word_b.wrapping_mul(factors.xb.cast_unsigned()))
            .wrapping_add(carry_a.cast_unsigned());
        let sum_b = word_a
            .wrapping_mul(factors.ya.cast_unsigned())
            .wrapping_add(word_b.wrapping_mul(factors.yb.cast_unsigned()))
            .wrapping_add(carry_b.cast_unsigned());
        if index > 0 {
            let previous = index.wrapping_sub(1);
            if let Some(slot) = first.get_mut(previous) {
                *slot = cast::truncate_u64_to_u32(sum_a) & LIMB_MASK;
            }
            if let Some(slot) = second.get_mut(previous) {
                *slot = cast::truncate_u64_to_u32(sum_b) & LIMB_MASK;
            }
        }
        carry_a = sum_a.cast_signed() >> LIMB_BITS;
        carry_b = sum_b.cast_signed() >> LIMB_BITS;
    }
    if let Some(last) = first.last_mut() {
        *last = cast::truncate_u64_to_u32(carry_a.cast_unsigned()) & LIMB_MASK;
    }
    if let Some(last) = second.last_mut() {
        *last = cast::truncate_u64_to_u32(carry_b.cast_unsigned()) & LIMB_MASK;
    }
    let neg_a = cast::truncate_u64_to_u32((carry_a >> 63).cast_unsigned());
    let neg_b = cast::truncate_u64_to_u32((carry_b >> 63).cast_unsigned());
    zint_negate(first, neg_a);
    zint_negate(second, neg_b);
    (neg_a, neg_b)
}

/// Finishes modular reduction of `value` modulo `modulus` given `neg_mask` (`0` or `0xFFFF_FFFF`).
fn zint_finish_mod(value: &mut [u32], modulus: &[u32], neg_mask: u32) {
    let mut borrow: u32 = 0;
    // reason: `value` and `modulus` have equal limb counts.
    for (&word, &mod_word) in value.iter().zip(modulus) {
        borrow = word.wrapping_sub(mod_word).wrapping_sub(borrow) >> LIMB_BITS;
    }
    let xor_mask = neg_mask >> 1_u32;
    let apply_mask = neg_mask | borrow.wrapping_sub(1);
    borrow = neg_mask & 1;
    // reason: `value` and `modulus` have equal limb counts.
    for (word, &mod_word) in value.iter_mut().zip(modulus) {
        let diff = word.wrapping_sub((mod_word ^ xor_mask) & apply_mask).wrapping_sub(borrow);
        *word = diff & LIMB_MASK;
        borrow = diff >> LIMB_BITS;
    }
}

/// Replaces `(first, second)` with `(first*xa + second*xb)/2^31 mod modulus` and similarly for
/// `(ya, yb)`, where `m0i = -1 / modulus[0] mod 2^31`.
fn zint_co_lin_mod(
    first: &mut [u32],
    second: &mut [u32],
    modulus: &[u32],
    m0i: u32,
    factors: &CoLinFactors,
) {
    let first0 = first.first().copied().unwrap_or(0);
    let second0 = second.first().copied().unwrap_or(0);
    let factor_a = first0
        .wrapping_mul(cast::truncate_u64_to_u32(factors.xa.cast_unsigned()))
        .wrapping_add(second0.wrapping_mul(cast::truncate_u64_to_u32(factors.xb.cast_unsigned())))
        .wrapping_mul(m0i)
        & LIMB_MASK;
    let factor_b = first0
        .wrapping_mul(cast::truncate_u64_to_u32(factors.ya.cast_unsigned()))
        .wrapping_add(second0.wrapping_mul(cast::truncate_u64_to_u32(factors.yb.cast_unsigned())))
        .wrapping_mul(m0i)
        & LIMB_MASK;

    let mut carry_a: i64 = 0;
    let mut carry_b: i64 = 0;
    let len = first.len();
    for index in 0..len {
        let word_a = u64::from(first.get(index).copied().unwrap_or(0));
        let word_b = u64::from(second.get(index).copied().unwrap_or(0));
        let word_m = u64::from(modulus.get(index).copied().unwrap_or(0));
        let sum_a = word_a
            .wrapping_mul(factors.xa.cast_unsigned())
            .wrapping_add(word_b.wrapping_mul(factors.xb.cast_unsigned()))
            .wrapping_add(word_m.wrapping_mul(u64::from(factor_a)))
            .wrapping_add(carry_a.cast_unsigned());
        let sum_b = word_a
            .wrapping_mul(factors.ya.cast_unsigned())
            .wrapping_add(word_b.wrapping_mul(factors.yb.cast_unsigned()))
            .wrapping_add(word_m.wrapping_mul(u64::from(factor_b)))
            .wrapping_add(carry_b.cast_unsigned());
        if index > 0 {
            let previous = index.wrapping_sub(1);
            if let Some(slot) = first.get_mut(previous) {
                *slot = cast::truncate_u64_to_u32(sum_a) & LIMB_MASK;
            }
            if let Some(slot) = second.get_mut(previous) {
                *slot = cast::truncate_u64_to_u32(sum_b) & LIMB_MASK;
            }
        }
        carry_a = sum_a.cast_signed() >> LIMB_BITS;
        carry_b = sum_b.cast_signed() >> LIMB_BITS;
    }
    if let Some(last) = first.last_mut() {
        *last = cast::truncate_u64_to_u32(carry_a.cast_unsigned());
    }
    if let Some(last) = second.last_mut() {
        *last = cast::truncate_u64_to_u32(carry_b.cast_unsigned());
    }
    zint_finish_mod(first, modulus, cast::truncate_u64_to_u32((carry_a >> 63).cast_unsigned()));
    zint_finish_mod(second, modulus, cast::truncate_u64_to_u32((carry_b >> 63).cast_unsigned()));
}

/// Computes `-1 / odd_word mod 2^31`.
const fn ninv31(odd_word: u32) -> u32 {
    let inv = 2_u32.wrapping_sub(odd_word);
    let inv = inv.wrapping_mul(2_u32.wrapping_sub(odd_word.wrapping_mul(inv)));
    let inv = inv.wrapping_mul(2_u32.wrapping_sub(odd_word.wrapping_mul(inv)));
    let inv = inv.wrapping_mul(2_u32.wrapping_sub(odd_word.wrapping_mul(inv)));
    let inv = inv.wrapping_mul(2_u32.wrapping_sub(odd_word.wrapping_mul(inv)));
    inv.wrapping_neg() & LIMB_MASK
}

/// Constant-time leading-zero count for a 32-bit word (`0..=32`) on hardware-CLZ targets.
#[cfg(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    all(target_arch = "arm", target_abi = "eabihf"),
))]
#[inline]
const fn lzcnt32(word: u32) -> u32 {
    word.leading_zeros()
}

/// Constant-time leading-zero count for a 32-bit word (`0..=32`) via dichotomic bit folding.
#[cfg(not(any(
    target_arch = "x86_64",
    target_arch = "aarch64",
    target_arch = "arm64ec",
    all(target_arch = "arm", target_abi = "eabihf"),
)))]
const fn lzcnt32(word: u32) -> u32 {
    let mask16 = mp31::tbmask((word >> 16_u32).wrapping_sub(1));
    let count = mask16 & 16;
    let reduced = (word >> 16_u32) ^ (mask16 & (word ^ (word >> 16_u32)));

    let mask8 = mp31::tbmask((reduced >> 8_u32).wrapping_sub(1));
    let count = count | (mask8 & 8);
    let reduced = (reduced >> 8_u32) ^ (mask8 & (reduced ^ (reduced >> 8_u32)));

    let mask4 = mp31::tbmask((reduced >> 4_u32).wrapping_sub(1));
    let count = count | (mask4 & 4);
    let reduced = (reduced >> 4_u32) ^ (mask4 & (reduced ^ (reduced >> 4_u32)));

    let mask2 = mp31::tbmask((reduced >> 2_u32).wrapping_sub(1));
    let count = count | (mask2 & 2);
    let reduced = (reduced >> 2_u32) ^ (mask2 & (reduced ^ (reduced >> 2_u32)));

    count.wrapping_add(2_u32.wrapping_sub(reduced) & (reduced.wrapping_sub(3) >> 2_u32))
}

/// Constant-time bit length of a 32-bit unsigned integer (`bitlength(0) == 0`).
pub(crate) const fn bitlength(word: u32) -> u32 {
    32_u32.wrapping_sub(lzcnt32(word))
}

/// Extracts 63-bit top-and-bottom approximations of `(val_a, val_b)` for one binary GCD outer step.
fn extract_top_approx(val_a: &[u32], val_b: &[u32]) -> (u64, u64) {
    let mut keep0 = u32::MAX;
    let mut keep1 = u32::MAX;
    let mut keep_prev = u32::MAX;
    let mut a0: u32 = 0;
    let mut a1: u32 = 0;
    let mut b0: u32 = 0;
    let mut b1: u32 = 0;
    // reason: `val_a` and `val_b` have equal length.
    for (&word_a, &word_b) in val_a.iter().zip(val_b).rev() {
        a1 ^= keep1 & (a1 ^ word_a);
        a0 ^= keep0 & (a0 ^ word_a);
        b1 ^= keep1 & (b1 ^ word_b);
        b0 ^= keep0 & (b0 ^ word_b);
        keep_prev = keep0;
        keep0 = keep1;
        keep1 &= ((word_a | word_b).wrapping_add(LIMB_MASK) >> LIMB_BITS).wrapping_sub(1);
    }
    let shift = lzcnt32(a1 | b1 | ((keep_prev & keep0) >> 1_u32));
    let shift_right = LIMB_BITS.wrapping_sub(shift);
    let high_a = a1.wrapping_shl(shift) | a0.wrapping_shr(shift_right);
    let high_b = b1.wrapping_shl(shift) | b0.wrapping_shr(shift_right);
    let high_a = (high_a ^ (keep_prev & (high_a ^ a1))) & !keep0;
    let high_b = (high_b ^ (keep_prev & (high_b ^ b1))) & !keep0;
    let low_a = u64::from(val_a.first().copied().unwrap_or(0));
    let low_b = u64::from(val_b.first().copied().unwrap_or(0));
    ((u64::from(high_a) << LIMB_BITS) | low_a, (u64::from(high_b) << LIMB_BITS) | low_b)
}

/// Runs 31 inner binary GCD steps on 63-bit approximations `(approx_a, approx_b)`.
fn inner_gcd_step31(mut approx_a: u64, mut approx_b: u64) -> CoLinFactors {
    let mut fg0: u64 = 1;
    let mut fg1 = 1_u64 << 32_u32;
    for _ in 0..LIMB_BITS {
        let a_odd = (approx_a & 1).wrapping_neg();
        let swap = a_odd & (approx_a.wrapping_sub(approx_b).cast_signed() >> 63).cast_unsigned();
        let diff_ab = swap & (approx_a ^ approx_b);
        approx_a ^= diff_ab;
        approx_b ^= diff_ab;
        let diff_fg = swap & (fg0 ^ fg1);
        fg0 ^= diff_fg;
        fg1 ^= diff_fg;
        approx_a = approx_a.wrapping_sub(a_odd & approx_b);
        fg0 = fg0.wrapping_sub(a_odd & fg1);
        approx_a >>= 1_u32;
        fg1 <<= 1_u32;
    }
    let bias_pair: u64 = 0x7FFF_FFFF_7FFF_FFFF;
    let bias = i64::from(LIMB_MASK);
    fg0 = fg0.wrapping_add(bias_pair);
    fg1 = fg1.wrapping_add(bias_pair);
    CoLinFactors {
        xa: (fg0 & 0xFFFF_FFFF).cast_signed().wrapping_sub(bias),
        xb: (fg0 >> 32).cast_signed().wrapping_sub(bias),
        ya: (fg1 & 0xFFFF_FFFF).cast_signed().wrapping_sub(bias),
        yb: (fg1 >> 32).cast_signed().wrapping_sub(bias),
    }
}

/// Negates `value` when `neg_mask == 0xFFFF_FFFF`.
#[inline]
fn cond_neg_i64(value: i64, neg_mask: u32) -> i64 {
    let wide = i64::from(neg_mask.cast_signed());
    value.wrapping_sub(value.wrapping_add(value) & wide)
}

/// Computes extended GCD for odd positive integers `x` and `y` (`x*u - y*v = 1`).
///
/// Returns `0xFFFF_FFFF` if `gcd(x, y) == 1`, else `0`. `work` needs at least `4 * x.len()` words.
pub(crate) fn zint_bezout(
    u_out: &mut [u32],
    v_out: &mut [u32],
    left: &[u32],
    right: &[u32],
    work: &mut [u32],
) -> u32 {
    let len = left.len();
    if len == 0 {
        return 0;
    }
    let Some((u0, rest)) = work.split_at_mut_checked(len) else { return 0 };
    let Some((v0, rest)) = rest.split_at_mut_checked(len) else { return 0 };
    let Some((val_a, rest)) = rest.split_at_mut_checked(len) else { return 0 };
    let Some(val_b) = rest.get_mut(..len) else { return 0 };

    copy_u32_slice(val_a, left);
    copy_u32_slice(val_b, right);
    u0.fill(0);
    if let Some(first) = u0.first_mut() {
        *first = 1;
    }
    copy_u32_slice(u_out, right);
    v0.fill(0);
    copy_u32_slice(v_out, left);
    if let (Some(first_v), Some(&first_x)) = (v_out.first_mut(), left.first()) {
        *first_v = first_x.wrapping_sub(1);
    }

    let x0i = ninv31(left.first().copied().unwrap_or(1));
    let y0i = ninv31(right.first().copied().unwrap_or(1));
    let rounds = len.wrapping_mul(2).wrapping_add(1);
    for _ in 0..rounds {
        let (approx_a, approx_b) = extract_top_approx(val_a, val_b);
        let factors = inner_gcd_step31(approx_a, approx_b);
        let (neg_a, neg_b) = zint_co_lin_div31_abs(val_a, val_b, &factors);
        let adjusted = CoLinFactors {
            xa: cond_neg_i64(factors.xa, neg_a),
            xb: cond_neg_i64(factors.xb, neg_a),
            ya: cond_neg_i64(factors.ya, neg_b),
            yb: cond_neg_i64(factors.yb, neg_b),
        };
        zint_co_lin_mod(u0, u_out, right, y0i, &adjusted);
        zint_co_lin_mod(v0, v_out, left, x0i, &adjusted);
    }

    let mut diff = val_b.first().copied().unwrap_or(0) ^ 1;
    for &word in val_b.iter().skip(1) {
        diff |= word;
    }
    let left0 = left.first().copied().unwrap_or(0);
    let right0 = right.first().copied().unwrap_or(0);
    diff |= (left0 & right0 & 1) ^ 1;
    ((diff | diff.wrapping_neg()) >> LIMB_BITS).wrapping_sub(1)
}

/// Adds `factor * 2^(31*shift.words + shift.bits) * source` to `target` (signed base `2^31`).
pub(crate) fn zint_add_scaled_mul_small(
    target: &mut [u32],
    target_len: usize,
    source: &[u32],
    source_len: usize,
    stride: usize,
    factor: i32,
    shift: ScaleShift,
) {
    if source_len == 0 || shift.words >= target_len {
        return;
    }
    let top_src = source.get(source_len.wrapping_sub(1).wrapping_mul(stride)).copied().unwrap_or(0);
    let sign_word = (top_src >> LIMB_SIGN_SHIFT).wrapping_neg() >> 1_u32;
    let mut prev_high: u32 = 0;
    let mut carry: i32 = 0;
    let base_offset = shift.words.wrapping_mul(stride);
    let mut target_offset = base_offset;
    let right_shift = LIMB_BITS.wrapping_sub(shift.bits);
    let factor_i64 = i64::from(factor);
    for limb_index in shift.words..target_len {
        let source_offset = target_offset.wrapping_sub(base_offset);
        let raw_y = if limb_index < shift.words.wrapping_add(source_len) {
            source.get(source_offset).copied().unwrap_or(0)
        } else {
            sign_word
        };
        let shifted_y = (raw_y.wrapping_shl(shift.bits) & LIMB_MASK) | prev_high;
        prev_high = raw_y.wrapping_shr(right_shift);
        let cur_x = i64::from(target.get(target_offset).copied().unwrap_or(0));
        let sum = i64::from(shifted_y)
            .wrapping_mul(factor_i64)
            .wrapping_add(cur_x)
            .wrapping_add(i64::from(carry));
        if let Some(slot) = target.get_mut(target_offset) {
            *slot = cast::truncate_u64_to_u32(sum.cast_unsigned()) & LIMB_MASK;
        }
        carry = cast::truncate_i64_to_i32(sum >> LIMB_BITS);
        target_offset = target_offset.wrapping_add(stride);
    }
}

/// Subtracts `2^(31*shift.words + shift.bits) * source` from `target` (signed base `2^31`).
pub(crate) fn zint_sub_scaled(
    target: &mut [u32],
    target_len: usize,
    source: &[u32],
    source_len: usize,
    stride: usize,
    shift: ScaleShift,
) {
    if source_len == 0 || shift.words >= target_len {
        return;
    }
    let top_src = source.get(source_len.wrapping_sub(1).wrapping_mul(stride)).copied().unwrap_or(0);
    let sign_word = (top_src >> LIMB_SIGN_SHIFT).wrapping_neg() >> 1_u32;
    let mut prev_high: u32 = 0;
    let mut borrow: u32 = 0;
    let base_offset = shift.words.wrapping_mul(stride);
    let mut target_offset = base_offset;
    let right_shift = LIMB_BITS.wrapping_sub(shift.bits);
    for limb_index in shift.words..target_len {
        let source_offset = target_offset.wrapping_sub(base_offset);
        let raw_y = if limb_index < shift.words.wrapping_add(source_len) {
            source.get(source_offset).copied().unwrap_or(0)
        } else {
            sign_word
        };
        let shifted_y = (raw_y.wrapping_shl(shift.bits) & LIMB_MASK) | prev_high;
        prev_high = raw_y.wrapping_shr(right_shift);
        let cur_x = target.get(target_offset).copied().unwrap_or(0);
        let diff = cur_x.wrapping_sub(shifted_y).wrapping_sub(borrow);
        if let Some(slot) = target.get_mut(target_offset) {
            *slot = diff & LIMB_MASK;
        }
        borrow = diff >> LIMB_BITS;
        target_offset = target_offset.wrapping_add(stride);
    }
}

/// Copies `source` into equal-length `target`.
#[inline]
fn copy_u32_slice(target: &mut [u32], source: &[u32]) {
    let Some((prefix, _)) = target.split_at_mut_checked(source.len()) else { return };
    #[expect(
        clippy::disallowed_methods,
        reason = "prefix has source.len() elements: it was cut by split_at_mut_checked above"
    )]
    prefix.copy_from_slice(source);
}

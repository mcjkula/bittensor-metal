//! 31-bit prime modular arithmetic, RNS primes, and fused radix-4 prime-modulus NTT for Falcon
//! keygen.

use crate::cast;

/// Maximum logarithmic Falcon degree supported by the 2048-th roots in [`PRIMES`].
const MAX_LOGN: u32 = 10;

/// Number of twiddle roots consumed by one radix-4 NTT butterfly (`root0`, `root1`, `root2`).
const RADIX4_ROOTS: usize = 3;

/// Bit-reversal of a 10-bit index (`0..1024`), replacing a 2 KB lookup table with `reverse_bits`.
#[inline]
pub(crate) fn rev10(index: usize) -> usize {
    let [b0, b1, ..] = index.to_le_bytes();
    let reversed = u16::from_le_bytes([b0, b1]).reverse_bits() >> 6_u32;
    usize::from(reversed)
}

/// Returns `0xFFFF_FFFF` if the top bit of `word` is 1, else `0`.
#[inline]
pub(crate) const fn tbmask(word: u32) -> u32 {
    (word.cast_signed() >> 31).cast_unsigned()
}

/// Reduces a signed integer in `[-(prime - 1), prime - 1]` into `[0, prime - 1]`.
#[inline]
pub(crate) const fn mp_set(value: i32, prime: u32) -> u32 {
    let raw = value.cast_unsigned();
    raw.wrapping_add(prime & tbmask(raw))
}

/// Reduces an unsigned integer in `[0, 2 * prime - 1]` into `[0, prime - 1]`.
#[inline]
pub(crate) const fn mp_set_u(value: u32, prime: u32) -> u32 {
    let diff = value.wrapping_sub(prime);
    diff.wrapping_add(prime & tbmask(diff))
}

/// Centers `value` in `[0, prime - 1]` into `[-(prime - 1) / 2, (prime - 1) / 2]`.
#[inline]
pub(crate) const fn mp_norm(value: u32, prime: u32) -> i32 {
    let high_mask = tbmask(value.wrapping_sub(prime.wrapping_add(1) >> 1));
    value.wrapping_sub(prime & !high_mask).cast_signed()
}

/// Computes `R = 2^32 mod prime` (`1.34 * 2^30 < prime < 2^31`).
#[inline]
pub(crate) const fn mp_r(prime: u32) -> u32 {
    prime.wrapping_neg() << 1
}

/// Computes `hR = 2^31 mod prime`.
#[inline]
pub(crate) const fn mp_hr(prime: u32) -> u32 {
    0x8000_0000_u32.wrapping_sub(prime)
}

/// Computes `(left + right) mod prime`.
#[inline]
pub(crate) const fn mp_add(left: u32, right: u32, prime: u32) -> u32 {
    let diff = left.wrapping_add(right).wrapping_sub(prime);
    diff.wrapping_add(prime & tbmask(diff))
}

/// Computes `(left - right) mod prime`.
#[inline]
pub(crate) const fn mp_sub(left: u32, right: u32, prime: u32) -> u32 {
    let diff = left.wrapping_sub(right);
    diff.wrapping_add(prime & tbmask(diff))
}

/// Computes `(value / 2) mod prime`.
#[inline]
pub(crate) const fn mp_half(value: u32, prime: u32) -> u32 {
    value.wrapping_add(prime & (value & 1).wrapping_neg()) >> 1
}

/// Computes `(left * right / 2^32) mod prime` using `p0i = -1 / prime mod 2^32`.
#[inline]
pub(crate) fn mp_mmul(left: u32, right: u32, prime: u32, p0i: u32) -> u32 {
    let prod = u64::from(left).wrapping_mul(u64::from(right));
    let factor = cast::truncate_u64_to_u32(prod).wrapping_mul(p0i);
    let reduced = cast::truncate_u64_to_u32(
        prod.wrapping_add(u64::from(factor).wrapping_mul(u64::from(prime))) >> 32,
    );
    let diff = reduced.wrapping_sub(prime);
    diff.wrapping_add(prime & tbmask(diff))
}

/// Computes `2^(31 * exponent) mod prime`.
pub(crate) fn mp_rx31(exponent: u32, prime: u32, p0i: u32, r2: u32) -> u32 {
    let mut base = mp_half(r2, prime);
    let mut result: u32 = 1;
    let mut remaining = exponent;
    // Bound: `remaining` shifts right by 1 each pass until zero (at most 32 passes).
    while remaining != 0 {
        if (remaining & 1) != 0 {
            result = mp_mmul(result, base, prime, p0i);
        }
        remaining >>= 1_u32;
        if remaining != 0 {
            base = mp_mmul(base, base, prime, p0i);
        }
    }
    result
}

/// Precomputed NTT-friendly 31-bit prime (`prime = 1 mod 2048`).
#[derive(Clone, Copy)]
pub(crate) struct SmallPrime {
    /// Prime modulus `p`.
    prime: u32,
    /// `-1 / p mod 2^32`.
    p0i: u32,
    /// `2^64 mod p`.
    r2: u32,
    /// Primitive 2048-th root of unity (Montgomery representation).
    root: u32,
    /// Inverse of `root` modulo `p` (Montgomery representation).
    inv_root: u32,
    /// Inverse modulo `p` of the product of all earlier primes (Montgomery representation).
    crt_inv: u32,
}

impl SmallPrime {
    /// Returns the 31-bit prime modulus `p`.
    #[inline]
    pub(crate) const fn prime(&self) -> u32 {
        self.prime
    }

    /// Returns `-1 / p mod 2^32`.
    #[inline]
    pub(crate) const fn p0i(&self) -> u32 {
        self.p0i
    }

    /// Returns `2^64 mod p`.
    #[inline]
    pub(crate) const fn r2(&self) -> u32 {
        self.r2
    }

    /// Returns the inverse modulo `p` of the product of all earlier primes.
    #[inline]
    pub(crate) const fn crt_inv(&self) -> u32 {
        self.crt_inv
    }
}

/// First prime in [`PRIMES`], used for top-level single-modulus reductions and verification.
pub(crate) const FIRST_PRIME: SmallPrime = SmallPrime {
    prime: 2_147_473_409,
    p0i: 2_042_615_807,
    r2: 419_348_484,
    root: 1_790_111_537,
    inv_root: 786_166_065,
    crt_inv: 20478,
};

/// Derives the inverse NTT root table `igm` from the forward table `gm` via
/// `igm[m + i] = mp_half(prime - gm[2 * m - 1 - i], prime)` and `igm[0] = mp_half(gm[0], prime)`.
pub(crate) fn mp_igm_from_gm(logn: u32, prime: u32, gm: &[u32], igm: &mut [u32]) {
    if let (Some(dst0), Some(&src0)) = (igm.first_mut(), gm.first()) {
        *dst0 = mp_half(src0, prime);
    }
    let degree = 1_usize.wrapping_shl(logn);
    let mut layer_size: usize = 1;
    // Bound: `layer_size` doubles each pass from `1` up to `degree / 2`.
    while layer_size < degree {
        let end = layer_size.wrapping_shl(1);
        if let (Some(target), Some(source)) =
            (igm.get_mut(layer_size..end), gm.get(layer_size..end))
        {
            // reason: `target` and `source` both have length `layer_size`.
            for (slot, &fwd) in target.iter_mut().zip(source.iter().rev()) {
                *slot = mp_half(prime.wrapping_sub(fwd), prime);
            }
        }
        layer_size = end;
    }
}

/// Builds both forward (`gm`) and inverse (`igm`) NTT root tables for `logn` (`0..=10`).
pub(crate) fn mp_mkgmigm(logn: u32, spec: &SmallPrime, gm: &mut [u32], igm: &mut [u32]) {
    mp_mkgm(logn, spec, gm);
    mp_igm_from_gm(logn, spec.prime, gm, igm);
}

/// Builds the forward NTT root table `gm` for `logn` (`0..=10`).
pub(crate) fn mp_mkgm(logn: u32, spec: &SmallPrime, gm: &mut [u32]) {
    let mut root = spec.root;
    for _ in logn..MAX_LOGN {
        root = mp_mmul(root, root, spec.prime, spec.p0i);
    }
    let shift = MAX_LOGN.wrapping_sub(logn);
    let mut fwd = mp_r(spec.prime);
    let degree = 1_usize.wrapping_shl(logn);
    for index in 0..degree {
        let slot_index = rev10(index.wrapping_shl(shift));
        if let Some(slot) = gm.get_mut(slot_index) {
            *slot = fwd;
        }
        fwd = mp_mmul(fwd, root, spec.prime, spec.p0i);
    }
}

/// Builds the inverse NTT root table `igm` for `logn` (`0..=10`).
pub(crate) fn mp_mkigm(logn: u32, spec: &SmallPrime, igm: &mut [u32]) {
    let mut inv_root = spec.inv_root;
    for _ in logn..MAX_LOGN {
        inv_root = mp_mmul(inv_root, inv_root, spec.prime, spec.p0i);
    }
    let shift = MAX_LOGN.wrapping_sub(logn);
    let mut inv = mp_hr(spec.prime);
    let degree = 1_usize.wrapping_shl(logn);
    for index in 0..degree {
        let slot_index = rev10(index.wrapping_shl(shift));
        if let Some(slot) = igm.get_mut(slot_index) {
            *slot = inv;
        }
        inv = mp_mmul(inv, inv_root, spec.prime, spec.p0i);
    }
}

/// Applies one radix-2 forward NTT butterfly modulo `spec.prime`.
#[inline]
fn forward_radix2_butterfly(s0: &mut u32, s1: &mut u32, root: u32, spec: &SmallPrime) {
    let first = *s0;
    let second = mp_mmul(*s1, root, spec.prime, spec.p0i);
    *s0 = mp_add(first, second, spec.prime);
    *s1 = mp_sub(first, second, spec.prime);
}

/// Applies one radix-4 forward NTT butterfly modulo `spec.prime`.
#[inline]
fn forward_radix4_butterfly(
    s0: &mut u32,
    s1: &mut u32,
    s2: &mut u32,
    s3: &mut u32,
    roots: [u32; RADIX4_ROOTS],
    spec: &SmallPrime,
) {
    let [root0, root1, root2] = roots;
    let prime = spec.prime;
    let p0i = spec.p0i;
    let v0 = *s0;
    let v1 = *s1;
    let t2 = mp_mmul(*s2, root0, prime, p0i);
    let t3 = mp_mmul(*s3, root0, prime, p0i);
    let b0 = mp_add(v0, t2, prime);
    let b2 = mp_sub(v0, t2, prime);
    let b1 = mp_mmul(mp_add(v1, t3, prime), root1, prime, p0i);
    let b3 = mp_mmul(mp_sub(v1, t3, prime), root2, prime, p0i);
    *s0 = mp_add(b0, b1, prime);
    *s1 = mp_sub(b0, b1, prime);
    *s2 = mp_add(b2, b3, prime);
    *s3 = mp_sub(b2, b3, prime);
}

/// Applies one radix-2 forward NTT layer modulo `spec.prime`.
fn forward_radix2_layer(
    poly: &mut [u32],
    gm: &[u32],
    blocks: usize,
    half_span: usize,
    spec: &SmallPrime,
) {
    if half_span == 1 {
        let (pairs, _) = poly.as_chunks_mut::<2>();
        let Some(roots) = gm.get(blocks..blocks.wrapping_shl(1)) else { return };
        // reason: `pairs` and `roots` both have length `blocks`.
        for ([s0, s1], &root) in pairs.iter_mut().zip(roots) {
            forward_radix2_butterfly(s0, s1, root, spec);
        }
        return;
    }
    let span = half_span.wrapping_shl(1);
    for block in 0..blocks {
        let root = gm.get(block.wrapping_add(blocks)).copied().unwrap_or(0);
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((left_half, right_half)) = slice.split_at_mut_checked(half_span) else { return };
        // reason: both halves have length `half_span`.
        for (left_slot, right_slot) in left_half.iter_mut().zip(right_half.iter_mut()) {
            forward_radix2_butterfly(left_slot, right_slot, root, spec);
        }
    }
}

/// Applies two fused radix-2 forward NTT layers (one radix-4 pass) modulo `spec.prime`.
fn forward_radix4_layer(
    poly: &mut [u32],
    gm: &[u32],
    blocks: usize,
    quarter_span: usize,
    spec: &SmallPrime,
) {
    let twice_blocks = blocks.wrapping_shl(1);
    if quarter_span == 1 {
        let (quads, _) = poly.as_chunks_mut::<4>();
        let Some(roots0) = gm.get(blocks..twice_blocks) else { return };
        let Some(roots12_slice) = gm.get(twice_blocks..twice_blocks.wrapping_shl(1)) else {
            return;
        };
        let (roots12, _) = roots12_slice.as_chunks::<2>();
        // reason: `quads`, `roots0`, and `roots12` all have length `blocks`.
        for (([s0, s1, s2, s3], &root0), &[root1, root2]) in
            quads.iter_mut().zip(roots0).zip(roots12)
        {
            forward_radix4_butterfly(s0, s1, s2, s3, [root0, root1, root2], spec);
        }
        return;
    }
    let span = quarter_span.wrapping_shl(2);
    for block in 0..blocks {
        let root0 = gm.get(block.wrapping_add(blocks)).copied().unwrap_or(0);
        let root1 = gm.get(twice_blocks.wrapping_add(block.wrapping_shl(1))).copied().unwrap_or(0);
        let root2 = gm
            .get(twice_blocks.wrapping_add(block.wrapping_shl(1)).wrapping_add(1))
            .copied()
            .unwrap_or(0);
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((q0, rest)) = slice.split_at_mut_checked(quarter_span) else { return };
        let Some((q1, rest)) = rest.split_at_mut_checked(quarter_span) else { return };
        let Some((q2, q3)) = rest.split_at_mut_checked(quarter_span) else { return };
        // reason: all four quarters have length `quarter_span`.
        for ((s0, s1), (s2, s3)) in q0.iter_mut().zip(q1).zip(q2.iter_mut().zip(q3)) {
            forward_radix4_butterfly(s0, s1, s2, s3, [root0, root1, root2], spec);
        }
    }
}

/// Applies fused radix-4 forward NTT modulo `spec.prime` in place on `poly` (`2^logn` elements).
pub(crate) fn mp_ntt(logn: u32, poly: &mut [u32], gm: &[u32], spec: &SmallPrime) {
    if logn == 0 {
        return;
    }
    let mut layer: u32 = 0;
    let mut span = 1_usize.wrapping_shl(logn);
    // Bound: each pass advances `layer` by 2 until at most 1 layer remains.
    while layer.wrapping_add(2) <= logn {
        let blocks = 1_usize.wrapping_shl(layer);
        let quarter_span = span >> 2_u32;
        forward_radix4_layer(poly, gm, blocks, quarter_span, spec);
        span = quarter_span;
        layer = layer.wrapping_add(2);
    }
    if layer < logn {
        let blocks = 1_usize.wrapping_shl(layer);
        forward_radix2_layer(poly, gm, blocks, span >> 1_u32, spec);
    }
}

/// Applies one radix-2 inverse NTT butterfly modulo `spec.prime`.
#[inline]
fn inverse_radix2_butterfly(s0: &mut u32, s1: &mut u32, root: u32, spec: &SmallPrime) {
    let first = *s0;
    let second = *s1;
    *s0 = mp_half(mp_add(first, second, spec.prime), spec.prime);
    *s1 = mp_mmul(mp_sub(first, second, spec.prime), root, spec.prime, spec.p0i);
}

/// Applies one radix-4 inverse NTT butterfly modulo `spec.prime`.
#[inline]
fn inverse_radix4_butterfly(
    s0: &mut u32,
    s1: &mut u32,
    s2: &mut u32,
    s3: &mut u32,
    roots: [u32; RADIX4_ROOTS],
    spec: &SmallPrime,
) {
    let [root0, root1, root2] = roots;
    let prime = spec.prime;
    let p0i = spec.p0i;
    let v0 = *s0;
    let v1 = *s1;
    let v2 = *s2;
    let v3 = *s3;
    let a0 = mp_half(mp_add(v0, v1, prime), prime);
    let a1 = mp_mmul(mp_sub(v0, v1, prime), root1, prime, p0i);
    let a2 = mp_half(mp_add(v2, v3, prime), prime);
    let a3 = mp_mmul(mp_sub(v2, v3, prime), root2, prime, p0i);
    *s0 = mp_half(mp_add(a0, a2, prime), prime);
    *s2 = mp_mmul(mp_sub(a0, a2, prime), root0, prime, p0i);
    *s1 = mp_half(mp_add(a1, a3, prime), prime);
    *s3 = mp_mmul(mp_sub(a1, a3, prime), root0, prime, p0i);
}

/// Applies one radix-2 inverse NTT layer modulo `spec.prime`.
fn inverse_radix2_layer(
    poly: &mut [u32],
    igm: &[u32],
    blocks: usize,
    half_span: usize,
    spec: &SmallPrime,
) {
    if half_span == 1 {
        let (pairs, _) = poly.as_chunks_mut::<2>();
        let Some(roots) = igm.get(blocks..blocks.wrapping_shl(1)) else { return };
        // reason: `pairs` and `roots` both have length `blocks`.
        for ([s0, s1], &root) in pairs.iter_mut().zip(roots) {
            inverse_radix2_butterfly(s0, s1, root, spec);
        }
        return;
    }
    let span = half_span.wrapping_shl(1);
    for block in 0..blocks {
        let root = igm.get(block.wrapping_add(blocks)).copied().unwrap_or(0);
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((left_half, right_half)) = slice.split_at_mut_checked(half_span) else { return };
        // reason: both halves have length `half_span`.
        for (left_slot, right_slot) in left_half.iter_mut().zip(right_half.iter_mut()) {
            inverse_radix2_butterfly(left_slot, right_slot, root, spec);
        }
    }
}

/// Applies two fused radix-2 inverse NTT layers (one radix-4 pass) modulo `spec.prime`.
fn inverse_radix4_layer(
    poly: &mut [u32],
    igm: &[u32],
    outer_blocks: usize,
    quarter_span: usize,
    spec: &SmallPrime,
) {
    let inner_blocks = outer_blocks.wrapping_shl(1);
    if quarter_span == 1 {
        let (quads, _) = poly.as_chunks_mut::<4>();
        let Some(roots0) = igm.get(outer_blocks..inner_blocks) else { return };
        let Some(roots12_slice) = igm.get(inner_blocks..inner_blocks.wrapping_shl(1)) else {
            return;
        };
        let (roots12, _) = roots12_slice.as_chunks::<2>();
        // reason: `quads`, `roots0`, and `roots12` all have length `outer_blocks`.
        for (([s0, s1, s2, s3], &root0), &[root1, root2]) in
            quads.iter_mut().zip(roots0).zip(roots12)
        {
            inverse_radix4_butterfly(s0, s1, s2, s3, [root0, root1, root2], spec);
        }
        return;
    }
    let span = quarter_span.wrapping_shl(2);
    for block in 0..outer_blocks {
        let root1 = igm.get(inner_blocks.wrapping_add(block.wrapping_shl(1))).copied().unwrap_or(0);
        let root2 = igm
            .get(inner_blocks.wrapping_add(block.wrapping_shl(1)).wrapping_add(1))
            .copied()
            .unwrap_or(0);
        let root0 = igm.get(block.wrapping_add(outer_blocks)).copied().unwrap_or(0);
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((q0, rest)) = slice.split_at_mut_checked(quarter_span) else { return };
        let Some((q1, rest)) = rest.split_at_mut_checked(quarter_span) else { return };
        let Some((q2, q3)) = rest.split_at_mut_checked(quarter_span) else { return };
        // reason: all four quarters have length `quarter_span`.
        for ((s0, s1), (s2, s3)) in q0.iter_mut().zip(q1).zip(q2.iter_mut().zip(q3)) {
            inverse_radix4_butterfly(s0, s1, s2, s3, [root0, root1, root2], spec);
        }
    }
}

/// Applies fused radix-4 inverse NTT modulo `spec.prime` in place on `poly` (`2^logn` elements).
pub(crate) fn mp_intt(logn: u32, poly: &mut [u32], igm: &[u32], spec: &SmallPrime) {
    if logn == 0 {
        return;
    }
    let mut layer: u32 = 0;
    let mut quarter_span: usize = 1;
    // Bound: each pass advances `layer` by 2 until at most 1 layer remains.
    while layer.wrapping_add(2) <= logn {
        let outer_blocks = 1_usize.wrapping_shl(logn.wrapping_sub(2).wrapping_sub(layer));
        inverse_radix4_layer(poly, igm, outer_blocks, quarter_span, spec);
        quarter_span = quarter_span.wrapping_shl(2);
        layer = layer.wrapping_add(2);
    }
    if layer < logn {
        let blocks = 1_usize.wrapping_shl(logn.wrapping_sub(1).wrapping_sub(layer));
        inverse_radix2_layer(poly, igm, blocks, quarter_span, spec);
    }
}

/// Converts a small-coefficient polynomial into unsigned residues modulo `prime`.
pub(crate) fn poly_mp_set_small(source: &[i8], prime: u32, target: &mut [u32]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &coeff) in target.iter_mut().zip(source) {
        *slot = mp_set(i32::from(coeff), prime);
    }
}

/// Converts a 31-bit signed polynomial in place into unsigned residues modulo `prime`.
pub(crate) fn poly_mp_set(poly: &mut [u32], prime: u32) {
    for slot in poly.iter_mut() {
        let word = *slot;
        let extended = word | ((word & 0x4000_0000) << 1_u32);
        *slot = mp_set(extended.cast_signed(), prime);
    }
}

/// Centers an RNS polynomial modulo `prime` into full 32-bit signed integers stored as `u32`.
pub(crate) fn poly_mp_norm(poly: &mut [u32], prime: u32) {
    for slot in poly.iter_mut() {
        *slot = mp_norm(*slot, prime).cast_unsigned();
    }
}

/// Table of 308 decreasing 31-bit NTT primes (`p = 1 mod 2048`), matching `fn-dsa-kgen 0.3.0`.
pub(crate) static PRIMES: [SmallPrime; 308] = [
    SmallPrime {
        prime: 2_147_473_409,
        p0i: 2_042_615_807,
        r2: 419_348_484,
        root: 1_790_111_537,
        inv_root: 786_166_065,
        crt_inv: 20478,
    },
    SmallPrime {
        prime: 2_147_389_441,
        p0i: 1_862_176_767,
        r2: 1_141_604_340,
        root: 677_655_126,
        inv_root: 2_024_968_256,
        crt_inv: 942_807_490,
    },
    SmallPrime {
        prime: 2_147_387_393,
        p0i: 1_472_104_447,
        r2: 554_514_419,
        root: 563_781_659,
        inv_root: 1_438_853_699,
        crt_inv: 511_282_737,
    },
    SmallPrime {
        prime: 2_147_377_153,
        p0i: 3_690_881_023,
        r2: 269_819_887,
        root: 978_644_358,
        inv_root: 1_971_237_828,
        crt_inv: 1_936_446_844,
    },
    SmallPrime {
        prime: 2_147_358_721,
        p0i: 3_720_222_719,
        r2: 153_618_407,
        root: 1_882_929_796,
        inv_root: 289_507_384,
        crt_inv: 264_920_030,
    },
    SmallPrime {
        prime: 2_147_352_577,
        p0i: 2_147_352_575,
        r2: 3_145_700,
        root: 875_644_459,
        inv_root: 1_993_867_586,
        crt_inv: 1_197_387_618,
    },
    SmallPrime {
        prime: 2_147_346_433,
        p0i: 498_984_959,
        r2: 154_699_745,
        root: 1_268_990_641,
        inv_root: 1_559_885_885,
        crt_inv: 2_112_514_368,
    },
    SmallPrime {
        prime: 2_147_338_241,
        p0i: 2_478_688_255,
        r2: 826_591_197,
        root: 304_701_980,
        inv_root: 207_126_964,
        crt_inv: 842_573_420,
    },
    SmallPrime {
        prime: 2_147_309_569,
        p0i: 1_908_234_239,
        r2: 964_657_100,
        root: 1_953_449_942,
        inv_root: 309_167_499,
        crt_inv: 75_092_579,
    },
    SmallPrime {
        prime: 2_147_297_281,
        p0i: 1_774_004_223,
        r2: 1_503_608_772,
        root: 353_848_817,
        inv_root: 1_726_802_198,
        crt_inv: 2_084_007_226,
    },
    SmallPrime {
        prime: 2_147_295_233,
        p0i: 1_006_444_543,
        r2: 279_363_522,
        root: 632_955_619,
        inv_root: 419_515_149,
        crt_inv: 38_880_066,
    },
    SmallPrime {
        prime: 2_147_239_937,
        p0i: 2_881_243_135,
        r2: 1_383_813_014,
        root: 710_717_957,
        inv_root: 756_383_674,
        crt_inv: 706_593_520,
    },
    SmallPrime {
        prime: 2_147_235_841,
        p0i: 867_973_119,
        r2: 848_351_122,
        root: 1_627_458_017,
        inv_root: 1_867_341_538,
        crt_inv: 1_260_600_213,
    },
    SmallPrime {
        prime: 2_147_217_409,
        p0i: 4_277_923_839,
        r2: 100_122_496,
        root: 1_700_895_952,
        inv_root: 1_076_153_660,
        crt_inv: 370_621_817,
    },
    SmallPrime {
        prime: 2_147_205_121,
        p0i: 1_878_769_663,
        r2: 1_111_621_492,
        root: 44_667_394,
        inv_root: 1_556_218_865,
        crt_inv: 32_248_737,
    },
    SmallPrime {
        prime: 2_147_196_929,
        p0i: 1_543_217_151,
        r2: 310_009_707,
        root: 1_302_747_296,
        inv_root: 1_775_932_980,
        crt_inv: 1_745_280_407,
    },
    SmallPrime {
        prime: 2_147_178_497,
        p0i: 3_518_715_903,
        r2: 1_006_651_223,
        root: 995_615_578,
        inv_root: 1_904_695_444,
        crt_inv: 546_877_831,
    },
    SmallPrime {
        prime: 2_147_100_673,
        p0i: 1_505_372_159,
        r2: 520_918_771,
        root: 32_821_017,
        inv_root: 801_131_396,
        crt_inv: 1_402_329_446,
    },
    SmallPrime {
        prime: 2_147_082_241,
        p0i: 4_227_457_023,
        r2: 385_646_296,
        root: 671_813_454,
        inv_root: 349_022_278,
        crt_inv: 1_235_641_740,
    },
    SmallPrime {
        prime: 2_147_074_049,
        p0i: 1_878_638_591,
        r2: 1_198_259_916,
        root: 22_548_867,
        inv_root: 381_743_482,
        crt_inv: 316_764_378,
    },
    SmallPrime {
        prime: 2_147_051_521,
        p0i: 96_036_863,
        r2: 1_908_098_729,
        root: 1_744_576_193,
        inv_root: 129_309_952,
        crt_inv: 1_045_517_086,
    },
    SmallPrime {
        prime: 2_147_043_329,
        p0i: 1_538_869_247,
        r2: 440_645_275,
        root: 848_789_527,
        inv_root: 259_769_898,
        crt_inv: 74_455_690,
    },
    SmallPrime {
        prime: 2_147_039_233,
        p0i: 2_209_953_791,
        r2: 2_055_370_389,
        root: 1_117_428_534,
        inv_root: 1_471_147_502,
        crt_inv: 119_673_623,
    },
    SmallPrime {
        prime: 2_146_988_033,
        p0i: 1_324_904_447,
        r2: 1_363_381_819,
        root: 2_041_738_204,
        inv_root: 478_044_407,
        crt_inv: 147_722_658,
    },
    SmallPrime {
        prime: 2_146_963_457,
        p0i: 2_130_186_239,
        r2: 325_123_596,
        root: 2_068_278_376,
        inv_root: 875_801_492,
        crt_inv: 1_306_038_870,
    },
    SmallPrime {
        prime: 2_146_959_361,
        p0i: 2_146_959_359,
        r2: 264_240_644,
        root: 872_271_011,
        inv_root: 507_971_579,
        crt_inv: 1_990_286_186,
    },
    SmallPrime {
        prime: 2_146_938_881,
        p0i: 1_727_508_479,
        r2: 1_974_074_844,
        root: 198_886_428,
        inv_root: 561_977_686,
        crt_inv: 1_269_843_026,
    },
    SmallPrime {
        prime: 2_146_908_161,
        p0i: 1_672_951_807,
        r2: 98_813_339,
        root: 1_770_745_661,
        inv_root: 1_393_783_074,
        crt_inv: 1_823_212_183,
    },
    SmallPrime {
        prime: 2_146_885_633,
        p0i: 1_006_034_943,
        r2: 661_929_322,
        root: 1_068_953_529,
        inv_root: 641_063_610,
        crt_inv: 596_476_372,
    },
    SmallPrime {
        prime: 2_146_871_297,
        p0i: 834_054_143,
        r2: 1_378_823_498,
        root: 1_788_896_577,
        inv_root: 959_521_530,
        crt_inv: 583_621_658,
    },
    SmallPrime {
        prime: 2_146_846_721,
        p0i: 196_495_359,
        r2: 1_834_738_961,
        root: 827_307_343,
        inv_root: 2_002_269_931,
        crt_inv: 1_831_804_644,
    },
    SmallPrime {
        prime: 2_146_834_433,
        p0i: 1_572_214_783,
        r2: 655_434_995,
        root: 1_825_957_452,
        inv_root: 2_005_158_872,
        crt_inv: 95_719_048,
    },
    SmallPrime {
        prime: 2_146_818_049,
        p0i: 1_505_089_535,
        r2: 963_224_779,
        root: 1_698_458_806,
        inv_root: 1_152_339_536,
        crt_inv: 1_292_562_110,
    },
    SmallPrime {
        prime: 2_146_775_041,
        p0i: 2_532_651_007,
        r2: 1_260_858_461,
        root: 1_897_922_218,
        inv_root: 1_980_311_657,
        crt_inv: 1_048_890_741,
    },
    SmallPrime {
        prime: 2_146_756_609,
        p0i: 1_840_572_415,
        r2: 1_934_326_828,
        root: 1_319_016_594,
        inv_root: 303_348_307,
        crt_inv: 309_425_167,
    },
    SmallPrime {
        prime: 2_146_744_321,
        p0i: 1_001_699_327,
        r2: 1_031_932_938,
        root: 166_920_536,
        inv_root: 125_412_453,
        crt_inv: 206_010_953,
    },
    SmallPrime {
        prime: 2_146_738_177,
        p0i: 469_016_575,
        r2: 1_034_034_169,
        root: 2_049_530_115,
        inv_root: 240_883_589,
        crt_inv: 2_109_942_428,
    },
    SmallPrime {
        prime: 2_146_736_129,
        p0i: 1_706_334_207,
        r2: 386_311_155,
        root: 1_983_901_927,
        inv_root: 399_193_796,
        crt_inv: 1_866_844_306,
    },
    SmallPrime {
        prime: 2_146_713_601,
        p0i: 1_878_278_143,
        r2: 1_917_713_332,
        root: 795_783_646,
        inv_root: 2_145_730_902,
        crt_inv: 666_529_419,
    },
    SmallPrime {
        prime: 2_146_695_169,
        p0i: 3_216_242_687,
        r2: 923_528_062,
        root: 410_549_424,
        inv_root: 826_761_640,
        crt_inv: 881_662_233,
    },
    SmallPrime {
        prime: 2_146_656_257,
        p0i: 468_934_655,
        r2: 1_316_739_849,
        root: 819_155_176,
        inv_root: 1_775_281_069,
        crt_inv: 769_010_182,
    },
    SmallPrime {
        prime: 2_146_650_113,
        p0i: 3_149_088_767,
        r2: 1_357_138_678,
        root: 1_776_223_808,
        inv_root: 1_272_363_648,
        crt_inv: 1_075_150_578,
    },
    SmallPrime {
        prime: 2_146_646_017,
        p0i: 598_947_839,
        r2: 836_424_425,
        root: 861_255_062,
        inv_root: 862_632_924,
        crt_inv: 1_452_282_057,
    },
    SmallPrime {
        prime: 2_146_643_969,
        p0i: 1_458_778_111,
        r2: 1_699_760_867,
        root: 1_128_852_454,
        inv_root: 1_250_440_960,
        crt_inv: 551_264_863,
    },
    SmallPrime {
        prime: 2_146_603_009,
        p0i: 4_008_873_983,
        r2: 258_845_279,
        root: 1_693_343_820,
        inv_root: 1_370_713_748,
        crt_inv: 896_492_399,
    },
    SmallPrime {
        prime: 2_146_572_289,
        p0i: 498_210_815,
        r2: 1_553_576_441,
        root: 1_357_574_155,
        inv_root: 2_042_997_788,
        crt_inv: 475_091_953,
    },
    SmallPrime {
        prime: 2_146_547_713,
        p0i: 2_343_679_999,
        r2: 731_429_284,
        root: 874_518_801,
        inv_root: 933_977_652,
        crt_inv: 2_038_082_698,
    },
    SmallPrime {
        prime: 2_146_508_801,
        p0i: 1_005_658_111,
        r2: 1_986_115_866,
        root: 994_764_483,
        inv_root: 1_486_111_048,
        crt_inv: 77_164_992,
    },
    SmallPrime {
        prime: 2_146_492_417,
        p0i: 3_153_125_375,
        r2: 2_074_458_334,
        root: 1_607_832_505,
        inv_root: 1_814_950_582,
        crt_inv: 1_064_849_124,
    },
    SmallPrime {
        prime: 2_146_490_369,
        p0i: 3_383_810_047,
        r2: 1_163_389_142,
        root: 1_860_189_331,
        inv_root: 766_301_042,
        crt_inv: 1_792_895_956,
    },
    SmallPrime {
        prime: 2_146_459_649,
        p0i: 1_542_479_871,
        r2: 113_653_858,
        root: 1_774_578_485,
        inv_root: 436_467_466,
        crt_inv: 509_354_151,
    },
    SmallPrime {
        prime: 2_146_447_361,
        p0i: 1_995_452_415,
        r2: 521_816_115,
        root: 984_131_366,
        inv_root: 920_695_297,
        crt_inv: 1_917_290_506,
    },
    SmallPrime {
        prime: 2_146_441_217,
        p0i: 2_108_692_479,
        r2: 106_094_619,
        root: 1_700_403_904,
        inv_root: 55_841_604,
        crt_inv: 574_542_256,
    },
    SmallPrime {
        prime: 2_146_437_121,
        p0i: 2_142_242_815,
        r2: 2_143_320_076,
        root: 1_575_554_072,
        inv_root: 1_350_403_963,
        crt_inv: 1_873_207_947,
    },
    SmallPrime {
        prime: 2_146_430_977,
        p0i: 2_129_653_759,
        r2: 84_969_459,
        root: 244_551_713,
        inv_root: 118_889_817,
        crt_inv: 571_880_191,
    },
    SmallPrime {
        prime: 2_146_418_689,
        p0i: 1_877_983_231,
        r2: 1_167_996_867,
        root: 1_775_456_464,
        inv_root: 1_211_626_453,
        crt_inv: 1_434_078_655,
    },
    SmallPrime {
        prime: 2_146_406_401,
        p0i: 1_324_322_815,
        r2: 1_313_757_074,
        root: 1_622_299_552,
        inv_root: 60_879_896,
        crt_inv: 1_023_260_741,
    },
    SmallPrime {
        prime: 2_146_404_353,
        p0i: 1_202_685_951,
        r2: 1_813_342_090,
        root: 1_162_222_118,
        inv_root: 193_969_494,
        crt_inv: 1_214_240_996,
    },
    SmallPrime {
        prime: 2_146_379_777,
        p0i: 3_383_699_455,
        r2: 1_842_644_774,
        root: 237_716_594,
        inv_root: 1_996_303_667,
        crt_inv: 1_647_718_365,
    },
    SmallPrime {
        prime: 2_146_363_393,
        p0i: 1_303_308_287,
        r2: 1_687_447_266,
        root: 1_850_889_128,
        inv_root: 545_315_431,
        crt_inv: 1_827_479_741,
    },
    SmallPrime {
        prime: 2_146_355_201,
        p0i: 61_786_111,
        r2: 269_635_263,
        root: 691_559_024,
        inv_root: 756_508_884,
        crt_inv: 1_699_936_240,
    },
    SmallPrime {
        prime: 2_146_336_769,
        p0i: 1_072_594_943,
        r2: 654_341_745,
        root: 1_871_443_110,
        inv_root: 107_703_592,
        crt_inv: 1_164_751_303,
    },
    SmallPrime {
        prime: 2_146_312_193,
        p0i: 4_226_686_975,
        r2: 1_106_990_599,
        root: 230_828_908,
        inv_root: 2_118_815_775,
        crt_inv: 547_343_662,
    },
    SmallPrime {
        prime: 2_146_293_761,
        p0i: 3_652_048_895,
        r2: 1_401_349_558,
        root: 1_527_866_384,
        inv_root: 1_939_695_340,
        crt_inv: 934_813_966,
    },
    SmallPrime {
        prime: 2_146_283_521,
        p0i: 653_111_295,
        r2: 594_294_152,
        root: 1_585_987_504,
        inv_root: 113_384_110,
        crt_inv: 901_617_467,
    },
    SmallPrime {
        prime: 2_146_203_649,
        p0i: 128_743_423,
        r2: 1_230_019_607,
        root: 2_070_978_911,
        inv_root: 1_602_264_262,
        crt_inv: 195_465_499,
    },
    SmallPrime {
        prime: 2_146_154_497,
        p0i: 732_674_047,
        r2: 1_428_919_080,
        root: 29_335_864,
        inv_root: 1_593_288_655,
        crt_inv: 2_129_713_526,
    },
    SmallPrime {
        prime: 2_146_142_209,
        p0i: 2_276_165_631,
        r2: 1_819_536_107,
        root: 649_122_195,
        inv_root: 996_268_341,
        crt_inv: 667_538_093,
    },
    SmallPrime {
        prime: 2_146_127_873,
        p0i: 2_263_568_383,
        r2: 2_015_437_475,
        root: 207_440_004,
        inv_root: 1_904_659_130,
        crt_inv: 2_030_659_201,
    },
    SmallPrime {
        prime: 2_146_099_201,
        p0i: 1_005_248_511,
        r2: 907_637_264,
        root: 559_331_750,
        inv_root: 152_292_400,
        crt_inv: 1_381_346_740,
    },
    SmallPrime {
        prime: 2_146_093_057,
        p0i: 1_135_265_791,
        r2: 453_939_696,
        root: 1_717_051_717,
        inv_root: 781_899_671,
        crt_inv: 630_273_220,
    },
    SmallPrime {
        prime: 2_146_091_009,
        p0i: 4_025_139_199,
        r2: 1_800_630_758,
        root: 1_086_157_903,
        inv_root: 1_771_609_892,
        crt_inv: 1_947_078_850,
    },
    SmallPrime {
        prime: 2_146_078_721,
        p0i: 4_008_349_695,
        r2: 2_001_965_478,
        root: 1_399_918_158,
        inv_root: 329_087_331,
        crt_inv: 2_118_472_151,
    },
    SmallPrime {
        prime: 2_146_060_289,
        p0i: 3_416_934_399,
        r2: 279_720_260,
        root: 1_683_079_797,
        inv_root: 1_885_781_100,
        crt_inv: 720_846_962,
    },
    SmallPrime {
        prime: 2_146_048_001,
        p0i: 2_645_170_175,
        r2: 1_358_862_595,
        root: 455_982_466,
        inv_root: 1_271_329_796,
        crt_inv: 1_757_914_587,
    },
    SmallPrime {
        prime: 2_146_041_857,
        p0i: 2_146_041_855,
        r2: 1_278_996_706,
        root: 70_834_413,
        inv_root: 1_910_051_359,
        crt_inv: 2_005_325_121,
    },
    SmallPrime {
        prime: 2_146_019_329,
        p0i: 1_101_637_631,
        r2: 1_427_296_360,
        root: 223_814_614,
        inv_root: 804_128_830,
        crt_inv: 1_360_420_507,
    },
    SmallPrime {
        prime: 2_145_986_561,
        p0i: 2_846_435_327,
        r2: 1_292_076_979,
        root: 1_571_468_773,
        inv_root: 1_576_376_806,
        crt_inv: 1_922_069_675,
    },
    SmallPrime {
        prime: 2_145_976_321,
        p0i: 2_145_976_319,
        r2: 2_074_996_602,
        root: 755_073_721,
        inv_root: 414_238_476,
        crt_inv: 200_778_967,
    },
    SmallPrime {
        prime: 2_145_964_033,
        p0i: 3_605_581_823,
        r2: 689_794_868,
        root: 1_452_485_437,
        inv_root: 856_502_235,
        crt_inv: 416_725_139,
    },
    SmallPrime {
        prime: 2_145_906_689,
        p0i: 2_129_129_471,
        r2: 921_247_209,
        root: 676_947_204,
        inv_root: 654_865_993,
        crt_inv: 1_812_356_432,
    },
    SmallPrime {
        prime: 2_145_875_969,
        p0i: 3_081_205_759,
        r2: 1_842_525_491,
        root: 1_326_145_670,
        inv_root: 309_498_173,
        crt_inv: 2_087_042_424,
    },
    SmallPrime {
        prime: 2_145_871_873,
        p0i: 2_779_211_775,
        r2: 962_993_434,
        root: 1_019_421_319,
        inv_root: 1_501_089_909,
        crt_inv: 653_721_111,
    },
    SmallPrime {
        prime: 2_145_841_153,
        p0i: 1_592_193_023,
        r2: 1_869_982_816,
        root: 214_096_862,
        inv_root: 1_556_972_726,
        crt_inv: 503_214_451,
    },
    SmallPrime {
        prime: 2_145_832_961,
        p0i: 384_225_279,
        r2: 384_678_957,
        root: 669_316_727,
        inv_root: 783_241_415,
        crt_inv: 1_108_169_518,
    },
    SmallPrime {
        prime: 2_145_816_577,
        p0i: 1_860_603_903,
        r2: 1_173_007_304,
        root: 1_845_637_035,
        inv_root: 826_920_248,
        crt_inv: 854_681_726,
    },
    SmallPrime {
        prime: 2_145_785_857,
        p0i: 1_571_166_207,
        r2: 669_709_063,
        root: 1_939_498_551,
        inv_root: 1_558_887_263,
        crt_inv: 633_181_476,
    },
    SmallPrime {
        prime: 2_145_755_137,
        p0i: 3_689_259_007,
        r2: 1_290_750_531,
        root: 954_377_268,
        inv_root: 91_681_545,
        crt_inv: 1_222_833_471,
    },
    SmallPrime {
        prime: 2_145_742_849,
        p0i: 4_008_013_823,
        r2: 223_279_603,
        root: 943_919_281,
        inv_root: 916_877_791,
        crt_inv: 1_449_746_232,
    },
    SmallPrime {
        prime: 2_145_728_513,
        p0i: 1_134_901_247,
        r2: 1_222_351_254,
        root: 2_118_240_515,
        inv_root: 1_429_489_422,
        crt_inv: 863_342_952,
    },
    SmallPrime {
        prime: 2_145_699_841,
        p0i: 2_745_485_311,
        r2: 1_723_896_025,
        root: 1_632_678_465,
        inv_root: 1_030_096_814,
        crt_inv: 1_093_745_233,
    },
    SmallPrime {
        prime: 2_145_691_649,
        p0i: 3_517_229_055,
        r2: 931_453_090,
        root: 54_415_538,
        inv_root: 530_452_177,
        crt_inv: 1_965_948_870,
    },
    SmallPrime {
        prime: 2_145_687_553,
        p0i: 1_705_285_631,
        r2: 1_809_739_911,
        root: 1_581_677_400,
        inv_root: 1_990_115_608,
        crt_inv: 440_621_047,
    },
    SmallPrime {
        prime: 2_145_673_217,
        p0i: 1_541_693_439,
        r2: 578_267_174,
        root: 1_396_659_387,
        inv_root: 1_723_941_977,
        crt_inv: 1_763_556_058,
    },
    SmallPrime {
        prime: 2_145_630_209,
        p0i: 2_879_633_407,
        r2: 328_648_448,
        root: 40_361_658,
        inv_root: 1_539_467_270,
        crt_inv: 1_674_729_976,
    },
    SmallPrime {
        prime: 2_145_595_393,
        p0i: 1_457_729_535,
        r2: 255_202_829,
        root: 1_400_378_563,
        inv_root: 1_431_207_189,
        crt_inv: 1_703_296_854,
    },
    SmallPrime {
        prime: 2_145_587_201,
        p0i: 518_197_247,
        r2: 2_028_299_732,
        root: 1_486_218_552,
        inv_root: 644_522_534,
        crt_inv: 1_270_684_848,
    },
    SmallPrime {
        prime: 2_145_525_761,
        p0i: 4_225_900_543,
        r2: 1_358_930_970,
        root: 1_145_038_363,
        inv_root: 878_769_963,
        crt_inv: 1_208_930_401,
    },
    SmallPrime {
        prime: 2_145_495_041,
        p0i: 3_248_596_991,
        r2: 1_641_759_544,
        root: 431_141_042,
        inv_root: 1_250_759_371,
        crt_inv: 401_371_792,
    },
    SmallPrime {
        prime: 2_145_466_369,
        p0i: 60_897_279,
        r2: 4_913_761,
        root: 1_346_487_656,
        inv_root: 1_003_126_503,
        crt_inv: 1_472_826_275,
    },
    SmallPrime {
        prime: 2_145_445_889,
        p0i: 2_913_003_519,
        r2: 1_950_341_575,
        root: 209_604_178,
        inv_root: 2_010_474_299,
        crt_inv: 190_633_762,
    },
    SmallPrime {
        prime: 2_145_390_593,
        p0i: 2_128_613_375,
        r2: 2_111_959_069,
        root: 1_977_319_511,
        inv_root: 253_671_817,
        crt_inv: 711_951_677,
    },
    SmallPrime {
        prime: 2_145_372_161,
        p0i: 1_939_851_263,
        r2: 1_176_002_444,
        root: 230_466_302,
        inv_root: 1_564_380_182,
        crt_inv: 318_701_388,
    },
    SmallPrime {
        prime: 2_145_361_921,
        p0i: 1_541_382_143,
        r2: 879_247_163,
        root: 1_458_754_908,
        inv_root: 789_794_840,
        crt_inv: 1_032_907_577,
    },
    SmallPrime {
        prime: 2_145_359_873,
        p0i: 1_436_522_495,
        r2: 1_349_830_443,
        root: 160_850_239,
        inv_root: 842_688_712,
        crt_inv: 977_726_147,
    },
    SmallPrime {
        prime: 2_145_355_777,
        p0i: 1_201_637_375,
        r2: 246_501_130,
        root: 1_714_048_525,
        inv_root: 1_460_503_641,
        crt_inv: 167_731_422,
    },
    SmallPrime {
        prime: 2_145_343_489,
        p0i: 295_655_423,
        r2: 2_034_128_553,
        root: 85_533_909,
        inv_root: 89_392_725,
        crt_inv: 1_282_860_004,
    },
    SmallPrime {
        prime: 2_145_325_057,
        p0i: 2_665_418_751,
        r2: 1_621_650_965,
        root: 1_422_485_923,
        inv_root: 288_923_379,
        crt_inv: 911_614_733,
    },
    SmallPrime {
        prime: 2_145_318_913,
        p0i: 1_872_689_151,
        r2: 659_138_019,
        root: 507_124_624,
        inv_root: 1_410_089_651,
        crt_inv: 131_619_480,
    },
    SmallPrime {
        prime: 2_145_312_769,
        p0i: 1_004_462_079,
        r2: 2_144_542_130,
        root: 601_028_071,
        inv_root: 309_708_965,
        crt_inv: 1_694_238_751,
    },
    SmallPrime {
        prime: 2_145_300_481,
        p0i: 3_336_482_815,
        r2: 1_732_525_390,
        root: 1_940_872_306,
        inv_root: 2_008_521_418,
        crt_inv: 313_780_675,
    },
    SmallPrime {
        prime: 2_145_282_049,
        p0i: 4_120_799_231,
        r2: 1_238_750_391,
        root: 1_797_682_851,
        inv_root: 557_030_104,
        crt_inv: 1_782_843_353,
    },
    SmallPrime {
        prime: 2_145_232_897,
        p0i: 27_109_375,
        r2: 1_795_543_839,
        root: 1_037_744_642,
        inv_root: 1_557_646_622,
        crt_inv: 900_304_126,
    },
    SmallPrime {
        prime: 2_145_218_561,
        p0i: 4_007_489_535,
        r2: 1_315_715_750,
        root: 1_070_968_735,
        inv_root: 736_559_602,
        crt_inv: 1_443_800_839,
    },
    SmallPrime {
        prime: 2_145_187_841,
        p0i: 1_335_687_167,
        r2: 13_023_648,
        root: 1_309_044_639,
        inv_root: 1_866_831_222,
        crt_inv: 399_747_323,
    },
    SmallPrime {
        prime: 2_145_181_697,
        p0i: 3_151_814_655,
        r2: 1_518_459_244,
        root: 1_993_483_355,
        inv_root: 691_838_010,
        crt_inv: 615_546_001,
    },
    SmallPrime {
        prime: 2_145_175_553,
        p0i: 597_477_375,
        r2: 1_181_348_151,
        root: 703_506_449,
        inv_root: 1_514_472_518,
        crt_inv: 488_565_539,
    },
    SmallPrime {
        prime: 2_145_079_297,
        p0i: 2_262_519_807,
        r2: 1_805_182_441,
        root: 1_948_507_193,
        inv_root: 198_785_189,
        crt_inv: 638_515_383,
    },
    SmallPrime {
        prime: 2_145_021_953,
        p0i: 2_396_680_191,
        r2: 1_021_023_200,
        root: 896_525_833,
        inv_root: 286_005_075,
        crt_inv: 1_441_021_596,
    },
    SmallPrime {
        prime: 2_145_015_809,
        p0i: 2_174_375_935,
        r2: 2_117_792_680,
        root: 1_601_002_661,
        inv_root: 347_118_679,
        crt_inv: 1_157_904_101,
    },
    SmallPrime {
        prime: 2_145_003_521,
        p0i: 1_503_275_007,
        r2: 929_358_646,
        root: 1_668_692_954,
        inv_root: 37_145_528,
        crt_inv: 641_759_047,
    },
    SmallPrime {
        prime: 2_144_960_513,
        p0i: 1_071_218_687,
        r2: 2_014_663_077,
        root: 813_829_821,
        inv_root: 819_596_313,
        crt_inv: 63_874_550,
    },
    SmallPrime {
        prime: 2_144_944_129,
        p0i: 4_023_992_319,
        r2: 1_528_910_090,
        root: 1_405_891_381,
        inv_root: 2_038_603_849,
        crt_inv: 1_893_894_911,
    },
    SmallPrime {
        prime: 2_144_935_937,
        p0i: 1_004_085_247,
        r2: 1_020_776_636,
        root: 1_264_145_057,
        inv_root: 131_908_564,
        crt_inv: 1_538_042_171,
    },
    SmallPrime {
        prime: 2_144_894_977,
        p0i: 1_071_153_151,
        r2: 117_657_395,
        root: 1_658_068_046,
        inv_root: 1_863_791_040,
        crt_inv: 315_971_662,
    },
    SmallPrime {
        prime: 2_144_888_833,
        p0i: 3_583_535_103,
        r2: 1_035_349_752,
        root: 631_245_709,
        inv_root: 221_833_619,
        crt_inv: 2_112_295_623,
    },
    SmallPrime {
        prime: 2_144_880_641,
        p0i: 3_952_625_663,
        r2: 2_014_869_161,
        root: 1_728_523_150,
        inv_root: 1_503_761_981,
        crt_inv: 2_007_376_047,
    },
    SmallPrime {
        prime: 2_144_864_257,
        p0i: 4_288_153_599,
        r2: 1_298_675_209,
        root: 544_582_669,
        inv_root: 1_272_986_021,
        crt_inv: 1_915_075_671,
    },
    SmallPrime {
        prime: 2_144_827_393,
        p0i: 3_080_157_183,
        r2: 1_123_663_006,
        root: 160_045_786,
        inv_root: 473_495_242,
        crt_inv: 813_254_440,
    },
    SmallPrime {
        prime: 2_144_806_913,
        p0i: 1_234_642_943,
        r2: 731_069_394,
        root: 2_014_053_847,
        inv_root: 1_766_552_348,
        crt_inv: 857_353_667,
    },
    SmallPrime {
        prime: 2_144_796_673,
        p0i: 2_144_796_671,
        r2: 1_796_197_228,
        root: 54_648_661,
        inv_root: 347_997_993,
        crt_inv: 2_024_676_365,
    },
    SmallPrime {
        prime: 2_144_778_241,
        p0i: 1_536_604_159,
        r2: 685_152_946,
        root: 1_271_425_633,
        inv_root: 321_887_990,
        crt_inv: 1_348_054_165,
    },
    SmallPrime {
        prime: 2_144_759_809,
        p0i: 248_934_399,
        r2: 154_114_551,
        root: 1_526_637_592,
        inv_root: 1_903_326_258,
        crt_inv: 1_432_928_978,
    },
    SmallPrime {
        prime: 2_144_757_761,
        p0i: 1_972_791_295,
        r2: 1_931_452_899,
        root: 132_970_580,
        inv_root: 1_653_105_390,
        crt_inv: 1_502_698_593,
    },
    SmallPrime {
        prime: 2_144_729_089,
        p0i: 3_751_147_519,
        r2: 319_799_485,
        root: 856_415_206,
        inv_root: 2_139_235_838,
        crt_inv: 1_528_560_673,
    },
    SmallPrime {
        prime: 2_144_727_041,
        p0i: 1_054_207_999,
        r2: 456_984_744,
        root: 648_538_322,
        inv_root: 1_211_291_222,
        crt_inv: 1_040_592_824,
    },
    SmallPrime {
        prime: 2_144_696_321,
        p0i: 2_543_155_199,
        r2: 117_528_426,
        root: 396_088_388,
        inv_root: 1_351_318_511,
        crt_inv: 1_705_928_562,
    },
    SmallPrime {
        prime: 2_144_667_649,
        p0i: 798_296_063,
        r2: 1_911_610_943,
        root: 338_234_827,
        inv_root: 1_761_076_141,
        crt_inv: 1_009_985_854,
    },
    SmallPrime {
        prime: 2_144_573_441,
        p0i: 2_509_477_887,
        r2: 1_537_057_360,
        root: 570_563_298,
        inv_root: 647_497_611,
        crt_inv: 1_089_716_523,
    },
    SmallPrime {
        prime: 2_144_555_009,
        p0i: 2_261_995_519,
        r2: 1_259_090_311,
        root: 1_645_617_705,
        inv_root: 28_737_134,
        crt_inv: 311_642_518,
    },
    SmallPrime {
        prime: 2_144_550_913,
        p0i: 4_023_599_103,
        r2: 852_574_554,
        root: 787_018_986,
        inv_root: 2_112_202_798,
        crt_inv: 1_495_324_375,
    },
    SmallPrime {
        prime: 2_144_536_577,
        p0i: 1_335_035_903,
        r2: 1_561_905_341,
        root: 2_144_070_617,
        inv_root: 1_829_236_274,
        crt_inv: 1_925_884_510,
    },
    SmallPrime {
        prime: 2_144_524_289,
        p0i: 1_771_231_231,
        r2: 418_502_709,
        root: 1_096_979_205,
        inv_root: 1_715_236_225,
        crt_inv: 4_942_642,
    },
    SmallPrime {
        prime: 2_144_512_001,
        p0i: 1_905_436_671,
        r2: 486_401_965,
        root: 371_227_774,
        inv_root: 621_999_585,
        crt_inv: 248_381_878,
    },
    SmallPrime {
        prime: 2_144_468_993,
        p0i: 2_144_468_991,
        r2: 1_685_175_757,
        root: 1_750_820_831,
        inv_root: 1_117_048_683,
        crt_inv: 375_676_619,
    },
    SmallPrime {
        prime: 2_144_458_753,
        p0i: 428_988_415,
        r2: 481_506_649,
        root: 208_627_545,
        inv_root: 1_669_824_636,
        crt_inv: 994_022_373,
    },
    SmallPrime {
        prime: 2_144_421_889,
        p0i: 3_683_731_455,
        r2: 111_545_270,
        root: 490_157_982,
        inv_root: 598_291_463,
        crt_inv: 1_506_819_637,
    },
    SmallPrime {
        prime: 2_144_409_601,
        p0i: 1_301_354_495,
        r2: 1_696_205_610,
        root: 1_773_221_211,
        inv_root: 1_190_821_653,
        crt_inv: 703_296_234,
    },
    SmallPrime {
        prime: 2_144_370_689,
        p0i: 1_070_628_863,
        r2: 410_368_360,
        root: 1_852_155_417,
        inv_root: 1_241_424_587,
        crt_inv: 1_916_372_058,
    },
    SmallPrime {
        prime: 2_144_348_161,
        p0i: 2_039_490_559,
        r2: 2_058_332_258,
        root: 380_925_864,
        inv_root: 1_763_931_741,
        crt_inv: 1_080_707_148,
    },
    SmallPrime {
        prime: 2_144_335_873,
        p0i: 2_140_141_567,
        r2: 189_861_841,
        root: 1_779_816_687,
        inv_root: 1_155_526_432,
        crt_inv: 1_839_197_694,
    },
    SmallPrime {
        prime: 2_144_329_729,
        p0i: 2_077_220_863,
        r2: 782_112_649,
        root: 526_684_710,
        inv_root: 1_471_877_186,
        crt_inv: 752_775_607,
    },
    SmallPrime {
        prime: 2_144_327_681,
        p0i: 2_039_470_079,
        r2: 1_046_835_057,
        root: 1_247_119_374,
        inv_root: 1_480_573_420,
        crt_inv: 1_180_445_680,
    },
    SmallPrime {
        prime: 2_144_309_249,
        p0i: 1_322_225_663,
        r2: 655_091_351,
        root: 1_601_388_861,
        inv_root: 546_007_835,
        crt_inv: 774_279_999,
    },
    SmallPrime {
        prime: 2_144_296_961,
        p0i: 466_575_359,
        r2: 478_811_653,
        root: 1_358_954_307,
        inv_root: 277_575_578,
        crt_inv: 1_153_736_907,
    },
    SmallPrime {
        prime: 2_144_290_817,
        p0i: 4_220_471_295,
        r2: 845_002_172,
        root: 1_883_197_481,
        inv_root: 20_750_133,
        crt_inv: 894_854_412,
    },
    SmallPrime {
        prime: 2_144_243_713,
        p0i: 1_859_031_039,
        r2: 134_828_934,
        root: 37_546_773,
        inv_root: 2_020_974_628,
        crt_inv: 1_786_100_430,
    },
    SmallPrime {
        prime: 2_144_237_569,
        p0i: 663_648_255,
        r2: 981_840_700,
        root: 819_447_626,
        inv_root: 828_884_995,
        crt_inv: 1_801_721_724,
    },
    SmallPrime {
        prime: 2_144_161_793,
        p0i: 1_187_860_479,
        r2: 1_312_055_195,
        root: 492_584_100,
        inv_root: 284_208_050,
        crt_inv: 991_575_551,
    },
    SmallPrime {
        prime: 2_144_155_649,
        p0i: 3_280_812_031,
        r2: 1_909_512_015,
        root: 1_038_118_142,
        inv_root: 557_855_457,
        crt_inv: 351_830_619,
    },
    SmallPrime {
        prime: 2_144_137_217,
        p0i: 516_747_263,
        r2: 1_231_150_697,
        root: 1_145_329_724,
        inv_root: 1_222_551_687,
        crt_inv: 1_031_682_140,
    },
    SmallPrime {
        prime: 2_144_120_833,
        p0i: 2_261_561_343,
        r2: 1_725_803_932,
        root: 85_962_159,
        inv_root: 1_987_475_484,
        crt_inv: 1_541_754_604,
    },
    SmallPrime {
        prime: 2_144_071_681,
        p0i: 4_274_778_111,
        r2: 1_126_468_398,
        root: 956_241_311,
        inv_root: 2_057_260_329,
        crt_inv: 1_928_592_240,
    },
    SmallPrime {
        prime: 2_144_065_537,
        p0i: 965_466_111,
        r2: 1_878_788_832,
        root: 1_053_853_819,
        inv_root: 587_985_232,
        crt_inv: 409_128_944,
    },
    SmallPrime {
        prime: 2_144_028_673,
        p0i: 998_983_679,
        r2: 2_034_483_463,
        root: 85_221_004,
        inv_root: 692_082_439,
        crt_inv: 2_038_010_847,
    },
    SmallPrime {
        prime: 2_144_010_241,
        p0i: 2_144_010_239,
        r2: 842_246_168,
        root: 579_253_174,
        inv_root: 1_365_083_779,
        crt_inv: 893_394_979,
    },
    SmallPrime {
        prime: 2_143_952_897,
        p0i: 4_224_327_679,
        r2: 754_017_578,
        root: 344_456_872,
        inv_root: 574_149_142,
        crt_inv: 951_344_542,
    },
    SmallPrime {
        prime: 2_143_940_609,
        p0i: 3_200_905_215,
        r2: 1_412_359_304,
        root: 691_093_159,
        inv_root: 1_240_091_757,
        crt_inv: 209_561_083,
    },
    SmallPrime {
        prime: 2_143_918_081,
        p0i: 1_971_951_615,
        r2: 1_479_162_717,
        root: 1_879_554_798,
        inv_root: 1_607_927_459,
        crt_inv: 1_573_571_606,
    },
    SmallPrime {
        prime: 2_143_899_649,
        p0i: 3_335_081_983,
        r2: 1_640_239_719,
        root: 1_873_544_500,
        inv_root: 512_920_036,
        crt_inv: 980_684_517,
    },
    SmallPrime {
        prime: 2_143_891_457,
        p0i: 382_283_775,
        r2: 1_157_894_649,
        root: 1_152_913_815,
        inv_root: 2_082_762_113,
        crt_inv: 174_332_902,
    },
    SmallPrime {
        prime: 2_143_885_313,
        p0i: 3_448_313_855,
        r2: 77_697_446,
        root: 1_272_010_615,
        inv_root: 639_087_423,
        crt_inv: 788_921_708,
    },
    SmallPrime {
        prime: 2_143_854_593,
        p0i: 466_132_991,
        r2: 1_365_712_904,
        root: 234_096_830,
        inv_root: 1_624_926_716,
        crt_inv: 267_754_392,
    },
    SmallPrime {
        prime: 2_143_836_161,
        p0i: 3_783_809_023,
        r2: 200_636_173,
        root: 802_456_521,
        inv_root: 972_626_486,
        crt_inv: 1_579_347_589,
    },
    SmallPrime {
        prime: 2_143_762_433,
        p0i: 1_669_806_079,
        r2: 1_374_323_479,
        root: 122_119_316,
        inv_root: 523_389_252,
        crt_inv: 528_105_857,
    },
    SmallPrime {
        prime: 2_143_756_289,
        p0i: 3_150_389_247,
        r2: 226_179_777,
        root: 2_014_672_070,
        inv_root: 977_903_451,
        crt_inv: 205_998_472,
    },
    SmallPrime {
        prime: 2_143_713_281,
        p0i: 2_810_607_615,
        r2: 674_480_231,
        root: 499_335_673,
        inv_root: 1_923_111_979,
        crt_inv: 170_087_335,
    },
    SmallPrime {
        prime: 2_143_690_753,
        p0i: 4_224_065_535,
        r2: 1_119_041_321,
        root: 293_184_621,
        inv_root: 548_955_895,
        crt_inv: 1_709_245_285,
    },
    SmallPrime {
        prime: 2_143_670_273,
        p0i: 3_066_417_151,
        r2: 966_374_918,
        root: 1_855_603_277,
        inv_root: 1_939_385_627,
        crt_inv: 1_369_708_529,
    },
    SmallPrime {
        prime: 2_143_666_177,
        p0i: 1_875_230_719,
        r2: 1_768_658_380,
        root: 1_592_043_954,
        inv_root: 626_312_185,
        crt_inv: 1_973_259_130,
    },
    SmallPrime {
        prime: 2_143_645_697,
        p0i: 4_005_916_671,
        r2: 1_369_531_559,
        root: 1_496_045_094,
        inv_root: 868_812_782,
        crt_inv: 743_685_730,
    },
    SmallPrime {
        prime: 2_143_641_601,
        p0i: 2_613_403_647,
        r2: 836_342_892,
        root: 137_205_166,
        inv_root: 1_106_494_107,
        crt_inv: 1_904_307_099,
    },
    SmallPrime {
        prime: 2_143_635_457,
        p0i: 2_609_203_199,
        r2: 1_360_942_100,
        root: 611_274_460,
        inv_root: 1_430_230_424,
        crt_inv: 634_419_595,
    },
    SmallPrime {
        prime: 2_143_621_121,
        p0i: 3_737_456_639,
        r2: 190_915_397,
        root: 456_284_400,
        inv_root: 1_315_071_924,
        crt_inv: 1_321_642_891,
    },
    SmallPrime {
        prime: 2_143_598_593,
        p0i: 998_553_599,
        r2: 155_040_255,
        root: 1_748_188_596,
        inv_root: 1_338_143_543,
        crt_inv: 1_507_236_419,
    },
    SmallPrime {
        prime: 2_143_567_873,
        p0i: 1_875_132_415,
        r2: 1_411_420_224,
        root: 961_363_405,
        inv_root: 100_809_682,
        crt_inv: 4_006_593,
    },
    SmallPrime {
        prime: 2_143_561_729,
        p0i: 964_962_303,
        r2: 1_285_824_486,
        root: 1_745_824_462,
        inv_root: 52_145_752,
        crt_inv: 1_898_334_618,
    },
    SmallPrime {
        prime: 2_143_553_537,
        p0i: 1_065_617_407,
        r2: 1_589_845_870,
        root: 642_609_604,
        inv_root: 876_094_006,
        crt_inv: 1_160_521_531,
    },
    SmallPrime {
        prime: 2_143_541_249,
        p0i: 3_112_425_471,
        r2: 912_656_057,
        root: 832_462_820,
        inv_root: 1_196_335_625,
        crt_inv: 50_513_987,
    },
    SmallPrime {
        prime: 2_143_531_009,
        p0i: 3_871_584_255,
        r2: 917_220_898,
        root: 733_999_433,
        inv_root: 1_060_086_084,
        crt_inv: 957_280_110,
    },
    SmallPrime {
        prime: 2_143_522_817,
        p0i: 3_468_922_879,
        r2: 1_098_374_569,
        root: 2_134_640_637,
        inv_root: 1_812_047_677,
        crt_inv: 957_540_519,
    },
    SmallPrime {
        prime: 2_143_506_433,
        p0i: 2_260_946_943,
        r2: 933_735_606,
        root: 453_429_574,
        inv_root: 1_461_625_836,
        crt_inv: 1_505_133_897,
    },
    SmallPrime {
        prime: 2_143_488_001,
        p0i: 1_333_987_327,
        r2: 1_985_268_644,
        root: 2_074_073_649,
        inv_root: 1_479_394_204,
        crt_inv: 1_064_535_019,
    },
    SmallPrime {
        prime: 2_143_469_569,
        p0i: 4_022_517_759,
        r2: 1_477_872_272,
        root: 1_513_292_205,
        inv_root: 1_862_896_587,
        crt_inv: 1_004_190_392,
    },
    SmallPrime {
        prime: 2_143_426_561,
        p0i: 495_065_087,
        r2: 186_028_039,
        root: 1_375_811_092,
        inv_root: 173_677_829,
        crt_inv: 2_089_274_222,
    },
    SmallPrime {
        prime: 2_143_383_553,
        p0i: 1_858_170_879,
        r2: 887_211_384,
        root: 2_134_877_926,
        inv_root: 1_608_809_321,
        crt_inv: 1_661_543_915,
    },
    SmallPrime {
        prime: 2_143_377_409,
        p0i: 2_978_043_903,
        r2: 1_281_348_890,
        root: 1_288_031_453,
        inv_root: 483_115_862,
        crt_inv: 1_970_346_133,
    },
    SmallPrime {
        prime: 2_143_363_073,
        p0i: 1_002_512_383,
        r2: 1_950_991_422,
        root: 1_122_143_235,
        inv_root: 1_166_724_603,
        crt_inv: 1_788_468_869,
    },
    SmallPrime {
        prime: 2_143_260_673,
        p0i: 1_321_177_087,
        r2: 2_069_683_714,
        root: 1_805_244_102,
        inv_root: 1_261_092_720,
        crt_inv: 903_254_409,
    },
    SmallPrime {
        prime: 2_143_246_337,
        p0i: 293_558_271,
        r2: 1_176_536_351,
        root: 1_950_051_640,
        inv_root: 309_589_975,
        crt_inv: 1_529_083_832,
    },
    SmallPrime {
        prime: 2_143_209_473,
        p0i: 58_640_383,
        r2: 1_560_740_565,
        root: 218_139_536,
        inv_root: 1_255_708_568,
        crt_inv: 1_698_136_215,
    },
    SmallPrime {
        prime: 2_143_203_329,
        p0i: 3_334_385_663,
        r2: 1_971_538_547,
        root: 1_999_593_400,
        inv_root: 1_859_827_267,
        crt_inv: 1_956_345_089,
    },
    SmallPrime {
        prime: 2_143_160_321,
        p0i: 2_675_836_927,
        r2: 477_597_631,
        root: 884_313_283,
        inv_root: 2_113_130_436,
        crt_inv: 1_457_071_330,
    },
    SmallPrime {
        prime: 2_143_129_601,
        p0i: 2_394_787_839,
        r2: 546_440_653,
        root: 1_295_503_643,
        inv_root: 2_080_414_454,
        crt_inv: 1_206_105_984,
    },
    SmallPrime {
        prime: 2_143_123_457,
        p0i: 394_098_687,
        r2: 612_601_193,
        root: 1_693_130_333,
        inv_root: 43_008_062,
        crt_inv: 16_697_358,
    },
    SmallPrime {
        prime: 2_143_100_929,
        p0i: 1_002_250_239,
        r2: 591_926_265,
        root: 1_101_885_974,
        inv_root: 315_537_419,
        crt_inv: 1_388_418_046,
    },
    SmallPrime {
        prime: 2_143_092_737,
        p0i: 2_143_092_735,
        r2: 1_205_498_739,
        root: 1_071_117_401,
        inv_root: 276_869_279,
        crt_inv: 1_816_776_329,
    },
    SmallPrime {
        prime: 2_143_082_497,
        p0i: 2_306_660_351,
        r2: 1_658_985_163,
        root: 2_126_748_415,
        inv_root: 1_783_080_325,
        crt_inv: 1_909_268_843,
    },
    SmallPrime {
        prime: 2_143_062_017,
        p0i: 2_004_649_983,
        r2: 806_738_297,
        root: 1_026_831_688,
        inv_root: 2_035_800_522,
        crt_inv: 754_902_198,
    },
    SmallPrime {
        prime: 2_143_051_777,
        p0i: 1_539_071_999,
        r2: 1_644_097_744,
        root: 1_553_535_853,
        inv_root: 2_052_185_358,
        crt_inv: 1_958_510_946,
    },
    SmallPrime {
        prime: 2_143_025_153,
        p0i: 1_065_089_023,
        r2: 48_408_341,
        root: 1_525_464_941,
        inv_root: 1_852_830_390,
        crt_inv: 755_368_639,
    },
    SmallPrime {
        prime: 2_143_006_721,
        p0i: 3_871_059_967,
        r2: 1_620_020_706,
        root: 2_138_083_553,
        inv_root: 30_951_415,
        crt_inv: 1_336_294_009,
    },
    SmallPrime {
        prime: 2_142_996_481,
        p0i: 2_273_019_903,
        r2: 576_994_614,
        root: 1_383_533,
        inv_root: 1_219_848_252,
        crt_inv: 1_992_320_100,
    },
    SmallPrime {
        prime: 2_142_976_001,
        p0i: 2_742_761_471,
        r2: 1_018_092_510,
        root: 1_458_681_506,
        inv_root: 608_641_646,
        crt_inv: 190_719_147,
    },
    SmallPrime {
        prime: 2_142_965_761,
        p0i: 515_575_807,
        r2: 359_250_737,
        root: 1_354_388_786,
        inv_root: 2_131_235_811,
        crt_inv: 1_323_949_132,
    },
    SmallPrime {
        prime: 2_142_916_609,
        p0i: 649_744_383,
        r2: 1_208_571_887,
        root: 1_878_268_755,
        inv_root: 1_560_639_011,
        crt_inv: 1_431_405_645,
    },
    SmallPrime {
        prime: 2_142_892_033,
        p0i: 3_199_856_639,
        r2: 340_166_218,
        root: 771_047_236,
        inv_root: 1_294_387_139,
        crt_inv: 1_350_670_764,
    },
    SmallPrime {
        prime: 2_142_885_889,
        p0i: 2_574_899_199,
        r2: 1_416_994_273,
        root: 869_163_275,
        inv_root: 1_050_539_694,
        crt_inv: 503_308_105,
    },
    SmallPrime {
        prime: 2_142_871_553,
        p0i: 3_686_375_423,
        r2: 823_272_682,
        root: 1_330_177_723,
        inv_root: 1_618_603_945,
        crt_inv: 680_882_765,
    },
    SmallPrime {
        prime: 2_142_861_313,
        p0i: 3_615_062_015,
        r2: 185_662_521,
        root: 59_302_870,
        inv_root: 1_086_768_468,
        crt_inv: 733_960_061,
    },
    SmallPrime {
        prime: 2_142_830_593,
        p0i: 2_142_830_591,
        r2: 1_184_916_005,
        root: 1_079_082_138,
        inv_root: 801_265_712,
        crt_inv: 1_392_890_675,
    },
    SmallPrime {
        prime: 2_142_803_969,
        p0i: 2_776_143_871,
        r2: 1_898_723_413,
        root: 612_877_597,
        inv_root: 748_398_044,
        crt_inv: 719_565_838,
    },
    SmallPrime {
        prime: 2_142_785_537,
        p0i: 1_723_355_135,
        r2: 1_938_177_810,
        root: 901_717_203,
        inv_root: 1_921_085_502,
        crt_inv: 1_027_865_724,
    },
    SmallPrime {
        prime: 2_142_779_393,
        p0i: 4_084_742_143,
        r2: 1_843_695_270,
        root: 956_271_994,
        inv_root: 1_027_905_184,
        crt_inv: 437_886_242,
    },
    SmallPrime {
        prime: 2_142_724_097,
        p0i: 465_002_495,
        r2: 1_786_272_468,
        root: 2_057_509_300,
        inv_root: 596_569_659,
        crt_inv: 833_374_098,
    },
    SmallPrime {
        prime: 2_142_707_713,
        p0i: 3_149_340_671,
        r2: 1_726_077_360,
        root: 110_521_970,
        inv_root: 490_838_647,
        crt_inv: 570_919_333,
    },
    SmallPrime {
        prime: 2_142_658_561,
        p0i: 3_686_162_431,
        r2: 1_631_852_094,
        root: 261_726_828,
        inv_root: 931_917_077,
        crt_inv: 2_005_364_883,
    },
    SmallPrime {
        prime: 2_142_638_081,
        p0i: 3_199_602_687,
        r2: 1_965_839_564,
        root: 408_833_423,
        inv_root: 1_753_224_304,
        crt_inv: 1_152_041_797,
    },
    SmallPrime {
        prime: 2_142_564_353,
        p0i: 515_174_399,
        r2: 1_080_848_266,
        root: 1_517_077_457,
        inv_root: 1_548_531_958,
        crt_inv: 823_650_319,
    },
    SmallPrime {
        prime: 2_142_533_633,
        p0i: 2_272_557_055,
        r2: 392_959_315,
        root: 729_816_849,
        inv_root: 921_579_743,
        crt_inv: 129_344_001,
    },
    SmallPrime {
        prime: 2_142_529_537,
        p0i: 359_950_335,
        r2: 17_286_407,
        root: 1_033_141_274,
        inv_root: 1_935_370_361,
        crt_inv: 921_394_177,
    },
    SmallPrime {
        prime: 2_142_527_489,
        p0i: 1_538_547_711,
        r2: 2_022_542_562,
        root: 591_503_450,
        inv_root: 522_147_359,
        crt_inv: 1_308_604_835,
    },
    SmallPrime {
        prime: 2_142_502_913,
        p0i: 2_142_502_911,
        r2: 862_145_305,
        root: 1_943_481_144,
        inv_root: 733_213_664,
        crt_inv: 364_106_514,
    },
    SmallPrime {
        prime: 2_142_498_817,
        p0i: 4_273_205_247,
        r2: 1_497_774_797,
        root: 362_230_737,
        inv_root: 2_058_280_749,
        crt_inv: 1_402_886_894,
    },
    SmallPrime {
        prime: 2_142_416_897,
        p0i: 1_186_115_583,
        r2: 1_820_910_794,
        root: 869_347_984,
        inv_root: 1_125_890_573,
        crt_inv: 823_863_638,
    },
    SmallPrime {
        prime: 2_142_363_649,
        p0i: 4_222_738_431,
        r2: 1_712_603_348,
        root: 839_133_619,
        inv_root: 770_847_044,
        crt_inv: 892_019_817,
    },
    SmallPrime {
        prime: 2_142_351_361,
        p0i: 2_796_662_783,
        r2: 639_467_496,
        root: 472_998_882,
        inv_root: 259_948_593,
        crt_inv: 1_009_074_045,
    },
    SmallPrime {
        prime: 2_142_330_881,
        p0i: 2_612_092_927,
        r2: 119_930_462,
        root: 898_272_391,
        inv_root: 1_611_927_337,
        crt_inv: 1_395_844_887,
    },
    SmallPrime {
        prime: 2_142_314_497,
        p0i: 1_001_463_807,
        r2: 417_987_874,
        root: 952_188_691,
        inv_root: 1_472_816_610,
        crt_inv: 1_525_176_551,
    },
    SmallPrime {
        prime: 2_142_289_921,
        p0i: 4_021_338_111,
        r2: 626_441_030,
        root: 1_087_932_551,
        inv_root: 1_833_827_076,
        crt_inv: 1_287_261_065,
    },
    SmallPrime {
        prime: 2_142_283_777,
        p0i: 292_595_711,
        r2: 1_437_184_719,
        root: 1_990_366_532,
        inv_root: 718_034_518,
        crt_inv: 2_141_169_066,
    },
    SmallPrime {
        prime: 2_142_277_633,
        p0i: 783_323_135,
        r2: 409_102_935,
        root: 1_109_091_844,
        inv_root: 1_748_524_698,
        crt_inv: 1_404_314_290,
    },
    SmallPrime {
        prime: 2_142_263_297,
        p0i: 1_634_752_511,
        r2: 1_332_648_256,
        root: 1_458_675_808,
        inv_root: 1_235_027_887,
        crt_inv: 862_728_790,
    },
    SmallPrime {
        prime: 2_142_208_001,
        p0i: 1_068_466_175,
        r2: 1_397_470_467,
        root: 1_098_539_573,
        inv_root: 1_097_351_447,
        crt_inv: 1_965_727_963,
    },
    SmallPrime {
        prime: 2_142_164_993,
        p0i: 695_130_111,
        r2: 1_066_940_847,
        root: 3_394_841,
        inv_root: 337_813_155,
        crt_inv: 2_063_673_696,
    },
    SmallPrime {
        prime: 2_142_097_409,
        p0i: 3_064_844_287,
        r2: 297_225_318,
        root: 190_118_328,
        inv_root: 120_193_342,
        crt_inv: 1_425_544_062,
    },
    SmallPrime {
        prime: 2_142_087_169,
        p0i: 23_963_647,
        r2: 1_242_139_544,
        root: 508_378_060,
        inv_root: 2_119_898_775,
        crt_inv: 1_644_552_134,
    },
    SmallPrime {
        prime: 2_142_078_977,
        p0i: 1_735_231_487,
        r2: 34_593_522,
        root: 662_801_663,
        inv_root: 1_837_465_297,
        crt_inv: 1_388_457_155,
    },
    SmallPrime {
        prime: 2_142_074_881,
        p0i: 393_050_111,
        r2: 1_775_241_888,
        root: 546_076_620,
        inv_root: 753_976_398,
        crt_inv: 1_286_409_850,
    },
    SmallPrime {
        prime: 2_142_044_161,
        p0i: 2_142_044_159,
        r2: 1_993_353_265,
        root: 20_421_055,
        inv_root: 1_749_390_716,
        crt_inv: 453_736_187,
    },
    SmallPrime {
        prime: 2_142_025_729,
        p0i: 3_144_464_383,
        r2: 1_054_015_161,
        root: 216_592_874,
        inv_root: 174_350_842,
        crt_inv: 2_000_851_460,
    },
    SmallPrime {
        prime: 2_142_011_393,
        p0i: 1_068_269_567,
        r2: 1_022_043_540,
        root: 154_322_400,
        inv_root: 1_364_900_586,
        crt_inv: 1_216_790_673,
    },
    SmallPrime {
        prime: 2_141_974_529,
        p0i: 4_272_680_959,
        r2: 878_244_511,
        root: 450_223_676,
        inv_root: 840_019_780,
        crt_inv: 936_239_114,
    },
    SmallPrime {
        prime: 2_141_943_809,
        p0i: 4_151_015_423,
        r2: 181_002_276,
        root: 1_766_661_673,
        inv_root: 824_377_997,
        crt_inv: 898_611_110,
    },
    SmallPrime {
        prime: 2_141_933_569,
        p0i: 2_259_374_079,
        r2: 921_001_808,
        root: 138_101_311,
        inv_root: 1_597_307_312,
        crt_inv: 1_683_735_850,
    },
    SmallPrime {
        prime: 2_141_931_521,
        p0i: 996_886_527,
        r2: 2_026_958_630,
        root: 786_548_950,
        inv_root: 491_009_818,
        crt_inv: 1_487_647_832,
    },
    SmallPrime {
        prime: 2_141_902_849,
        p0i: 3_916_093_439,
        r2: 1_774_507_217,
        root: 1_503_936_548,
        inv_root: 2_011_562_721,
        crt_inv: 803_375_820,
    },
    SmallPrime {
        prime: 2_141_890_561,
        p0i: 4_050_298_879,
        r2: 1_242_184_656,
        root: 1_606_622_264,
        inv_root: 973_689_178,
        crt_inv: 1_298_783_383,
    },
    SmallPrime {
        prime: 2_141_857_793,
        p0i: 1_500_129_279,
        r2: 47_495_456,
        root: 1_818_547_837,
        inv_root: 1_933_124_842,
        crt_inv: 1_327_760_978,
    },
    SmallPrime {
        prime: 2_141_833_217,
        p0i: 3_546_925_055,
        r2: 534_546_202,
        root: 500_926_182,
        inv_root: 2_118_308_644,
        crt_inv: 1_496_583_315,
    },
    SmallPrime {
        prime: 2_141_820_929,
        p0i: 1_969_854_463,
        r2: 457_737_750,
        root: 690_473_287,
        inv_root: 1_631_943_651,
        crt_inv: 664_359_263,
    },
    SmallPrime {
        prime: 2_141_786_113,
        p0i: 1_588_137_983,
        r2: 1_837_204_275,
        root: 2_031_397_019,
        inv_root: 1_967_667_817,
        crt_inv: 905_298_889,
    },
    SmallPrime {
        prime: 2_141_771_777,
        p0i: 1_231_607_807,
        r2: 1_585_138_177,
        root: 54_300_848,
        inv_root: 314_627_109,
        crt_inv: 927_112_984,
    },
    SmallPrime {
        prime: 2_141_759_489,
        p0i: 2_439_555_071,
        r2: 1_154_859_258,
        root: 1_383_763_879,
        inv_root: 1_971_680_935,
        crt_inv: 2_108_097_075,
    },
    SmallPrime {
        prime: 2_141_749_249,
        p0i: 1_068_007_423,
        r2: 2_080_935_967,
        root: 859_296_785,
        inv_root: 1_197_038_946,
        crt_inv: 1_880_678_306,
    },
    SmallPrime {
        prime: 2_141_685_761,
        p0i: 3_345_451_007,
        r2: 517_526_213,
        root: 1_550_564_945,
        inv_root: 1_632_439_809,
        crt_inv: 954_282_998,
    },
    SmallPrime {
        prime: 2_141_673_473,
        p0i: 2_439_469_055,
        r2: 21_649_850,
        root: 2_046_161_117,
        inv_root: 552_392_242,
        crt_inv: 103_443_123,
    },
    SmallPrime {
        prime: 2_141_669_377,
        p0i: 2_070_366_207,
        r2: 126_251_361,
        root: 1_742_664_644,
        inv_root: 1_482_481_206,
        crt_inv: 605_966_977,
    },
    SmallPrime {
        prime: 2_141_655_041,
        p0i: 2_661_748_735,
        r2: 484_235_305,
        root: 1_528_710_429,
        inv_root: 354_771_509,
        crt_inv: 593_774_164,
    },
    SmallPrime {
        prime: 2_141_587_457,
        p0i: 526_780_415,
        r2: 574_888_543,
        root: 955_760_611,
        inv_root: 687_141_330,
        crt_inv: 1_030_240_293,
    },
    SmallPrime {
        prime: 2_141_583_361,
        p0i: 3_748_001_791,
        r2: 1_371_847_173,
        root: 1_144_908_715,
        inv_root: 184_363_050,
        crt_inv: 1_463_331_359,
    },
    SmallPrime {
        prime: 2_141_575_169,
        p0i: 1_499_846_655,
        r2: 1_229_054_288,
        root: 1_538_452_901,
        inv_root: 324_225_902,
        crt_inv: 1_425_521_960,
    },
    SmallPrime {
        prime: 2_141_546_497,
        p0i: 1_164_273_663,
        r2: 1_768_171_221,
        root: 430_711_736,
        inv_root: 1_956_344_257,
        crt_inv: 358_993_721,
    },
    SmallPrime {
        prime: 2_141_515_777,
        p0i: 514_125_823,
        r2: 1_883_057_193,
        root: 1_188_334_395,
        inv_root: 254_771_003,
        crt_inv: 712_002_260,
    },
    SmallPrime {
        prime: 2_141_495_297,
        p0i: 463_773_695,
        r2: 1_894_308_447,
        root: 2_130_610_251,
        inv_root: 69_814_245,
        crt_inv: 2_121_489_732,
    },
    SmallPrime {
        prime: 2_141_483_009,
        p0i: 3_466_883_071,
        r2: 950_896_971,
        root: 1_258_381_554,
        inv_root: 825_951_706,
        crt_inv: 195_111_043,
    },
    SmallPrime {
        prime: 2_141_458_433,
        p0i: 4_272_164_863,
        r2: 566_843_170,
        root: 64_378_978,
        inv_root: 1_469_333_580,
        crt_inv: 1_466_451_638,
    },
    SmallPrime {
        prime: 2_141_360_129,
        p0i: 4_003_631_103,
        r2: 510_897_768,
        root: 2_054_940_459,
        inv_root: 1_603_364_306,
        crt_inv: 1_896_684_552,
    },
    SmallPrime {
        prime: 2_141_325_313,
        p0i: 1_600_260_095,
        r2: 309_414_728,
        root: 783_698_702,
        inv_root: 845_623_609,
        crt_inv: 2_118_606_683,
    },
    SmallPrime {
        prime: 2_141_317_121,
        p0i: 3_714_181_119,
        r2: 41_910_923,
        root: 1_219_136_678,
        inv_root: 1_953_984_968,
        crt_inv: 1_546_372_147,
    },
    SmallPrime {
        prime: 2_141_286_401,
        p0i: 1_856_073_727,
        r2: 1_171_249_093,
        root: 986_447_182,
        inv_root: 1_530_161_498,
        crt_inv: 1_359_644_991,
    },
    SmallPrime {
        prime: 2_141_267_969,
        p0i: 694_233_087,
        r2: 1_211_133_465,
        root: 844_862_374,
        inv_root: 1_144_145_329,
        crt_inv: 372_321_440,
    },
    SmallPrime {
        prime: 2_141_255_681,
        p0i: 2_405_496_831,
        r2: 1_328_934_139,
        root: 735_916_721,
        inv_root: 1_296_250_995,
        crt_inv: 1_612_100_237,
    },
    SmallPrime {
        prime: 2_141_243_393,
        p0i: 3_814_770_687,
        r2: 520_479_708,
        root: 525_351_865,
        inv_root: 2_026_115_355,
        crt_inv: 538_775_863,
    },
    SmallPrime {
        prime: 2_141_214_721,
        p0i: 1_633_703_935,
        r2: 504_183_101,
        root: 663_335_303,
        inv_root: 715_380_266,
        crt_inv: 34_424_233,
    },
    SmallPrime {
        prime: 2_141_212_673,
        p0i: 1_721_782_271,
        r2: 603_205_901,
        root: 1_433_302_473,
        inv_root: 1_227_056_696,
        crt_inv: 1_431_443_425,
    },
    SmallPrime {
        prime: 2_141_202_433,
        p0i: 2_036_344_831,
        r2: 1_604_585_501,
        root: 1_229_299_775,
        inv_root: 752_118_923,
        crt_inv: 1_881_364_338,
    },
    SmallPrime {
        prime: 2_141_175_809,
        p0i: 1_872_740_351,
        r2: 1_733_516_714,
        root: 1_807_146_636,
        inv_root: 363_795_364,
        crt_inv: 1_986_179_172,
    },
    SmallPrime {
        prime: 2_141_165_569,
        p0i: 1_432_328_191,
        r2: 1_490_189_496,
        root: 1_320_489_732,
        inv_root: 1_641_816_108,
        crt_inv: 578_038_958,
    },
    SmallPrime {
        prime: 2_141_073_409,
        p0i: 916_336_639,
        r2: 873_759_781,
        root: 1_556_749_288,
        inv_root: 651_084_845,
        crt_inv: 1_015_729_028,
    },
    SmallPrime {
        prime: 2_141_052_929,
        p0i: 4_221_427_711,
        r2: 979_186_233,
        root: 1_762_104_735,
        inv_root: 715_530_680,
        crt_inv: 622_504_930,
    },
    SmallPrime {
        prime: 2_141_040_641,
        p0i: 647_868_415,
        r2: 949_895_441,
        root: 2_025_808_022,
        inv_root: 160_106_133,
        crt_inv: 561_883_724,
    },
    SmallPrime {
        prime: 2_141_028_353,
        p0i: 1_067_286_527,
        r2: 2_135_838_697,
        root: 916_257_035,
        inv_root: 1_402_241_650,
        crt_inv: 750_070_220,
    },
    SmallPrime {
        prime: 2_141_011_969,
        p0i: 4_020_060_159,
        r2: 611_765_852,
        root: 1_170_281_544,
        inv_root: 1_552_266_705,
        crt_inv: 329_393_240,
    },
    SmallPrime {
        prime: 2_140_999_681,
        p0i: 3_734_835_199,
        r2: 351_284_530,
        root: 998_193_986,
        inv_root: 2_031_434_746,
        crt_inv: 1_932_350_134,
    },
    SmallPrime {
        prime: 2_140_997_633,
        p0i: 2_942_109_695,
        r2: 1_853_355_265,
        root: 1_185_563_841,
        inv_root: 237_281_087,
        crt_inv: 440_781_243,
    },
    SmallPrime {
        prime: 2_140_993_537,
        p0i: 1_331_492_863,
        r2: 676_775_069,
        root: 495_308_340,
        inv_root: 1_540_448_795,
        crt_inv: 750_732_506,
    },
    SmallPrime {
        prime: 2_140_942_337,
        p0i: 4_137_431_039,
        r2: 1_645_148_093,
        root: 2_102_068_815,
        inv_root: 2_126_166_725,
        crt_inv: 1_570_735_656,
    },
    SmallPrime {
        prime: 2_140_925_953,
        p0i: 4_271_632_383,
        r2: 759_158_315,
        root: 871_789_395,
        inv_root: 712_612_398,
        crt_inv: 1_673_104_634,
    },
    SmallPrime {
        prime: 2_140_917_761,
        p0i: 4_137_406_463,
        r2: 1_126_409_570,
        root: 487_401_697,
        inv_root: 790_501_062,
        crt_inv: 2_003_679_138,
    },
    SmallPrime {
        prime: 2_140_887_041,
        p0i: 3_512_424_447,
        r2: 356_555_373,
        root: 692_136_311,
        inv_root: 1_873_117_117,
        crt_inv: 2_056_578_551,
    },
    SmallPrime {
        prime: 2_140_837_889,
        p0i: 1_163_565_055,
        r2: 367_306_155,
        root: 549_695_576,
        inv_root: 1_539_499_132,
        crt_inv: 1_848_189_620,
    },
    SmallPrime {
        prime: 2_140_788_737,
        p0i: 2_572_802_047,
        r2: 558_045_408,
        root: 1_566_269_988,
        inv_root: 1_578_573_646,
        crt_inv: 1_949_949_243,
    },
    SmallPrime {
        prime: 2_140_766_209,
        p0i: 1_067_024_383,
        r2: 1_525_495_467,
        root: 488_941_581,
        inv_root: 1_332_090_451,
        crt_inv: 1_459_824_799,
    },
    SmallPrime {
        prime: 2_140_764_161,
        p0i: 3_612_964_863,
        r2: 453_729_911,
        root: 1_063_914_887,
        inv_root: 792_300_614,
        crt_inv: 2_072_819_909,
    },
    SmallPrime {
        prime: 2_140_696_577,
        p0i: 1_318_612_991,
        r2: 1_154_564_043,
        root: 1_249_648_119,
        inv_root: 1_281_812_338,
        crt_inv: 1_631_278_485,
    },
    SmallPrime {
        prime: 2_140_684_289,
        p0i: 1_872_248_831,
        r2: 2_118_938_259,
        root: 262_551_938,
        inv_root: 1_786_968_202,
        crt_inv: 55_549_365,
    },
    SmallPrime {
        prime: 2_140_653_569,
        p0i: 4_082_616_319,
        r2: 1_285_628_803,
        root: 80_889_460,
        inv_root: 220_865_202,
        crt_inv: 1_452_802_925,
    },
];

//! Arithmetic and fused radix-4 NTT over `Z_12289[X] / (X^n + 1)`.

use crate::cast;

/// Prime modulus `q = 12289`.
pub(crate) const MODULUS_U32: u32 = 12_289;

/// Prime modulus `q = 12289` as `u16`.
pub(crate) const MODULUS_U16: u16 = 12_289;

/// Half-modulus `(q - 1) / 2 = 6144` used to center coefficients in `[-q/2, q/2]`.
const HALF_MODULUS: u32 = (MODULUS_U32 - 1) >> 1;

/// Montgomery constant `-1 / q mod 2^32`.
const Q1I: u32 = 4_143_984_639;

/// Montgomery factor `2^64 mod q`.
const R2: u32 = 5_664;

/// Shift extracting the sign bit from a 32-bit word.
const SIGN_SHIFT_32: u32 = 31;

/// Shift extracting the borrow mask from a 16-bit difference in a 32-bit word.
const BORROW_SHIFT_16: u32 = 16;

/// Small-coefficient bias `128` mapping `[-127, 127]` into `[1, 255]`.
const SMALL_BIAS: u32 = 128;

/// Shift testing whether a biased small coefficient exceeded 8 bits.
const SMALL_SHIFT: u32 = 8;

/// Adds two internal-representation values in `[1, q]` modulo `q`.
#[inline]
pub(crate) const fn add(left: u32, right: u32) -> u32 {
    let diff = MODULUS_U32.wrapping_sub(left.wrapping_add(right));
    let reduced = diff.wrapping_add(MODULUS_U32 & (diff >> BORROW_SHIFT_16));
    MODULUS_U32.wrapping_sub(reduced)
}

/// Subtracts two internal-representation values in `[1, q]` modulo `q`.
#[inline]
pub(crate) const fn sub(left: u32, right: u32) -> u32 {
    let diff = right.wrapping_sub(left);
    let reduced = diff.wrapping_add(MODULUS_U32 & (diff >> BORROW_SHIFT_16));
    MODULUS_U32.wrapping_sub(reduced)
}

/// Divides an internal-representation value in `[1, q]` by 2 modulo `q`.
#[inline]
pub(crate) const fn half(value: u32) -> u32 {
    value.wrapping_add((value & 1).wrapping_neg() & MODULUS_U32) >> 1
}

/// Computes `product / 2^32 mod q` in `[1, q]`.
#[inline]
const fn mred(product: u32) -> u32 {
    let factor = product.wrapping_mul(Q1I);
    let scaled = (factor >> BORROW_SHIFT_16).wrapping_mul(MODULUS_U32);
    (scaled >> BORROW_SHIFT_16).wrapping_add(1)
}

/// Computes `left * right / 2^32 mod q` in `[1, q]`.
#[inline]
const fn mmul(left: u32, right: u32) -> u32 {
    mred(left.wrapping_mul(right))
}

/// Computes `numerator / denominator mod q` in internal representation `[1, q]`.
///
/// If `denominator == q` (zero), returns `q` (zero).
fn div(numerator: u32, denominator: u32) -> u32 {
    let mont = mmul(denominator, R2);
    let p2 = mmul(mont, mont);
    let p3 = mmul(p2, mont);
    let p5 = mmul(p3, p2);
    let p10 = mmul(p5, p5);
    let p20 = mmul(p10, p10);
    let p40 = mmul(p20, p20);
    let p80 = mmul(p40, p40);
    let p160 = mmul(p80, p80);
    let p163 = mmul(p160, p3);
    let p323 = mmul(p163, p160);
    let p646 = mmul(p323, p323);
    let p1292 = mmul(p646, p646);
    let p1455 = mmul(p1292, p163);
    let p2910 = mmul(p1455, p1455);
    let p5820 = mmul(p2910, p2910);
    let p6143 = mmul(p5820, p323);
    let p12286 = mmul(p6143, p6143);
    let inverse = mmul(p12286, mont);
    mmul(numerator, inverse)
}

/// Converts a single signed coefficient in `[-q/2, q/2]` to internal representation `[1, q]`.
#[inline]
pub(crate) fn signed_to_int(coeff: i16) -> u16 {
    let signed = i32::from(coeff).cast_unsigned();
    let ext = signed.wrapping_add((signed >> BORROW_SHIFT_16) & MODULUS_U32);
    let internal = ext.wrapping_add(MODULUS_U32 & (ext.wrapping_sub(1) >> BORROW_SHIFT_16));
    cast::truncate_u32_to_u16(internal)
}

/// Converts a single external coefficient in `[0, q - 1]` to internal representation `[1, q]`.
#[inline]
pub(crate) fn ext_to_int(coeff: u16) -> u16 {
    let value = u32::from(coeff);
    cast::truncate_u32_to_u16(
        value.wrapping_add(MODULUS_U32 & (value.wrapping_sub(1) >> BORROW_SHIFT_16)),
    )
}

/// Converts a single internal coefficient in `[1, q]` to external representation `[0, q - 1]`.
#[inline]
pub(crate) fn int_to_ext(coeff: u16) -> u16 {
    let diff = u32::from(coeff).wrapping_sub(MODULUS_U32);
    cast::truncate_u32_to_u16(diff.wrapping_add(MODULUS_U32 & (diff >> BORROW_SHIFT_16)))
}

/// Converts a polynomial from external representation `[0, q - 1]` to internal `[1, q]`.
pub(crate) fn poly_ext_to_int(poly: &mut [u16]) {
    for coeff in poly.iter_mut() {
        *coeff = ext_to_int(*coeff);
    }
}

/// Converts a polynomial from internal representation `[1, q]` to external `[0, q - 1]`.
pub(crate) fn poly_int_to_ext(poly: &mut [u16]) {
    for coeff in poly.iter_mut() {
        *coeff = int_to_ext(*coeff);
    }
}

/// Converts a small-coefficient polynomial `source` (`i8`) to internal representation in `target`.
pub(crate) fn poly_small_to_int(source: &[i8], target: &mut [u16]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &coeff) in target.iter_mut().zip(source) {
        let negated = i32::from(coeff).wrapping_neg().cast_unsigned();
        let reduced = negated.wrapping_add((negated >> BORROW_SHIFT_16) & MODULUS_U32);
        *slot = cast::truncate_u32_to_u16(MODULUS_U32.wrapping_sub(reduced));
    }
}

/// Converts an internal-representation polynomial into `[-127, 127]` small coefficients.
///
/// Returns `false` if any coefficient falls outside `[-127, 127]`.
pub(crate) fn poly_int_to_small(source: &[u16], target: &mut [i8]) -> bool {
    let mut overflow: u32 = 0;
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &coeff) in target.iter_mut().zip(source) {
        let biased = add(u32::from(coeff), SMALL_BIAS);
        overflow |= biased >> SMALL_SHIFT;
        *slot = cast::truncate_u32_to_i8(biased.wrapping_sub(SMALL_BIAS));
    }
    overflow == 0
}

/// Applies one radix-2 forward NTT butterfly to `(s0, s1)`.
#[inline]
fn forward_radix2_butterfly(s0: &mut u16, s1: &mut u16, root: u32) {
    let first = u32::from(*s0);
    let second = mmul(u32::from(*s1), root);
    *s0 = cast::truncate_u32_to_u16(add(first, second));
    *s1 = cast::truncate_u32_to_u16(sub(first, second));
}

/// Applies one radix-4 forward NTT butterfly to `(s0, s1, s2, s3)`.
#[inline]
fn forward_radix4_butterfly(
    s0: &mut u16,
    s1: &mut u16,
    s2: &mut u16,
    s3: &mut u16,
    root0: u32,
    root1: u32,
    root2: u32,
) {
    let v0 = u32::from(*s0);
    let v1 = u32::from(*s1);
    let t2 = mmul(u32::from(*s2), root0);
    let t3 = mmul(u32::from(*s3), root0);
    let b0 = add(v0, t2);
    let b2 = sub(v0, t2);
    let b1 = mmul(add(v1, t3), root1);
    let b3 = mmul(sub(v1, t3), root2);
    *s0 = cast::truncate_u32_to_u16(add(b0, b1));
    *s1 = cast::truncate_u32_to_u16(sub(b0, b1));
    *s2 = cast::truncate_u32_to_u16(add(b2, b3));
    *s3 = cast::truncate_u32_to_u16(sub(b2, b3));
}

/// Applies one radix-2 forward NTT layer at stride `half_span` and block count `blocks`.
fn forward_radix2_layer(poly: &mut [u16], blocks: usize, half_span: usize) {
    if half_span == 1 {
        let (pairs, _) = poly.as_chunks_mut::<2>();
        let Some(roots) = GM.get(blocks..blocks.wrapping_shl(1)) else { return };
        // reason: `pairs` and `roots` both have length `blocks`.
        for ([s0, s1], &root) in pairs.iter_mut().zip(roots) {
            forward_radix2_butterfly(s0, s1, u32::from(root));
        }
        return;
    }
    let span = half_span.wrapping_shl(1);
    for block in 0..blocks {
        let root = u32::from(GM.get(block.wrapping_add(blocks)).copied().unwrap_or(1));
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((left_half, right_half)) = slice.split_at_mut_checked(half_span) else { return };
        // reason: both halves have length `half_span`.
        for (left_slot, right_slot) in left_half.iter_mut().zip(right_half.iter_mut()) {
            forward_radix2_butterfly(left_slot, right_slot, root);
        }
    }
}

/// Applies two fused radix-2 forward NTT layers (one radix-4 pass) at `blocks` and `quarter_span`.
fn forward_radix4_layer(poly: &mut [u16], blocks: usize, quarter_span: usize) {
    let twice_blocks = blocks.wrapping_shl(1);
    if quarter_span == 1 {
        let (quads, _) = poly.as_chunks_mut::<4>();
        let Some(roots0) = GM.get(blocks..twice_blocks) else { return };
        let Some(roots12_slice) = GM.get(twice_blocks..twice_blocks.wrapping_shl(1)) else {
            return;
        };
        let (roots12, _) = roots12_slice.as_chunks::<2>();
        // reason: `quads`, `roots0`, and `roots12` all have length `blocks`.
        for (([s0, s1, s2, s3], &root0), &[root1, root2]) in
            quads.iter_mut().zip(roots0).zip(roots12)
        {
            forward_radix4_butterfly(
                s0,
                s1,
                s2,
                s3,
                u32::from(root0),
                u32::from(root1),
                u32::from(root2),
            );
        }
        return;
    }
    let span = quarter_span.wrapping_shl(2);
    for block in 0..blocks {
        let root0 = u32::from(GM.get(block.wrapping_add(blocks)).copied().unwrap_or(1));
        let root1 = u32::from(
            GM.get(twice_blocks.wrapping_add(block.wrapping_shl(1))).copied().unwrap_or(1),
        );
        let root2 = u32::from(
            GM.get(twice_blocks.wrapping_add(block.wrapping_shl(1)).wrapping_add(1))
                .copied()
                .unwrap_or(1),
        );
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((q0, rest)) = slice.split_at_mut_checked(quarter_span) else { return };
        let Some((q1, rest)) = rest.split_at_mut_checked(quarter_span) else { return };
        let Some((q2, q3)) = rest.split_at_mut_checked(quarter_span) else { return };
        // reason: all four quarters have length `quarter_span`.
        for ((s0, s1), (s2, s3)) in q0.iter_mut().zip(q1).zip(q2.iter_mut().zip(q3)) {
            forward_radix4_butterfly(s0, s1, s2, s3, root0, root1, root2);
        }
    }
}

/// Converts a polynomial of length `2^logn` from internal representation to NTT in place.
pub(crate) fn poly_int_to_ntt(logn: u32, poly: &mut [u16]) {
    if logn == 0 {
        return;
    }
    let mut layer: u32 = 0;
    let mut span = 1_usize.wrapping_shl(logn);
    // Bound: each pass advances `layer` by 2 until at most 1 layer remains.
    while layer.wrapping_add(2) <= logn {
        let blocks = 1_usize.wrapping_shl(layer);
        let quarter_span = span >> 2_u32;
        forward_radix4_layer(poly, blocks, quarter_span);
        span = quarter_span;
        layer = layer.wrapping_add(2);
    }
    if layer < logn {
        let blocks = 1_usize.wrapping_shl(layer);
        forward_radix2_layer(poly, blocks, span >> 1);
    }
}

/// Applies one radix-2 inverse NTT butterfly to `(s0, s1)`.
#[inline]
fn inverse_radix2_butterfly(s0: &mut u16, s1: &mut u16, root: u32) {
    let first = u32::from(*s0);
    let second = u32::from(*s1);
    *s0 = cast::truncate_u32_to_u16(half(add(first, second)));
    *s1 = cast::truncate_u32_to_u16(mmul(sub(first, second), root));
}

/// Applies one radix-4 inverse NTT butterfly to `(s0, s1, s2, s3)`.
#[inline]
fn inverse_radix4_butterfly(
    s0: &mut u16,
    s1: &mut u16,
    s2: &mut u16,
    s3: &mut u16,
    root0: u32,
    root1: u32,
    root2: u32,
) {
    let v0 = u32::from(*s0);
    let v1 = u32::from(*s1);
    let v2 = u32::from(*s2);
    let v3 = u32::from(*s3);
    let a0 = half(add(v0, v1));
    let a1 = mmul(sub(v0, v1), root1);
    let a2 = half(add(v2, v3));
    let a3 = mmul(sub(v2, v3), root2);
    *s0 = cast::truncate_u32_to_u16(half(add(a0, a2)));
    *s2 = cast::truncate_u32_to_u16(mmul(sub(a0, a2), root0));
    *s1 = cast::truncate_u32_to_u16(half(add(a1, a3)));
    *s3 = cast::truncate_u32_to_u16(mmul(sub(a1, a3), root0));
}

/// Applies one radix-2 inverse NTT layer at stride `half_span` and block count `blocks`.
fn inverse_radix2_layer(poly: &mut [u16], blocks: usize, half_span: usize) {
    if half_span == 1 {
        let (pairs, _) = poly.as_chunks_mut::<2>();
        let Some(roots) = IGM.get(blocks..blocks.wrapping_shl(1)) else { return };
        // reason: `pairs` and `roots` both have length `blocks`.
        for ([s0, s1], &root) in pairs.iter_mut().zip(roots) {
            inverse_radix2_butterfly(s0, s1, u32::from(root));
        }
        return;
    }
    let span = half_span.wrapping_shl(1);
    for block in 0..blocks {
        let root = u32::from(IGM.get(block.wrapping_add(blocks)).copied().unwrap_or(1));
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((left_half, right_half)) = slice.split_at_mut_checked(half_span) else { return };
        // reason: both halves have length `half_span`.
        for (left_slot, right_slot) in left_half.iter_mut().zip(right_half.iter_mut()) {
            inverse_radix2_butterfly(left_slot, right_slot, root);
        }
    }
}

/// Applies two fused radix-2 inverse NTT layers (one radix-4 pass).
fn inverse_radix4_layer(poly: &mut [u16], outer_blocks: usize, quarter_span: usize) {
    let inner_blocks = outer_blocks.wrapping_shl(1);
    if quarter_span == 1 {
        let (quads, _) = poly.as_chunks_mut::<4>();
        let Some(roots0) = IGM.get(outer_blocks..inner_blocks) else { return };
        let Some(roots12_slice) = IGM.get(inner_blocks..inner_blocks.wrapping_shl(1)) else {
            return;
        };
        let (roots12, _) = roots12_slice.as_chunks::<2>();
        // reason: `quads`, `roots0`, and `roots12` all have length `outer_blocks`.
        for (([s0, s1, s2, s3], &root0), &[root1, root2]) in
            quads.iter_mut().zip(roots0).zip(roots12)
        {
            inverse_radix4_butterfly(
                s0,
                s1,
                s2,
                s3,
                u32::from(root0),
                u32::from(root1),
                u32::from(root2),
            );
        }
        return;
    }
    let span = quarter_span.wrapping_shl(2);
    for block in 0..outer_blocks {
        let root1 = u32::from(
            IGM.get(inner_blocks.wrapping_add(block.wrapping_shl(1))).copied().unwrap_or(1),
        );
        let root2 = u32::from(
            IGM.get(inner_blocks.wrapping_add(block.wrapping_shl(1)).wrapping_add(1))
                .copied()
                .unwrap_or(1),
        );
        let root0 = u32::from(IGM.get(block.wrapping_add(outer_blocks)).copied().unwrap_or(1));
        let base = block.wrapping_mul(span);
        let Some(slice) = poly.get_mut(base..base.wrapping_add(span)) else { return };
        let Some((q0, rest)) = slice.split_at_mut_checked(quarter_span) else { return };
        let Some((q1, rest)) = rest.split_at_mut_checked(quarter_span) else { return };
        let Some((q2, q3)) = rest.split_at_mut_checked(quarter_span) else { return };
        // reason: all four quarters have length `quarter_span`.
        for ((s0, s1), (s2, s3)) in q0.iter_mut().zip(q1).zip(q2.iter_mut().zip(q3)) {
            inverse_radix4_butterfly(s0, s1, s2, s3, root0, root1, root2);
        }
    }
}

/// Converts a polynomial of length `2^logn` from NTT to internal representation in place.
pub(crate) fn poly_ntt_to_int(logn: u32, poly: &mut [u16]) {
    if logn == 0 {
        return;
    }
    let mut layer: u32 = 0;
    let mut quarter_span: usize = 1;
    // Bound: each pass advances `layer` by 2 until at most 1 layer remains.
    while layer.wrapping_add(2) <= logn {
        let outer_blocks = 1_usize.wrapping_shl(logn.wrapping_sub(2).wrapping_sub(layer));
        inverse_radix4_layer(poly, outer_blocks, quarter_span);
        quarter_span = quarter_span.wrapping_shl(2);
        layer = layer.wrapping_add(2);
    }
    if layer < logn {
        let blocks = 1_usize.wrapping_shl(logn.wrapping_sub(1).wrapping_sub(layer));
        inverse_radix2_layer(poly, blocks, quarter_span);
    }
}

/// Multiplies `left` by `right` pointwise in NTT representation.
pub(crate) fn poly_mul_ntt(left: &mut [u16], right: &[u16]) {
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &factor) in left.iter_mut().zip(right) {
        let prod = mmul(u32::from(*slot), u32::from(factor));
        *slot = cast::truncate_u32_to_u16(mmul(prod, R2));
    }
}

/// Divides `numerator` by `denominator` pointwise in NTT representation.
///
/// Returns `false` if any NTT coefficient of `denominator` is zero (represented by `q`).
pub(crate) fn poly_div_ntt(numerator: &mut [u16], denominator: &[u16]) -> bool {
    let mut mask = u32::MAX;
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &denom) in numerator.iter_mut().zip(denominator) {
        let denom_u32 = u32::from(denom);
        mask &= denom_u32.wrapping_sub(MODULUS_U32);
        *slot = cast::truncate_u32_to_u16(div(u32::from(*slot), denom_u32));
    }
    (mask >> BORROW_SHIFT_16) != 0
}

/// Checks whether a small-coefficient polynomial is invertible modulo `X^n + 1` and `q`.
pub(crate) fn poly_small_is_invertible(logn: u32, poly: &[i8], work: &mut [u16]) -> bool {
    poly_small_to_int(poly, work);
    poly_int_to_ntt(logn, work);
    let mut mask = u32::MAX;
    for &coeff in work.iter() {
        mask &= u32::from(coeff).wrapping_sub(MODULUS_U32);
    }
    (mask >> BORROW_SHIFT_16) != 0
}

/// Computes `quotient = numerator / denominator mod (X^n + 1, q)` in external `[0, q - 1]` form.
pub(crate) fn poly_div_small(
    logn: u32,
    denominator: &[i8],
    numerator: &[i8],
    quotient: &mut [u16],
    work: &mut [u16],
) {
    poly_small_to_int(denominator, work);
    poly_small_to_int(numerator, quotient);
    poly_int_to_ntt(logn, work);
    poly_int_to_ntt(logn, quotient);
    // reason: callers pass equal-degree slices of length `2^logn`.
    for (slot, &denom) in quotient.iter_mut().zip(work.iter()) {
        *slot = cast::truncate_u32_to_u16(div(u32::from(*slot), u32::from(denom)));
    }
    poly_ntt_to_int(logn, quotient);
    poly_int_to_ext(quotient);
}

/// Accumulates the centered squared norm of `point_ext - product_int (mod q)` with saturation.
///
/// `point_ext` is in `[0, q - 1]` and `product_int` is in `[1, q]`. Returns `u32::MAX` on
/// overflow above `2^31 - 1`.
#[inline]
pub(crate) fn centered_diff_sqnorm_step(
    point_ext: u16,
    product_int: u16,
    sum: u32,
    saturated: u32,
) -> (u32, u32) {
    let diff_int = sub(u32::from(ext_to_int(point_ext)), u32::from(product_int));
    let ext = u32::from(int_to_ext(cast::truncate_u32_to_u16(diff_int)));
    let high_mask = HALF_MODULUS.wrapping_sub(ext) >> BORROW_SHIFT_16;
    let centered = ext.wrapping_sub(high_mask & MODULUS_U32).cast_signed();
    let next_sum = sum.wrapping_add(centered.wrapping_mul(centered).cast_unsigned());
    (next_sum, saturated | next_sum)
}

/// Finalizes a saturated squared-norm accumulator.
#[inline]
pub(crate) const fn finalize_sqnorm(sum: u32, saturated: u32) -> u32 {
    sum | (saturated >> SIGN_SHIFT_32).wrapping_neg()
}

/// Forward NTT twiddle table `g^rev10(i) * 2^32 mod q` in internal representation `[1, q]`.
static GM: [u16; 1024] = [
    10952, 11183, 10651, 1669, 12036, 5517, 11593, 9397, 7900, 2739, 10901, 589, 971, 1704, 4857,
    5562, 6241, 10889, 7260, 3046, 3102, 8228, 519, 6606, 10000, 5956, 6332, 11479, 918, 6357,
    7237, 196, 8614, 3587, 11068, 11665, 3165, 1074, 8124, 3246, 9490, 10617, 946, 1812, 2862,
    6807, 6659, 7117, 8726, 9985, 10, 9788, 4473, 8204, 11528, 7220, 657, 11417, 10842, 1827, 2845,
    7372, 8118, 12120, 11262, 7386, 672, 1521, 734, 8135, 7848, 5913, 12199, 10220, 8447, 4800,
    6849, 8754, 12187, 3390, 10989, 5616, 4584, 3792, 618, 7653, 2623, 3907, 3775, 8270, 2759,
    11676, 1514, 9681, 182, 1180, 2453, 9557, 9954, 256, 6264, 1450, 11792, 10012, 203, 6988,
    12216, 9655, 5443, 11387, 9242, 8739, 8394, 9453, 311, 7013, 7618, 1991, 11971, 3340, 4457,
    7290, 7841, 3977, 8601, 10525, 4232, 8262, 9581, 11207, 11931, 1055, 6997, 11064, 208, 11882,
    5973, 1724, 10020, 954, 8750, 11356, 11685, 8508, 4350, 5786, 5458, 1491, 768, 7005, 4930,
    8196, 9583, 8249, 1639, 9141, 4387, 219, 11680, 3614, 12116, 10087, 5450, 1034, 4563, 10273,
    3081, 2420, 1684, 4031, 10170, 306, 2111, 11526, 270, 6207, 10670, 10435, 11721, 4420, 11376,
    10826, 3900, 7730, 4465, 7747, 3540, 11743, 10450, 4012, 964, 12057, 4262, 759, 3613, 2088,
    5007, 4914, 4011, 3318, 5112, 9376, 4397, 10007, 1767, 4164, 878, 4072, 106, 2983, 7529, 10732,
    9138, 2798, 5855, 4200, 6782, 9535, 588, 2867, 9859, 5582, 6867, 6710, 3222, 2794, 9738, 206,
    10417, 3663, 11025, 1528, 8132, 3703, 9062, 4601, 5436, 9451, 8397, 5016, 34, 11159, 9371,
    2283, 4786, 12259, 10689, 6912, 9827, 3754, 11782, 224, 5481, 4341, 10318, 2616, 8221, 7251,
    5761, 8047, 12181, 12264, 2763, 5760, 6141, 11321, 5722, 4283, 10712, 9762, 4502, 2180, 10873,
    5134, 11648, 1786, 4530, 9924, 853, 4180, 10729, 9197, 3043, 9466, 8115, 4268, 10521, 9604,
    4260, 3717, 1616, 6291, 7617, 3470, 4828, 11586, 10317, 4095, 9487, 2765, 5059, 1740, 6777,
    4641, 9748, 9994, 490, 341, 10264, 8748, 11867, 9688, 7615, 6428, 2831, 3500, 4226, 4847, 4534,
    4008, 11122, 5533, 8350, 795, 11388, 5367, 3593, 7090, 7879, 9220, 8366, 1709, 3798, 11120,
    7291, 6353, 10034, 4826, 3414, 1473, 5704, 6327, 5637, 7108, 640, 11982, 12, 6830, 452, 7387,
    8918, 8664, 9596, 1311, 8475, 255, 12000, 9605, 225, 11317, 9947, 10609, 8712, 6113, 8638,
    4958, 10454, 10385, 5769, 8504, 2950, 11834, 4612, 11536, 8996, 3903, 9480, 829, 3250, 10538,
    3623, 11876, 10744, 11590, 2487, 8427, 7036, 2539, 11050, 1420, 10192, 4635, 10030, 10742,
    11709, 9879, 10924, 3439, 7271, 11355, 4237, 867, 9373, 11614, 765, 11442, 8079, 8356, 2585,
    10953, 6577, 5505, 6050, 10731, 7026, 5040, 3812, 2703, 8981, 1510, 2385, 11817, 3501, 7979,
    8782, 895, 6770, 2705, 5127, 11769, 941, 9207, 6692, 7466, 9035, 7667, 4419, 2047, 6765, 10100,
    9872, 10933, 1414, 10113, 8201, 12253, 10369, 921, 12214, 324, 4991, 4000, 11852, 7295, 12204,
    2825, 4708, 4731, 6540, 11072, 560, 7412, 6155, 2904, 5194, 10988, 251, 9730, 5358, 1923, 4248,
    9176, 515, 233, 4234, 5304, 3820, 3160, 4680, 9276, 10410, 1727, 10180, 10094, 6584, 7441,
    11798, 1138, 5220, 9401, 1634, 4247, 8295, 8406, 5916, 4, 1666, 6075, 4486, 1266, 1023, 10819,
    7623, 6885, 2252, 11900, 12024, 10976, 10500, 3796, 1733, 5294, 2930, 4547, 823, 11683, 10518,
    1752, 7417, 4334, 6144, 6884, 2573, 4123, 6797, 11928, 9421, 2067, 6820, 2489, 1664, 9033,
    9425, 8440, 3633, 9375, 8555, 4825, 7457, 6619, 6426, 7632, 1503, 1372, 11142, 531, 3742, 7921,
    9866, 7518, 7712, 10433, 4985, 585, 6622, 395, 7745, 10782, 9746, 663, 11926, 8450, 70, 7071,
    6733, 8272, 6962, 1384, 4599, 6185, 2160, 500, 7626, 2448, 7670, 11106, 5100, 2546, 4704,
    10647, 5138, 7789, 5780, 4524, 11659, 10095, 9973, 9022, 11076, 12122, 11575, 11441, 3189,
    2445, 7510, 1966, 4326, 4415, 6072, 2771, 1847, 8734, 7024, 7998, 10598, 6322, 1274, 8260,
    4882, 5454, 8233, 1792, 6981, 10150, 8810, 8639, 1421, 12049, 11778, 6140, 1234, 5975, 3249,
    12017, 9602, 4726, 2177, 12224, 4170, 1648, 10063, 11091, 6621, 1874, 5731, 3261, 11051, 12230,
    5046, 8678, 5622, 4715, 9783, 7385, 12112, 3714, 1456, 9440, 4944, 12068, 8695, 6678, 12094,
    5758, 8061, 10400, 5872, 3635, 1339, 10437, 5376, 12168, 9932, 8216, 5636, 8587, 11473, 2542,
    6131, 1533, 8026, 720, 11078, 9164, 1283, 7238, 7363, 10466, 9278, 4651, 11788, 3639, 9745,
    2142, 2488, 6948, 1890, 6582, 956, 11600, 8313, 6362, 5898, 2048, 2722, 4954, 6677, 5073, 202,
    8467, 11705, 3506, 6748, 10665, 5256, 5313, 713, 2327, 10471, 9820, 3499, 10937, 11206, 4187,
    6201, 8604, 80, 4570, 6146, 3926, 742, 8592, 3547, 1390, 2521, 7297, 4118, 4822, 10607, 5300,
    4116, 7780, 7568, 2207, 11202, 10103, 10265, 7269, 6721, 1442, 11474, 1063, 3441, 10696, 7768,
    1343, 1989, 7629, 1185, 4712, 9623, 10534, 238, 4379, 4152, 3692, 8924, 12079, 1089, 11517,
    7344, 1700, 8740, 1568, 1500, 5809, 10781, 6023, 8391, 1601, 3460, 7173, 11533, 12114, 7052,
    3453, 6120, 5513, 3187, 5403, 1250, 6889, 6936, 2971, 2377, 11360, 7802, 213, 7132, 8023, 5971,
    4682, 1369, 2934, 9012, 4817, 7649, 5298, 12202, 5783, 5242, 1441, 11312, 7170, 4163, 12001,
    9218, 7368, 10774, 4087, 4964, 7066, 10835, 12180, 10572, 7909, 6791, 8513, 3430, 2387, 10403,
    12080, 9335, 6371, 4149, 8129, 7528, 12211, 5004, 9351, 7160, 3478, 4120, 1864, 9294, 5565,
    5982, 702, 573, 474, 5997, 3095, 9406, 11963, 2008, 4106, 1881, 7604, 8793, 9204, 11609, 10311,
    3061, 7422, 2592, 600, 4480, 10140, 84, 10943, 3164, 2553, 981, 11492, 5727, 9177, 10169, 1785,
    10266, 5790, 1575, 5485, 8184, 529, 11828, 5924, 11310, 10128, 11733, 11250, 3516, 10372, 8361,
    9104, 7706, 7018, 1527, 2743, 4915, 5803, 10461, 32, 783, 9398, 1474, 7396, 5120, 9833, 96,
    5484, 3616, 9940, 9899, 7867, 8765, 1460, 8229, 7708, 2734, 11784, 1741, 5751, 5081, 6069,
    4166, 7564, 5355, 6360, 7397, 9336, 5806, 2937, 9172, 1668, 5483, 1383, 26, 10702, 2106, 6632,
    1422, 10570, 4406, 8985, 12218, 6697, 29, 6265, 10523, 6646, 11311, 8649, 6587, 3004, 9977,
    3106, 1800, 4513, 6355, 2040, 10488, 9255, 7659, 2797, 9898, 9346, 8251, 12037, 11138, 6447,
    11764, 2268, 10359, 3422, 9230, 1909, 11694, 7486, 8378, 8539, 8913, 3770, 3920, 2728, 6218,
    8039, 11780, 3182, 1757, 6665, 639, 1172, 5158, 2787, 3605, 1631, 5060, 261, 2162, 9831, 8182,
    3487, 11425, 12089, 9815, 9213, 9221, 2931, 8852, 7966, 11962, 4362, 11438, 5151, 8909, 9686,
    4545, 28, 11662, 5658, 6824, 8862, 7161, 1999, 4205, 11328, 3475, 9566, 10434, 3098, 12055,
    1994, 12131, 191,
];

/// Inverse NTT twiddle table `(1/g)^rev10(i) * 2^31 mod q` in internal representation `[1, q]`.
static IGM: [u16; 1024] = [
    5476, 553, 5310, 819, 1446, 348, 3386, 6271, 9508, 3716, 11437, 5659, 5850, 694, 4775, 8339,
    12191, 2526, 2966, 11830, 405, 9123, 9311, 7289, 8986, 5885, 8175, 10738, 10766, 8659, 700,
    3024, 6229, 8230, 8603, 4722, 5231, 6868, 436, 5816, 8679, 6525, 8187, 3908, 7395, 12284, 1152,
    7926, 2586, 2815, 2741, 10858, 11383, 11816, 836, 7544, 10666, 8227, 11752, 4562, 312, 6755,
    4351, 7982, 8158, 10173, 882, 1844, 4156, 2224, 8644, 3916, 10619, 159, 5149, 8480, 2638, 5989,
    1418, 8092, 1775, 7668, 451, 3423, 1317, 6181, 8795, 6043, 7283, 6393, 11564, 9157, 12161,
    7312, 1366, 4918, 11699, 12198, 1304, 11532, 6451, 4765, 8154, 4257, 4191, 4833, 2318, 11980,
    10393, 9997, 9481, 650, 10594, 51, 7912, 2720, 9889, 1921, 7179, 45, 3188, 8365, 2077, 11922,
    5384, 11953, 8596, 6658, 10981, 7130, 3974, 3404, 12177, 6398, 10412, 1231, 8833, 800, 15,
    9896, 5003, 1459, 565, 12272, 9781, 1946, 1419, 9571, 3844, 7758, 4293, 8223, 11525, 632, 4313,
    936, 12186, 7420, 10892, 10678, 8934, 2711, 9498, 1215, 4711, 11995, 1377, 8898, 10189, 3217,
    10890, 7720, 6923, 2380, 4653, 12236, 10253, 11850, 10207, 5261, 1141, 3946, 7601, 9733, 10630,
    4139, 9832, 3641, 11245, 4338, 5765, 10158, 116, 11807, 10283, 7064, 273, 10519, 2271, 3912,
    8424, 10339, 6876, 6601, 10079, 284, 927, 6954, 3041, 12154, 6526, 5089, 12136, 7204, 4129,
    11447, 11079, 4604, 1008, 3863, 11772, 9564, 1101, 6231, 10482, 6449, 6035, 3951, 1574, 5325,
    2020, 1353, 8191, 9824, 2642, 11905, 5399, 9560, 9396, 10114, 8035, 302, 6611, 7914, 11812,
    7279, 11427, 3158, 6348, 12185, 6757, 2646, 5617, 179, 541, 1354, 9642, 5278, 10391, 7039,
    6801, 6277, 6339, 11163, 2702, 2333, 735, 5633, 11656, 10046, 3107, 11456, 12287, 9331, 8086,
    1997, 4021, 11472, 1444, 9679, 11720, 6390, 2424, 8997, 7242, 7199, 5281, 7084, 7651, 9949,
    10709, 10379, 9637, 10172, 6028, 5887, 7701, 10165, 5183, 9610, 7424, 6019, 6795, 9692, 10837,
    3067, 8583, 12009, 6753, 9019, 3779, 9935, 4732, 6187, 2497, 6363, 10289, 3649, 12127, 6182,
    5684, 960, 18, 2044, 1088, 11582, 678, 7353, 7239, 2762, 5121, 3935, 2311, 1627, 8556, 8943,
    1541, 5674, 260, 3581, 4792, 8904, 5697, 7898, 2155, 4394, 236, 4952, 11534, 1654, 4793, 10383,
    9769, 8776, 779, 9264, 3392, 2856, 668, 4852, 8111, 2105, 6568, 5762, 6482, 1458, 5711, 4026,
    467, 2509, 4425, 6827, 1205, 290, 6918, 7274, 3827, 7193, 11579, 6764, 4875, 8771, 1931, 4901,
    6494, 6917, 6351, 4333, 7020, 10664, 5730, 7549, 4193, 7791, 6521, 9983, 6372, 10814, 8037,
    3260, 952, 7062, 9810, 7970, 3088, 7933, 840, 1171, 486, 6032, 1342, 6289, 6017, 1907, 5489,
    7491, 7957, 7830, 2451, 12063, 8874, 12283, 6298, 11969, 8735, 3326, 2981, 9437, 5408, 10582,
    9876, 7272, 2968, 2499, 6729, 10390, 5290, 8106, 7679, 2205, 8744, 4348, 3461, 6595, 5747,
    8114, 3378, 6728, 10285, 10022, 3721, 10176, 10539, 4729, 9075, 2337, 7445, 211, 7915, 7157,
    5974, 12044, 7292, 7415, 3824, 2756, 11419, 3615, 4762, 1401, 4097, 986, 6496, 9875, 10554,
    2336, 2999, 11481, 4286, 10159, 7487, 884, 10155, 2087, 7556, 4623, 1546, 780, 10199, 5718,
    7327, 10024, 11396, 6465, 9722, 708, 11199, 10038, 7408, 6933, 4003, 9428, 484, 3074, 9409,
    4763, 6157, 54, 2121, 3264, 2519, 2034, 6049, 79, 11292, 117, 10740, 7072, 7506, 4407, 6625,
    4042, 5145, 2564, 7858, 8877, 9460, 6458, 12275, 3872, 7446, 1690, 3569, 6570, 10108, 6308,
    8306, 7863, 4679, 1534, 1538, 1237, 100, 432, 4401, 8198, 1229, 11208, 6014, 9759, 5329, 4342,
    4751, 9710, 11703, 5825, 2812, 5266, 10698, 6399, 2125, 9180, 10925, 10329, 10404, 1688, 1875,
    8100, 8546, 6442, 5190, 7674, 10578, 965, 11155, 6407, 2921, 6720, 126, 2019, 7616, 7340, 4746,
    2315, 1517, 7045, 11269, 2967, 3888, 11389, 10736, 1156, 10787, 2851, 1820, 489, 8966, 883,
    3012, 6130, 2796, 6180, 1652, 10086, 7004, 11578, 8973, 11236, 6938, 12276, 5453, 3403, 11455,
    7703, 4676, 9386, 7621, 2446, 9109, 3467, 8507, 10206, 3110, 3604, 3269, 5274, 6397, 10922,
    8435, 2030, 11559, 1762, 2211, 1195, 7319, 10481, 9547, 12241, 1228, 9729, 8591, 11552, 7590,
    5753, 12273, 914, 3243, 3687, 4773, 5381, 8780, 8436, 7737, 1964, 7103, 10531, 6664, 278, 7225,
    6634, 9327, 6375, 5880, 8197, 3402, 5357, 9394, 7156, 5252, 1060, 1556, 3281, 6543, 5654, 4868,
    10707, 673, 12247, 7219, 10049, 11989, 10993, 8578, 4614, 989, 340, 7687, 1748, 8487, 5204,
    10236, 11285, 163, 7586, 4597, 3146, 12052, 5858, 11938, 9298, 3362, 7642, 11357, 10229, 10550,
    8709, 1469, 9787, 39, 8525, 2080, 4070, 2959, 1477, 6249, 943, 4951, 10574, 1888, 2749, 2190,
    7003, 6199, 727, 8756, 9807, 4101, 6902, 8605, 7680, 144, 4063, 8704, 6633, 5424, 9668, 3253,
    6188, 9640, 2320, 3736, 7783, 10822, 5460, 9948, 3159, 2133, 8723, 6038, 8388, 6609, 4956,
    4659, 8821, 2700, 11664, 3443, 4551, 3388, 9229, 4418, 8763, 6232, 378, 2558, 10559, 5344,
    1949, 3133, 754, 3240, 11539, 11505, 7919, 11439, 8617, 386, 5600, 105, 7827, 10443, 10213,
    3955, 12170, 7022, 1333, 9933, 5552, 2330, 5150, 5473, 8405, 6941, 4424, 5613, 6552, 11568,
    2784, 2510, 1012, 1093, 6688, 5041, 8505, 8399, 10231, 9639, 841, 9878, 10230, 2496, 4884,
    11594, 4371, 7993, 11918, 10326, 9216, 10004, 12249, 7987, 3044, 4051, 6686, 676, 4395, 7379,
    909, 4981, 5788, 3488, 9661, 812, 8915, 10536, 292, 1911, 12188, 3608, 2806, 9812, 10928,
    11265, 9340, 9108, 1988, 6489, 11811, 8998, 11344, 8815, 11045, 11218, 1272, 4325, 6395, 3819,
    7650, 7056, 2463, 8670, 5503, 7707, 6750, 11929, 8276, 5378, 3079, 11018, 408, 1851, 9471,
    8181, 7323, 6205, 9601, 926, 5475, 4327, 9353, 7089, 2114, 9410, 6242, 8950, 1797, 6255, 9817,
    7569, 11561, 10432, 6233, 2452, 1253, 3787, 9478, 7950, 9766, 6174, 619, 4514, 3279, 11352,
    2834, 599, 1113, 11465, 10204, 6177, 5056, 9926, 7488, 136, 4520, 3157, 11672, 9219, 6400, 120,
    5434, 1825, 7884, 7214, 2654, 11393, 2028, 9562, 9848, 8159, 11652, 9128, 6990, 8290, 8777,
    7922, 5221, 4759, 9253, 3937, 10126, 11306, 8534, 4922, 4550, 424, 357, 6228, 6751, 7778, 1158,
    1097, 315, 10027, 9399, 2250, 9720, 821, 9937, 11016, 9739, 6736, 8454, 11065, 8476, 12039,
    11209, 3052, 3845, 11597, 8808, 8153, 2778, 2609, 12254, 8064, 6326, 5813, 7416, 6898, 2272,
    5947, 8978, 5852, 3652, 928, 8433, 8530, 7356, 2184, 10418, 5879, 6718, 11603, 5393, 8473,
    9076, 2835, 2416, 3732, 1867, 1457, 4328, 8069, 1432, 1628, 11457, 4900, 8879, 5111, 1434,
    6325, 2746, 4083, 4858, 8847, 9217, 10122, 2436, 11413, 7030, 303, 5733, 3871, 10824,
];

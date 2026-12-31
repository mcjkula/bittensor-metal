//! ML-DSA-44 parameter-specific arithmetic (`gamma2 = (q - 1) / 88`), 3-bit `eta = 2` packing,
//! 18-bit `gamma1 = 2^17` `z` packing, 6-bit `w1` packing, and 84-byte hint validation.

use crate::mldsa::field;
use crate::mldsa::poly::Poly;

/// Matrix row dimension `k` of ML-DSA-44.
pub(crate) const K: usize = 4;

/// Matrix column dimension `l` of ML-DSA-44.
pub(crate) const RANK_L: usize = 4;

/// Secret coefficient bound `eta` of ML-DSA-44.
pub(crate) const ETA: i32 = 2;

/// Challenge Hamming weight `tau` of ML-DSA-44.
pub(crate) const TAU: usize = 39;

/// Rejection bound offset `beta = tau * eta = 78` of ML-DSA-44.
pub(crate) const BETA: i32 = 78;

/// Masking range `gamma1 = 2^17` of ML-DSA-44.
pub(crate) const GAMMA1: i32 = 1 << 17;

/// Low-order rounding range `gamma2 = (q - 1) / 88 = 95_232` of ML-DSA-44.
pub(crate) const GAMMA2: i32 = (field::MODULUS - 1) / 88;

/// `2 * gamma2 = 190_464`.
const TWO_GAMMA2: i32 = 2 * GAMMA2;

/// Maximum high-bits value `m - 1 = 43` for `gamma2 = (q - 1) / 88`.
const MAX_HIGH_BITS: i32 = 43;

/// Maximum hint weight `omega` of ML-DSA-44.
pub(crate) const OMEGA: usize = 80;

/// Bytes of the commitment hash `c_tilde` (`lambda / 4 = 128 / 4 = 32`).
pub(crate) const C_TILDE_BYTES: usize = 32;

/// Bytes of one 3-bit packed `s1` or `s2` polynomial (`eta = 2`: `256 * 3 / 8 = 96`).
pub(crate) const ETA_POLY_BYTES: usize = 96;

/// Bytes of one 18-bit packed `z` or `y` polynomial (`gamma1 = 2^17`: `256 * 18 / 8 = 576`).
pub(crate) const Z_POLY_BYTES: usize = 576;

/// Bytes of one 6-bit packed `w1` polynomial (`m = 44`: `256 * 6 / 8 = 192`).
pub(crate) const W1_POLY_BYTES: usize = 192;

/// Bytes of the packed hint vector `h` (`omega + k = 84`).
pub(crate) const HINT_BYTES: usize = OMEGA + K;

/// Bytes holding four 18-bit `z` or `y` coefficients (`4 * 18 = 72` bits = 9 bytes).
pub(crate) const Z_QUAD_BYTES: usize = 9;

/// Coefficients packed per 9-byte `z` or `y` quad.
pub(crate) const Z_QUAD_LEN: usize = 4;

/// Bytes holding eight 3-bit `eta = 2` symbols (`8 * 3 = 24` bits = 3 bytes).
pub(crate) const ETA_PACK_BYTES: usize = 3;

/// Symbols packed per 3-byte `eta = 2` group (`8` bytes).
pub(crate) const ETA_GROUP_BYTES: usize = 8;

/// Minimum canonical encoded `z` value `BETA + 1 = 79`.
const Z_MIN_VALID: u32 = 79;

/// Count of canonical encoded `z` values `2 * (GAMMA1 - BETA) - 1 = 261_987`.
const Z_VALID_SPAN: u32 = 261_987;

/// Bit mask for an 18-bit `z` or `y` coefficient.
const MASK_18: u32 = 0x0003_FFFF;

/// Low-bit rounding offset for ML-DSA-44 [`decompose`].
const DECOMPOSE_ROUND_LOW: i32 = 127;

/// First shift of ML-DSA-44 [`decompose`].
const DECOMPOSE_SHIFT_LOW: u32 = 7;

/// Barrett-style reciprocal multiplier for `gamma2 = (q - 1) / 88`.
const DECOMPOSE_MULTIPLIER: i32 = 11_275;

/// Second rounding offset for ML-DSA-44 [`decompose`].
const DECOMPOSE_ROUND_HIGH: i32 = 1 << 23;

/// Second shift of ML-DSA-44 [`decompose`].
const DECOMPOSE_SHIFT_HIGH: u32 = 24;

/// Maximum valid 3-bit encoded `eta = 2` value (`2 * eta = 4`).
const MAX_ETA2_SYMBOL: i32 = 4;

const _: () = assert!(
    Z_MIN_VALID == BETA.cast_unsigned() + 1
        && Z_VALID_SPAN == 2 * (GAMMA1 - BETA).cast_unsigned() - 1
        && GAMMA2 == 95_232,
    "ML-DSA-44 bounds match FIPS 204 Table 1"
);

/// Extracts the low byte of a `u32`.
pub(crate) const fn low_byte(value: u32) -> u8 {
    let [byte, ..] = value.to_le_bytes();
    byte
}

/// FIPS 204 Algorithm 36 (`Decompose`) for ML-DSA-44 (`gamma2 = (q - 1) / 88`): division-free,
/// constant-time decomposition of `value` into `(r1, r0)` with `r1` in `[0, 43]` and
/// `r0` in `[-gamma2, gamma2]` satisfying `value == r1 * 2 * gamma2 + r0 (mod q)`.
pub(crate) const fn decompose(value: i32) -> (i32, i32) {
    let canonical = field::freeze(value);
    // reason: `canonical <= 8_380_416`, so `low_shifted <= 65_472` and
    // `low_shifted * 11_275 + 2^23 <= 746_585_408 < 2^30`.
    let low_shifted = canonical.wrapping_add(DECOMPOSE_ROUND_LOW) >> DECOMPOSE_SHIFT_LOW;
    let high_raw =
        low_shifted.wrapping_mul(DECOMPOSE_MULTIPLIER).wrapping_add(DECOMPOSE_ROUND_HIGH)
            >> DECOMPOSE_SHIFT_HIGH;
    // reason: `high_raw` lies in `[0, 44]`; when `high_raw == 44`, `43 - 44 < 0` clears it to `0`.
    let wrap_mask = MAX_HIGH_BITS.wrapping_sub(high_raw) >> field::SIGN_SHIFT;
    let high = high_raw ^ (wrap_mask & high_raw);
    let remainder = canonical.wrapping_sub(high.wrapping_mul(TWO_GAMMA2));
    let low = remainder.wrapping_sub(
        ((field::HALF_Q.wrapping_sub(remainder)) >> field::SIGN_SHIFT) & field::MODULUS,
    );
    (high, low)
}

/// FIPS 204 Algorithm 37 (`HighBits`) for ML-DSA-44.
pub(crate) const fn high_bits(value: i32) -> i32 {
    let (high, _) = decompose(value);
    high
}

/// FIPS 204 Algorithm 38 (`LowBits`) for ML-DSA-44.
pub(crate) const fn low_bits(value: i32) -> i32 {
    let (_, low) = decompose(value);
    low
}

/// Returns `1` iff `HighBits(left) != HighBits(right)` for ML-DSA-44, without branches.
pub(crate) const fn high_bits_differ(left: i32, right: i32) -> u8 {
    let diff = high_bits(left) ^ high_bits(right);
    let nonzero = (diff | diff.wrapping_neg()).cast_unsigned() >> field::SIGN_SHIFT;
    let [bit, ..] = nonzero.to_le_bytes();
    bit
}

/// FIPS 204 Algorithm 40 (`UseHint`) for ML-DSA-44 (`m = 44`).
pub(crate) const fn use_hint(hint: u8, value: i32) -> i32 {
    let (high, low) = decompose(value);
    if hint == 0 {
        return high;
    }
    if low > 0 {
        if high == MAX_HIGH_BITS { 0 } else { high.wrapping_add(1) }
    } else if high == 0 {
        MAX_HIGH_BITS
    } else {
        high.wrapping_sub(1)
    }
}

/// Returns a nonzero mask iff any coefficient of `poly` has `|LowBits(c)| >= bound`, scanning
/// every coefficient without branches.
pub(crate) fn low_bits_exceeds_norm_mask(poly: &Poly, bound: i32) -> u32 {
    let mut rejected: u32 = 0;
    for &coeff in poly.coefficients() {
        rejected |= field::centered_exceeds_norm_mask(low_bits(coeff), bound);
    }
    rejected
}

/// Unpacks 3 bytes into eight 3-bit symbols (`0..=7`).
const fn unpack_eta2_oct(bytes: [u8; ETA_PACK_BYTES]) -> [u8; ETA_GROUP_BYTES] {
    let [b0, b1, b2] = bytes;
    [
        b0 & 7_u8,
        (b0 >> 3_u32) & 7_u8,
        ((b0 >> 6_u32) | (b1 << 2_u32)) & 7_u8,
        (b1 >> 1_u32) & 7_u8,
        (b1 >> 4_u32) & 7_u8,
        ((b1 >> 7_u32) | (b2 << 1_u32)) & 7_u8,
        (b2 >> 2_u32) & 7_u8,
        (b2 >> 5_u32) & 7_u8,
    ]
}

/// Packs eight 3-bit symbols (`0..=4`) into 3 bytes.
pub(crate) const fn pack_eta2_oct(values: [u8; ETA_GROUP_BYTES]) -> [u8; ETA_PACK_BYTES] {
    let [v0, v1, v2, v3, v4, v5, v6, v7] = values;
    [
        v0 | (v1 << 3_u32) | (v2 << 6_u32),
        (v2 >> 2_u32) | (v3 << 1_u32) | (v4 << 4_u32) | (v5 << 7_u32),
        (v5 >> 1_u32) | (v6 << 2_u32) | (v7 << 5_u32),
    ]
}

/// Returns whether every 3-bit packed symbol in `bytes` (length multiple of 3) is at most `4`,
/// scanning without secret-dependent branches.
pub(crate) fn validate_eta_bytes(bytes: &[u8]) -> bool {
    let (chunks, remainder) = bytes.as_chunks::<3>();
    if !remainder.is_empty() {
        return false;
    }
    let mut invalid: i32 = 0;
    for &chunk in chunks {
        for symbol in unpack_eta2_oct(chunk) {
            invalid |= MAX_ETA2_SYMBOL.wrapping_sub(i32::from(symbol)) >> field::SIGN_SHIFT;
        }
    }
    bittensor_timing::is_zero_u32(invalid.cast_unsigned())
}

/// Unpacks 96 validated `eta = 2` bytes into `output` (`[-2, 2]`).
pub(crate) fn unpack_eta(input: &[u8; ETA_POLY_BYTES], output: &mut Poly) {
    let (groups, _) = output.coefficients_mut().as_chunks_mut::<8>();
    let (chunks, _) = input.as_chunks::<3>();
    // reason: 32 three-byte chunks unpack into 32 groups of 8 coefficients.
    for (group, &chunk) in groups.iter_mut().zip(chunks) {
        let [v0, v1, v2, v3, v4, v5, v6, v7] = unpack_eta2_oct(chunk);
        *group = [
            ETA.wrapping_sub(i32::from(v0)),
            ETA.wrapping_sub(i32::from(v1)),
            ETA.wrapping_sub(i32::from(v2)),
            ETA.wrapping_sub(i32::from(v3)),
            ETA.wrapping_sub(i32::from(v4)),
            ETA.wrapping_sub(i32::from(v5)),
            ETA.wrapping_sub(i32::from(v6)),
            ETA.wrapping_sub(i32::from(v7)),
        ];
    }
}

/// Packs four 18-bit `z` coefficients into 9 bytes (`GAMMA1 - c`).
pub(crate) const fn z_quad(coeffs: [i32; Z_QUAD_LEN]) -> [u8; Z_QUAD_BYTES] {
    let [c0, c1, c2, c3] = coeffs;
    let v0 = GAMMA1.wrapping_sub(c0).cast_unsigned();
    let v1 = GAMMA1.wrapping_sub(c1).cast_unsigned();
    let v2 = GAMMA1.wrapping_sub(c2).cast_unsigned();
    let v3 = GAMMA1.wrapping_sub(c3).cast_unsigned();
    [
        low_byte(v0),
        low_byte(v0 >> 8_u32),
        low_byte(((v0 >> 16_u32) & 0x03) | (v1 << 2_u32)),
        low_byte(v1 >> 6_u32),
        low_byte(((v1 >> 14_u32) & 0x0F) | (v2 << 4_u32)),
        low_byte(v2 >> 4_u32),
        low_byte(((v2 >> 12_u32) & 0x3F) | (v3 << 6_u32)),
        low_byte(v3 >> 2_u32),
        low_byte(v3 >> 10_u32),
    ]
}

/// Unpacks 9 bytes into four raw 18-bit encoded `z` integers in `[0, 2^18 - 1]`.
const fn unpack_z_raw_quad(chunk: [u8; Z_QUAD_BYTES]) -> [u32; Z_QUAD_LEN] {
    let [b0, b1, b2, b3, b4, b5, b6, b7, b8] = chunk;
    let v0 = u32::from_le_bytes([b0, b1, b2, 0]) & MASK_18;
    let v1 = (u32::from_le_bytes([b2, b3, b4, 0]) >> 2_u32) & MASK_18;
    let v2 = (u32::from_le_bytes([b4, b5, b6, 0]) >> 4_u32) & MASK_18;
    let v3 = (u32::from_le_bytes([b6, b7, b8, 0]) >> 6_u32) & MASK_18;
    [v0, v1, v2, v3]
}

/// Unpacks 576 bytes into a 256-coefficient `z` polynomial while checking `|z| < GAMMA1 - BETA`.
// reason: barrier keeping the 576-byte unpacking loop out of line across 4 verify columns.
#[inline(never)]
pub(crate) fn unpack_z_checked(input: &[u8; Z_POLY_BYTES], output: &mut Poly) -> bool {
    let (quads, _) = output.coefficients_mut().as_chunks_mut::<4>();
    let (chunks, _) = input.as_chunks::<Z_QUAD_BYTES>();
    // reason: 64 nine-byte chunks unpack into 64 quads of 4 coefficients.
    for (quad, &chunk) in quads.iter_mut().zip(chunks) {
        let [v0, v1, v2, v3] = unpack_z_raw_quad(chunk);
        let low_invalid = v0.wrapping_sub(Z_MIN_VALID) >= Z_VALID_SPAN
            || v1.wrapping_sub(Z_MIN_VALID) >= Z_VALID_SPAN;
        let high_invalid = v2.wrapping_sub(Z_MIN_VALID) >= Z_VALID_SPAN
            || v3.wrapping_sub(Z_MIN_VALID) >= Z_VALID_SPAN;
        if low_invalid || high_invalid {
            return false;
        }
        *quad = [
            GAMMA1.wrapping_sub(v0.cast_signed()),
            GAMMA1.wrapping_sub(v1.cast_signed()),
            GAMMA1.wrapping_sub(v2.cast_signed()),
            GAMMA1.wrapping_sub(v3.cast_signed()),
        ];
    }
    true
}

/// Applies `HighBits` to `poly` and packs the 256 6-bit results (`[0, 43]`) into 192 bytes.
pub(crate) fn w1_from_high_bits(poly: &Poly, output: &mut [u8; W1_POLY_BYTES]) {
    let (quads, _) = poly.coefficients().as_chunks::<4>();
    let (chunks, _) = output.as_chunks_mut::<3>();
    // reason: 64 quads of four 6-bit coefficients pack into 64 three-byte chunks (192 bytes).
    for (slot, &[c0, c1, c2, c3]) in chunks.iter_mut().zip(quads) {
        let h0 = high_bits(c0).cast_unsigned();
        let h1 = high_bits(c1).cast_unsigned();
        let h2 = high_bits(c2).cast_unsigned();
        let h3 = high_bits(c3).cast_unsigned();
        *slot = [
            low_byte(h0 | (h1 << 6_u32)),
            low_byte((h1 >> 2_u32) | (h2 << 4_u32)),
            low_byte((h2 >> 4_u32) | (h3 << 2_u32)),
        ];
    }
}

/// Patches the packed 6-bit `w1` output for `row` (`0..4`) at the sparse hint positions from a
/// validated 84-byte hint encoding.
pub(crate) fn apply_row_hints(
    poly: &Poly,
    encoded: &[u8; HINT_BYTES],
    row: usize,
    output: &mut [u8; W1_POLY_BYTES],
) {
    let Some((positions, ends)) = encoded.split_first_chunk::<OMEGA>() else { return };
    let start = match row.checked_sub(1) {
        Some(previous) => ends.get(previous).copied().map(usize::from).unwrap_or(0),
        None => 0,
    };
    let end = ends.get(row).copied().map(usize::from).unwrap_or(0);
    let Some(row_positions) = positions.get(start..end) else { return };
    let (chunks, _) = output.as_chunks_mut::<3>();
    for &position in row_positions {
        let coeff_index = usize::from(position);
        let Some(&coeff) = poly.coefficients().get(coeff_index) else { continue };
        let value = low_byte(use_hint(1, coeff).cast_unsigned());
        let Some(slot) = chunks.get_mut(coeff_index >> 2_u32) else { continue };
        match coeff_index & 3 {
            0 => slot[0] = (slot[0] & 0xC0) | value,
            1 => {
                slot[0] = (slot[0] & 0x3F) | (value << 6_u32);
                slot[1] = (slot[1] & 0xF0) | (value >> 2_u32);
            }
            2 => {
                slot[1] = (slot[1] & 0x0F) | (value << 4_u32);
                slot[2] = (slot[2] & 0xFC) | (value >> 4_u32);
            }
            _ => slot[2] = (slot[2] & 0x03) | (value << 2_u32),
        }
    }
}

/// Validates an 84-byte packed ML-DSA-44 hint vector `h` against FIPS 204 Algorithm 21.
pub(crate) fn validate_hints(encoded: &[u8; HINT_BYTES]) -> bool {
    let Some((positions, ends)) = encoded.split_first_chunk::<OMEGA>() else { return false };
    let mut start: usize = 0;
    for &end_byte in ends {
        let end = usize::from(end_byte);
        if end < start || end > OMEGA {
            return false;
        }
        let Some(row_positions) = positions.get(start..end) else { return false };
        for &[previous, next] in row_positions.array_windows::<2>() {
            if previous >= next {
                return false;
            }
        }
        start = end;
    }
    let Some(trailing) = positions.get(start..) else { return false };
    for &byte in trailing {
        if byte != 0 {
            return false;
        }
    }
    true
}

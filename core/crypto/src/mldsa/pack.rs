//! Exact FIPS 204 ML-DSA-65 bit packing and unpacking for `t1`, `t0`, `s1`/`s2`, `w1`, `z`/`y`,
//! and hints `h`.

use crate::mldsa::field;
use crate::mldsa::poly::Poly;

/// Offset `2^(d - 1) = 4096` for 13-bit `t0` packing.
const T0_BIAS: i32 = 4_096;

/// Maximum valid nibble value `2 * eta = 8` for `eta = 4`.
const MAX_ETA_NIBBLE: u8 = 8;

/// Bit mask for a 4-bit symbol.
const MASK_4: u32 = 0x0F;

/// Bit mask for a 10-bit `t1` coefficient.
const MASK_10: u32 = 0x03FF;

/// Bit mask for a 13-bit `t0` coefficient.
const MASK_13: u32 = 0x1FFF;

/// Bit mask for a 20-bit `z` or `y` coefficient.
const MASK_20: u32 = 0x000F_FFFF;

/// Coefficients per 5-byte `t1` group (`4 * 10 = 40` bits).
pub(crate) const T1_GROUP_COEFFS: usize = 4;

/// Bytes holding four 10-bit `t1` coefficients.
pub(crate) const T1_GROUP_BYTES: usize = 5;

/// Bytes holding eight 10-bit `t1` coefficients (two 5-byte groups).
const T1_DOUBLE_GROUP_BYTES: usize = 2 * T1_GROUP_BYTES;

/// Coefficients per 13-byte `t0` group (`8 * 13 = 104` bits).
pub(crate) const T0_GROUP_COEFFS: usize = 8;

/// Bytes holding eight 13-bit `t0` coefficients.
pub(crate) const T0_GROUP_BYTES: usize = 13;

/// Bytes holding two 20-bit `z` or `y` coefficients.
pub(crate) const Z_PAIR_BYTES: usize = 5;

/// Minimum canonical encoded `z` value `GAMMA1 - (GAMMA1 - BETA - 1) = BETA + 1 = 197`.
const Z_MIN_VALID: u32 = 197;

/// Count of canonical encoded `z` values `2 * (GAMMA1 - BETA) - 1 = 1_048_183`.
const Z_VALID_SPAN: u32 = 1_048_183;

const _: () = assert!(
    Z_MIN_VALID == field::BETA.cast_unsigned() + 1
        && Z_VALID_SPAN == 2 * (field::GAMMA1 - field::BETA).cast_unsigned() - 1,
    "canonical z encoded bounds match |z| < GAMMA1 - BETA"
);

/// Extracts the low byte of a `u32`.
const fn low_byte(value: u32) -> u8 {
    let [byte, ..] = value.to_le_bytes();
    byte
}

/// Packs four 10-bit `t1` coefficients (`[0, 1023]`) into 5 bytes.
pub(crate) const fn t1_quad(coeffs: [i32; T1_GROUP_COEFFS]) -> [u8; T1_GROUP_BYTES] {
    let [c0, c1, c2, c3] = coeffs;
    let [u0, u1, u2, u3] =
        [c0.cast_unsigned(), c1.cast_unsigned(), c2.cast_unsigned(), c3.cast_unsigned()];
    [
        low_byte(u0),
        low_byte((u0 >> 8_u32) | (u1 << 2_u32)),
        low_byte((u1 >> 6_u32) | (u2 << 4_u32)),
        low_byte((u2 >> 4_u32) | (u3 << 6_u32)),
        low_byte(u3 >> 2_u32),
    ]
}

/// Packs eight 13-bit `t0` coefficients (`[-4095, 4096]`) into 13 bytes.
pub(crate) const fn t0_oct(coeffs: &[i32; T0_GROUP_COEFFS]) -> [u8; T0_GROUP_BYTES] {
    let &[c0, c1, c2, c3, c4, c5, c6, c7] = coeffs;
    // reason: each `t0` coefficient is in `[-4095, 4096]`, so `4096 - c` is in `[0, 8191]`.
    let v0 = T0_BIAS.wrapping_sub(c0).cast_unsigned();
    let v1 = T0_BIAS.wrapping_sub(c1).cast_unsigned();
    let v2 = T0_BIAS.wrapping_sub(c2).cast_unsigned();
    let v3 = T0_BIAS.wrapping_sub(c3).cast_unsigned();
    let v4 = T0_BIAS.wrapping_sub(c4).cast_unsigned();
    let v5 = T0_BIAS.wrapping_sub(c5).cast_unsigned();
    let v6 = T0_BIAS.wrapping_sub(c6).cast_unsigned();
    let v7 = T0_BIAS.wrapping_sub(c7).cast_unsigned();
    [
        low_byte(v0),
        low_byte((v0 >> 8_u32) | (v1 << 5_u32)),
        low_byte(v1 >> 3_u32),
        low_byte((v1 >> 11_u32) | (v2 << 2_u32)),
        low_byte((v2 >> 6_u32) | (v3 << 7_u32)),
        low_byte(v3 >> 1_u32),
        low_byte((v3 >> 9_u32) | (v4 << 4_u32)),
        low_byte(v4 >> 4_u32),
        low_byte((v4 >> 12_u32) | (v5 << 1_u32)),
        low_byte((v5 >> 7_u32) | (v6 << 6_u32)),
        low_byte(v6 >> 2_u32),
        low_byte((v6 >> 10_u32) | (v7 << 3_u32)),
        low_byte(v7 >> 5_u32),
    ]
}

/// Applies `freeze` + `Power2Round` and packs `t1` (320 bytes) and `t0` (416 bytes) in one
/// 8-coefficient pass over `poly`, eliminating a scratch polynomial in keygen.
// reason: barrier keeping the 8-coefficient Power2Round and packing loop out of line across 6
// keygen rows.
#[inline(never)]
pub(crate) fn power2round_and_pack_t1_t0(
    poly: &Poly,
    output_t1: &mut [u8; field::T1_POLY_BYTES],
    output_t0: &mut [u8; field::T0_POLY_BYTES],
) {
    let (groups, _) = poly.coefficients().as_chunks::<8>();
    let (t1_chunks, _) = output_t1.as_chunks_mut::<T1_DOUBLE_GROUP_BYTES>();
    let (t0_chunks, _) = output_t0.as_chunks_mut::<T0_GROUP_BYTES>();
    // reason: 32 groups of 8 coefficients pack into 32 ten-byte `t1` chunks and 32 thirteen-byte
    // `t0` chunks.
    for ((&[c0, c1, c2, c3, c4, c5, c6, c7], t1_slot), t0_slot) in
        groups.iter().zip(t1_chunks).zip(t0_chunks)
    {
        let (h0, l0) = field::power2round(field::freeze(c0));
        let (h1, l1) = field::power2round(field::freeze(c1));
        let (h2, l2) = field::power2round(field::freeze(c2));
        let (h3, l3) = field::power2round(field::freeze(c3));
        let (h4, l4) = field::power2round(field::freeze(c4));
        let (h5, l5) = field::power2round(field::freeze(c5));
        let (h6, l6) = field::power2round(field::freeze(c6));
        let (h7, l7) = field::power2round(field::freeze(c7));
        let [a0, a1, a2, a3, a4] = t1_quad([h0, h1, h2, h3]);
        let [b0, b1, b2, b3, b4] = t1_quad([h4, h5, h6, h7]);
        *t1_slot = [a0, a1, a2, a3, a4, b0, b1, b2, b3, b4];
        *t0_slot = t0_oct(&[l0, l1, l2, l3, l4, l5, l6, l7]);
    }
}

/// Unpacks 320 bytes of `t1` directly into `t1 * 2^d` (shifted left by `D = 13` bits) for
/// verification without a separate shift pass.
// reason: barrier keeping the 320-byte unpacking loop out of line on 32-bit targets.
#[inline(never)]
pub(crate) fn unpack_t1_shifted(input: &[u8; field::T1_POLY_BYTES], output: &mut Poly) {
    let (groups, _) = output.coefficients_mut().as_chunks_mut::<T1_GROUP_COEFFS>();
    let (chunks, _) = input.as_chunks::<T1_GROUP_BYTES>();
    // reason: 64 five-byte chunks unpack into 64 groups of 4 coefficients.
    for (group, &[b0, b1, b2, b3, b4]) in groups.iter_mut().zip(chunks) {
        let word = u32::from_le_bytes([b0, b1, b2, b3]);
        let c0 = word & MASK_10;
        let c1 = (word >> 10_u32) & MASK_10;
        let c2 = (word >> 20_u32) & MASK_10;
        let c3 = ((word >> 30_u32) | (u32::from(b4) << 2_u32)) & MASK_10;
        *group = [
            (c0 << field::DROPPED_BITS).cast_signed(),
            (c1 << field::DROPPED_BITS).cast_signed(),
            (c2 << field::DROPPED_BITS).cast_signed(),
            (c3 << field::DROPPED_BITS).cast_signed(),
        ];
    }
}

/// Unpacks 416 bytes of `t0` (13 bits/coeff) into `output` with coefficients in `[-4095, 4096]`.
// reason: barrier keeping the 416-byte unpacking loop out of line across 6 signing rows.
#[inline(never)]
pub(crate) fn unpack_t0(input: &[u8; field::T0_POLY_BYTES], output: &mut Poly) {
    let (groups, _) = output.coefficients_mut().as_chunks_mut::<T0_GROUP_COEFFS>();
    let (chunks, _) = input.as_chunks::<T0_GROUP_BYTES>();
    // reason: 32 thirteen-byte chunks unpack into 32 groups of 8 coefficients.
    for (group, &[b0, b1, b2, b3, b4, b5, b6, b7, b8, b9, b10, b11, b12]) in
        groups.iter_mut().zip(chunks)
    {
        let [b0, b1, b2, b3, b4, b5, b6] = [
            u32::from(b0),
            u32::from(b1),
            u32::from(b2),
            u32::from(b3),
            u32::from(b4),
            u32::from(b5),
            u32::from(b6),
        ];
        let [b7, b8, b9, b10, b11, b12] = [
            u32::from(b7),
            u32::from(b8),
            u32::from(b9),
            u32::from(b10),
            u32::from(b11),
            u32::from(b12),
        ];
        let v0 = (b0 | (b1 << 8_u32)) & MASK_13;
        let v1 = ((b1 >> 5_u32) | (b2 << 3_u32) | (b3 << 11_u32)) & MASK_13;
        let v2 = ((b3 >> 2_u32) | (b4 << 6_u32)) & MASK_13;
        let v3 = ((b4 >> 7_u32) | (b5 << 1_u32) | (b6 << 9_u32)) & MASK_13;
        let v4 = ((b6 >> 4_u32) | (b7 << 4_u32) | (b8 << 12_u32)) & MASK_13;
        let v5 = ((b8 >> 1_u32) | (b9 << 7_u32)) & MASK_13;
        let v6 = ((b9 >> 6_u32) | (b10 << 2_u32) | (b11 << 10_u32)) & MASK_13;
        let v7 = ((b11 >> 3_u32) | (b12 << 5_u32)) & MASK_13;
        // reason: each `v` is in `[0, 8191]`, so `4096 - v` is in `[-4095, 4096]`.
        *group = [
            T0_BIAS.wrapping_sub(v0.cast_signed()),
            T0_BIAS.wrapping_sub(v1.cast_signed()),
            T0_BIAS.wrapping_sub(v2.cast_signed()),
            T0_BIAS.wrapping_sub(v3.cast_signed()),
            T0_BIAS.wrapping_sub(v4.cast_signed()),
            T0_BIAS.wrapping_sub(v5.cast_signed()),
            T0_BIAS.wrapping_sub(v6.cast_signed()),
            T0_BIAS.wrapping_sub(v7.cast_signed()),
        ];
    }
}

/// Returns whether every nibble in `bytes` is at most `2 * eta = 8`, scanning the entire slice
/// without secret-dependent branches.
pub(crate) fn validate_eta_bytes(bytes: &[u8]) -> bool {
    let limit = i32::from(MAX_ETA_NIBBLE);
    let mut invalid: i32 = 0;
    for &byte in bytes {
        let low = i32::from(byte & 0x0F);
        let high = i32::from(byte >> 4_u32);
        // reason: `8 - nibble < 0` iff `nibble > 8`, setting the sign bit to 1.
        invalid |= limit.wrapping_sub(low) >> 31_u32;
        invalid |= limit.wrapping_sub(high) >> 31_u32;
    }
    bittensor_timing::is_zero_u32(invalid.cast_unsigned())
}

/// Unpacks 128 validated `eta = 4` bytes into `output` (`[-4, 4]`).
pub(crate) fn unpack_eta(input: &[u8; field::ETA_POLY_BYTES], output: &mut Poly) {
    let (pairs, _) = output.coefficients_mut().as_chunks_mut::<2>();
    // reason: 128 input bytes unpack into 128 pairs of coefficients.
    for ([first, second], &byte) in pairs.iter_mut().zip(input) {
        let low = i32::from(byte & 0x0F);
        let high = i32::from(byte >> 4_u32);
        // reason: validated nibbles lie in `[0, 8]`, so `4 - nibble` lies in `[-4, 4]`.
        *first = field::ETA.wrapping_sub(low);
        *second = field::ETA.wrapping_sub(high);
    }
}

/// Applies `HighBits` to `poly` and packs the 256 4-bit results (`[0, 15]`) into 128 bytes.
pub(crate) fn w1_from_high_bits(poly: &Poly, output: &mut [u8; field::W1_POLY_BYTES]) {
    let (pairs, _) = poly.coefficients().as_chunks::<2>();
    // reason: 128 pairs of coefficients pack into 128 bytes.
    for (slot, &[first, second]) in output.iter_mut().zip(pairs) {
        let low = field::high_bits(first).cast_unsigned();
        let high = field::high_bits(second).cast_unsigned();
        *slot = low_byte(low | (high << 4_u32));
    }
}

/// Patches the packed 4-bit `w1` output for `row` (`0..K`) at only the sparse hint positions from
/// a previously validated 61-byte ML-DSA-65 hint encoding.
pub(crate) fn apply_row_hints(
    poly: &Poly,
    encoded: &[u8; field::HINT_BYTES],
    row: usize,
    output: &mut [u8; field::W1_POLY_BYTES],
) {
    apply_row_hints_slice(poly, encoded, field::OMEGA, row, output);
}

/// Patches the packed 4-bit `w1` output (`gamma2 = (q - 1) / 32`) for `row` at the sparse hint
/// positions from a validated `omega + k`-byte hint slice.
pub(crate) fn apply_row_hints_slice(
    poly: &Poly,
    encoded: &[u8],
    omega: usize,
    row: usize,
    output: &mut [u8; field::W1_POLY_BYTES],
) {
    let Some((positions, ends)) = encoded.split_at_checked(omega) else { return };
    let start = match row.checked_sub(1) {
        Some(previous) => ends.get(previous).copied().map(usize::from).unwrap_or(0),
        None => 0,
    };
    let end = ends.get(row).copied().map(usize::from).unwrap_or(0);
    let Some(row_positions) = positions.get(start..end) else { return };
    for &position in row_positions {
        let coeff_index = usize::from(position);
        let Some(&coeff) = poly.coefficients().get(coeff_index) else { continue };
        let [nibble, ..] = field::use_hint(1, coeff).cast_unsigned().to_le_bytes();
        let Some(slot) = output.get_mut(coeff_index >> 1_u32) else { continue };
        if (coeff_index & 1) == 0 {
            *slot = (*slot & 0xF0) | nibble;
        } else {
            *slot = (*slot & 0x0F) | (nibble << 4_u32);
        }
    }
}

/// Packs two `z` coefficients into 5 bytes (20 bits each, encoded as `GAMMA1 - c`).
pub(crate) const fn z_pair(first: i32, second: i32) -> [u8; Z_PAIR_BYTES] {
    // reason: canonical `z` lies in `[-GAMMA1 + 1, GAMMA1]` so `GAMMA1 - c` is 20-bit; masking
    // `(v0 >> 16)` keeps rejected signing iterations from bleeding into `v1`'s nibble.
    let v0 = field::GAMMA1.wrapping_sub(first).cast_unsigned();
    let v1 = field::GAMMA1.wrapping_sub(second).cast_unsigned();
    [
        low_byte(v0),
        low_byte(v0 >> 8_u32),
        low_byte(((v0 >> 16_u32) & MASK_4) | (v1 << 4_u32)),
        low_byte(v1 >> 4_u32),
        low_byte(v1 >> 12_u32),
    ]
}

/// Unpacks 5 bytes into two raw 20-bit encoded `z` integers in `[0, 2^20 - 1]`.
pub(crate) const fn unpack_z_raw_pair(chunk: [u8; Z_PAIR_BYTES]) -> [u32; 2] {
    let [b0, b1, b2, b3, b4] = chunk;
    let v0 = u32::from_le_bytes([b0, b1, b2, b3]) & MASK_20;
    let v1 = u32::from_le_bytes([b2, b3, b4, 0]) >> 4_u32;
    [v0, v1]
}

/// Unpacks 640 bytes into a 256-coefficient `z` polynomial while checking `|z| < GAMMA1 - BETA`
/// for ML-DSA-65. Returns `false` if any coefficient is out of range.
pub(crate) fn unpack_z_checked(input: &[u8; field::Z_POLY_BYTES], output: &mut Poly) -> bool {
    unpack_z_checked_with(input, Z_MIN_VALID, Z_VALID_SPAN, output)
}

/// Unpacks 640 bytes (`gamma1 = 2^19`, 20 bits per coefficient) into `output` while enforcing
/// `min_valid <= v < min_valid + valid_span` on each encoded integer.
// reason: barrier keeping the 640-byte unpacking loop out of line across verify columns.
#[inline(never)]
pub(crate) fn unpack_z_checked_with(
    input: &[u8; field::Z_POLY_BYTES],
    min_valid: u32,
    valid_span: u32,
    output: &mut Poly,
) -> bool {
    let (pairs, _) = output.coefficients_mut().as_chunks_mut::<2>();
    let (chunks, _) = input.as_chunks::<Z_PAIR_BYTES>();
    // reason: 128 five-byte chunks unpack into 128 pairs of coefficients.
    for (pair, &chunk) in pairs.iter_mut().zip(chunks) {
        let [v0, v1] = unpack_z_raw_pair(chunk);
        // reason: `|GAMMA1 - v| < GAMMA1 - BETA` iff `BETA + 1 <= v <= 2 * GAMMA1 - BETA - 1`.
        if v0.wrapping_sub(min_valid) >= valid_span || v1.wrapping_sub(min_valid) >= valid_span {
            return false;
        }
        // reason: `v0` and `v1` are in `[0, 2^20 - 1]`, so `GAMMA1 - v` fits `i32`.
        *pair = [
            field::GAMMA1.wrapping_sub(v0.cast_signed()),
            field::GAMMA1.wrapping_sub(v1.cast_signed()),
        ];
    }
    true
}

/// Validates a 61-byte packed ML-DSA-65 hint vector `h` against FIPS 204 Algorithm 21.
pub(crate) fn validate_hints(encoded: &[u8; field::HINT_BYTES]) -> bool {
    validate_hints_slice(encoded, field::OMEGA, field::K)
}

/// Validates an `(omega + rows)`-byte packed hint vector `h` against FIPS 204 Algorithm 21
/// (`HintBitUnpack`): cumulative ends are monotonic and `<= omega`, indices within each
/// polynomial are strictly increasing, and every unused trailing byte before `omega` is zero.
pub(crate) fn validate_hints_slice(encoded: &[u8], omega: usize, rows: usize) -> bool {
    if encoded.len() != omega.saturating_add(rows) {
        return false;
    }
    let Some((positions, ends)) = encoded.split_at_checked(omega) else { return false };
    let mut start: usize = 0;
    for &end_byte in ends {
        let end = usize::from(end_byte);
        if end < start || end > omega {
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

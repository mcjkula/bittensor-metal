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

/// Bytes holding two 20-bit `z` or `y` coefficients.
pub(crate) const Z_PAIR_BYTES: usize = 5;

/// Bytes per 32-byte row hint bitset (256 bits).
pub(crate) const ROW_HINT_BITS_BYTES: usize = field::N / 8;

/// Extracts the low byte of a `u32`.
const fn low_byte(value: u32) -> u8 {
    let [byte, ..] = value.to_le_bytes();
    byte
}

/// Packs a 256-coefficient `t1` polynomial (10 bits/coeff, values in `[0, 1023]`) into 320 bytes.
// reason: barrier keeping the 320-byte packing loop out of line across keygen call sites.
#[inline(never)]
pub(crate) fn t1(poly: &Poly, output: &mut [u8; field::T1_POLY_BYTES]) {
    let (groups, _) = poly.coefficients().as_chunks::<4>();
    let (chunks, _) = output.as_chunks_mut::<Z_PAIR_BYTES>();
    // reason: 64 groups of 4 coefficients pack into 64 five-byte chunks (320 bytes).
    for (chunk, &[c0, c1, c2, c3]) in chunks.iter_mut().zip(groups) {
        let [u0, u1, u2, u3] =
            [c0.cast_unsigned(), c1.cast_unsigned(), c2.cast_unsigned(), c3.cast_unsigned()];
        *chunk = [
            low_byte(u0),
            low_byte((u0 >> 8_u32) | (u1 << 2_u32)),
            low_byte((u1 >> 6_u32) | (u2 << 4_u32)),
            low_byte((u2 >> 4_u32) | (u3 << 6_u32)),
            low_byte(u3 >> 2_u32),
        ];
    }
}

/// Unpacks 320 bytes of `t1` directly into `t1 * 2^d` (shifted left by `D = 13` bits) for
/// verification without a separate shift pass.
// reason: barrier keeping the 320-byte unpacking loop out of line on Cortex-M33.
#[inline(never)]
pub(crate) fn unpack_t1_shifted(input: &[u8; field::T1_POLY_BYTES], output: &mut Poly) {
    let (groups, _) = output.coefficients_mut().as_chunks_mut::<4>();
    let (chunks, _) = input.as_chunks::<Z_PAIR_BYTES>();
    // reason: 64 five-byte chunks unpack into 64 groups of 4 coefficients.
    for (group, &[b0, b1, b2, b3, b4]) in groups.iter_mut().zip(chunks) {
        let [b0, b1, b2, b3, b4] =
            [u32::from(b0), u32::from(b1), u32::from(b2), u32::from(b3), u32::from(b4)];
        let c0 = (b0 | (b1 << 8_u32)) & MASK_10;
        let c1 = ((b1 >> 2_u32) | (b2 << 6_u32)) & MASK_10;
        let c2 = ((b2 >> 4_u32) | (b3 << 4_u32)) & MASK_10;
        let c3 = ((b3 >> 6_u32) | (b4 << 2_u32)) & MASK_10;
        *group = [
            (c0 << field::DROPPED_BITS).cast_signed(),
            (c1 << field::DROPPED_BITS).cast_signed(),
            (c2 << field::DROPPED_BITS).cast_signed(),
            (c3 << field::DROPPED_BITS).cast_signed(),
        ];
    }
}

/// Packs a 256-coefficient `t0` polynomial (`[-4095, 4096]`, 13 bits/coeff) into 416 bytes.
// reason: barrier keeping the 416-byte packing loop out of line across keygen rows.
#[inline(never)]
pub(crate) fn t0(poly: &Poly, output: &mut [u8; field::T0_POLY_BYTES]) {
    let (groups, _) = poly.coefficients().as_chunks::<8>();
    let (chunks, _) = output.as_chunks_mut::<13>();
    // reason: 32 groups of 8 coefficients pack into 32 thirteen-byte chunks (416 bytes).
    for (chunk, &[c0, c1, c2, c3, c4, c5, c6, c7]) in chunks.iter_mut().zip(groups) {
        // reason: each `t0` coefficient is in `[-4095, 4096]`, so `4096 - c` is in `[0, 8191]`.
        let v0 = T0_BIAS.wrapping_sub(c0).cast_unsigned();
        let v1 = T0_BIAS.wrapping_sub(c1).cast_unsigned();
        let v2 = T0_BIAS.wrapping_sub(c2).cast_unsigned();
        let v3 = T0_BIAS.wrapping_sub(c3).cast_unsigned();
        let v4 = T0_BIAS.wrapping_sub(c4).cast_unsigned();
        let v5 = T0_BIAS.wrapping_sub(c5).cast_unsigned();
        let v6 = T0_BIAS.wrapping_sub(c6).cast_unsigned();
        let v7 = T0_BIAS.wrapping_sub(c7).cast_unsigned();
        *chunk = [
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
        ];
    }
}

/// Unpacks 416 bytes of `t0` (13 bits/coeff) into `output` with coefficients in `[-4095, 4096]`.
// reason: barrier keeping the 416-byte unpacking loop out of line across signing rows.
#[inline(never)]
pub(crate) fn unpack_t0(input: &[u8; field::T0_POLY_BYTES], output: &mut Poly) {
    let (groups, _) = output.coefficients_mut().as_chunks_mut::<8>();
    let (chunks, _) = input.as_chunks::<13>();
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

/// Packs a 256-coefficient `s1` or `s2` polynomial (`[-4, 4]`, 4 bits/coeff) into 128 bytes.
pub(crate) fn eta(poly: &Poly, output: &mut [u8; field::ETA_POLY_BYTES]) {
    let (pairs, _) = poly.coefficients().as_chunks::<2>();
    // reason: 128 pairs of coefficients pack into 128 bytes.
    for (slot, &[first, second]) in output.iter_mut().zip(pairs) {
        // reason: each coefficient is in `[-4, 4]`, so `4 - c` is in `[0, 8]`.
        let low = field::ETA.wrapping_sub(first).cast_unsigned();
        let high = field::ETA.wrapping_sub(second).cast_unsigned();
        *slot = low_byte(low | (high << 4_u32));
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
    invalid == 0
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

/// Applies `UseHint` to `poly` using `hint_bits` (32-byte bitset) and packs the 256 4-bit `w1'`
/// coefficients into 128 bytes.
pub(crate) fn w1_from_use_hint(
    poly: &Poly,
    hint_bits: &[u8; ROW_HINT_BITS_BYTES],
    output: &mut [u8; field::W1_POLY_BYTES],
) {
    let (coeff_groups, _) = poly.coefficients().as_chunks::<8>();
    let (out_groups, _) = output.as_chunks_mut::<4>();
    // reason: 32 hint bytes match 32 groups of 8 coefficients and 32 groups of 4 packed output bytes.
    for ((out_four, coeffs), &bits) in out_groups.iter_mut().zip(coeff_groups).zip(hint_bits) {
        let (pairs, _) = coeffs.as_chunks::<2>();
        let mut mask = bits;
        // reason: 4 output bytes match 4 coefficient pairs inside one 8-coefficient group.
        for (slot, &[first, second]) in out_four.iter_mut().zip(pairs) {
            let low = field::use_hint(mask & 1, first).cast_unsigned();
            let high = field::use_hint((mask >> 1_u32) & 1, second).cast_unsigned();
            *slot = low_byte(low | (high << 4_u32));
            mask >>= 2_u32;
        }
    }
}

/// Packs a 256-coefficient `z` polynomial (`[-GAMMA1 + 1, GAMMA1]`, 20 bits/coeff) into 640 bytes.
// reason: barrier keeping the 640-byte packing loop out of line across signing columns.
#[inline(never)]
pub(crate) fn z_poly(poly: &Poly, output: &mut [u8; field::Z_POLY_BYTES]) {
    let (pairs, _) = poly.coefficients().as_chunks::<2>();
    let (chunks, _) = output.as_chunks_mut::<Z_PAIR_BYTES>();
    // reason: 128 pairs of coefficients pack into 128 five-byte chunks (640 bytes).
    for (chunk, &[first, second]) in chunks.iter_mut().zip(pairs) {
        // reason: `first` and `second` are in `[-GAMMA1 + 1, GAMMA1]`, so `GAMMA1 - c` is 20-bit.
        let v0 = field::GAMMA1.wrapping_sub(first).cast_unsigned();
        let v1 = field::GAMMA1.wrapping_sub(second).cast_unsigned();
        *chunk = [
            low_byte(v0),
            low_byte(v0 >> 8_u32),
            low_byte((v0 >> 16_u32) | (v1 << 4_u32)),
            low_byte(v1 >> 4_u32),
            low_byte(v1 >> 12_u32),
        ];
    }
}

/// Unpacks 5 bytes into two 20-bit coefficients in `[-GAMMA1 + 1, GAMMA1]`.
pub(crate) fn unpack_z_pair(chunk: [u8; Z_PAIR_BYTES]) -> [i32; 2] {
    let [b0, b1, b2, b3, b4] = chunk;
    let [b0, b1, b2, b3, b4] =
        [u32::from(b0), u32::from(b1), u32::from(b2), u32::from(b3), u32::from(b4)];
    let v0 = (b0 | (b1 << 8_u32) | ((b2 & MASK_4) << 16_u32)) & MASK_20;
    let v1 = ((b2 >> 4_u32) | (b3 << 4_u32) | (b4 << 12_u32)) & MASK_20;
    // reason: `v0` and `v1` are in `[0, 2^20 - 1]`, so `GAMMA1 - v` is in `[-GAMMA1 + 1, GAMMA1]`.
    [field::GAMMA1.wrapping_sub(v0.cast_signed()), field::GAMMA1.wrapping_sub(v1.cast_signed())]
}

/// Unpacks 640 bytes into a 256-coefficient `z` polynomial (`[-GAMMA1 + 1, GAMMA1]`).
// reason: barrier keeping the 640-byte unpacking loop out of line across verify columns.
#[inline(never)]
pub(crate) fn unpack_z(input: &[u8; field::Z_POLY_BYTES], output: &mut Poly) {
    let (pairs, _) = output.coefficients_mut().as_chunks_mut::<2>();
    let (chunks, _) = input.as_chunks::<Z_PAIR_BYTES>();
    // reason: 128 five-byte chunks unpack into 128 pairs of coefficients.
    for (pair, &chunk) in pairs.iter_mut().zip(chunks) {
        *pair = unpack_z_pair(chunk);
    }
}

/// Validates a 61-byte packed hint vector `h` against FIPS 204 Algorithm 21 (`HintBitUnpack`):
/// cumulative ends are monotonic and `<= omega`, indices within each polynomial are strictly
/// increasing, and every unused trailing byte before `omega` is zero.
pub(crate) fn validate_hints(encoded: &[u8; field::HINT_BYTES]) -> bool {
    let Some((positions, ends)) = encoded.split_first_chunk::<{ field::OMEGA }>() else {
        return false;
    };
    let mut start: usize = 0;
    for &end_byte in ends {
        let end = usize::from(end_byte);
        if end < start || end > field::OMEGA {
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

/// Populates a 32-byte (256-bit) hint bitset for `row` (`0..K`) from a previously validated
/// 61-byte hint encoding.
pub(crate) fn fill_row_hints(
    encoded: &[u8; field::HINT_BYTES],
    row: usize,
    output_bits: &mut [u8; ROW_HINT_BITS_BYTES],
) {
    output_bits.fill(0);
    let Some((positions, ends)) = encoded.split_first_chunk::<{ field::OMEGA }>() else { return };
    let start = match row.checked_sub(1) {
        Some(previous) => ends.get(previous).copied().map(usize::from).unwrap_or(0),
        None => 0,
    };
    let end = ends.get(row).copied().map(usize::from).unwrap_or(0);
    let Some(row_positions) = positions.get(start..end) else { return };
    for &position in row_positions {
        let byte_index = usize::from(position >> 3_u32);
        let bit_mask = 1_u8.wrapping_shl(u32::from(position & 7));
        if let Some(slot) = output_bits.get_mut(byte_index) {
            *slot |= bit_mask;
        }
    }
}

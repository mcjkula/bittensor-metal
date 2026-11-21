//! Wire encodings for Falcon public keys, secret keys, and Golomb-Rice signatures.

use crate::falcon::mq;

/// Mask for one 14-bit public-key coefficient.
const MODQ_MASK: u32 = 0x3FFF;

/// Bits per packed `modq` coefficient.
const MODQ_BITS: u32 = 14;

/// Shift for the second-highest 14-bit coefficient in a 4-coefficient group (`2 * 14`).
const MODQ_SHIFT_2: u32 = 28;

/// Shift for the highest 14-bit coefficient in a 4-coefficient group (`3 * 14`).
const MODQ_SHIFT_3: u32 = 42;

/// Bytes per 4-coefficient `modq` group.
const MODQ_GROUP_BYTES: usize = 7;

/// Coefficients per `modq` group.
const MODQ_GROUP_COEFFS: usize = 4;

/// Maximum absolute value of a compressed signature coefficient.
const COMP_MAX_ABS: i32 = 2_047;

/// Maximum absolute value of a compressed signature coefficient as `u32`.
const COMP_MAX_ABS_U32: u32 = 2_047;

/// Low 7-bit magnitude mask for Golomb-Rice coding.
const COMP_LOW_MASK: u32 = 0x7F;

/// Step added to magnitude for each zero bit in unary high part (`2^7`).
const COMP_HIGH_STEP: u32 = 0x80;

/// Sign-bit position inside the 8-bit sign-plus-low-bits byte.
const COMP_SIGN_MASK: u32 = 0x80;

/// Bits in the low part of a Golomb-Rice coded coefficient.
const COMP_LOW_BITS: u32 = 7;

/// Bits in one byte.
const BYTE_BITS: u32 = 8;

/// Extracts the low byte of a 32-bit word.
#[inline]
const fn low_u8(word: u32) -> u8 {
    let [byte0, ..] = word.to_le_bytes();
    byte0
}

/// Extracts the low signed byte of a 32-bit word.
#[inline]
const fn low_i8(word: u32) -> i8 {
    low_u8(word).cast_signed()
}

/// Extracts the low 16 bits of a 32-bit word.
#[inline]
const fn low_u16(word: u32) -> u16 {
    let [byte0, byte1, ..] = word.to_le_bytes();
    u16::from_le_bytes([byte0, byte1])
}

/// Extracts the low 32 bits of a 64-bit word.
#[inline]
const fn low_u32(word: u64) -> u32 {
    let [b0, b1, b2, b3, ..] = word.to_le_bytes();
    u32::from_le_bytes([b0, b1, b2, b3])
}

/// Encodes `coeffs` (each in `[0, q - 1]`, length a multiple of 4) into 14-bit big-endian groups.
///
/// Returns the number of bytes written.
pub(crate) fn modq_encode(coeffs: &[u16], output: &mut [u8]) -> usize {
    let (groups, _) = coeffs.as_chunks::<MODQ_GROUP_COEFFS>();
    let (byte_groups, _) = output.as_chunks_mut::<MODQ_GROUP_BYTES>();
    let mut written: usize = 0;
    // reason: each group of 4 coefficients packs into 7 bytes.
    for (target, &[c0, c1, c2, c3]) in byte_groups.iter_mut().zip(groups) {
        let packed = (u64::from(c0) << MODQ_SHIFT_3)
            | (u64::from(c1) << MODQ_SHIFT_2)
            | (u64::from(c2) << MODQ_BITS)
            | u64::from(c3);
        let [_, b1, b2, b3, b4, b5, b6, b7] = packed.to_be_bytes();
        *target = [b1, b2, b3, b4, b5, b6, b7];
        written = written.wrapping_add(MODQ_GROUP_BYTES);
    }
    written
}

/// Decodes 14-bit big-endian packed coefficients modulo `q` into `coeffs`.
///
/// Returns `None` if `encoded.len()` does not match `7 * (coeffs.len() / 4)` or if any decoded
/// coefficient is `>= 12289`.
pub(crate) fn modq_decode(encoded: &[u8], coeffs: &mut [u16]) -> Option<usize> {
    let count = coeffs.len();
    if (count & 3) != 0 {
        return None;
    }
    let needed = (count >> 2).checked_mul(MODQ_GROUP_BYTES)?;
    if encoded.len() != needed {
        return None;
    }
    let (byte_groups, _) = encoded.as_chunks::<MODQ_GROUP_BYTES>();
    let (coeff_groups, _) = coeffs.as_chunks_mut::<MODQ_GROUP_COEFFS>();
    let mut check: u32 = 0xFFFF;
    // reason: `encoded.len() == 7 * (coeffs.len() / 4)` was checked above.
    for (target, &[b1, b2, b3, b4, b5, b6, b7]) in coeff_groups.iter_mut().zip(byte_groups) {
        let packed = u64::from_be_bytes([0, b1, b2, b3, b4, b5, b6, b7]);
        let h0 = low_u32(packed >> MODQ_SHIFT_3) & MODQ_MASK;
        let h1 = low_u32(packed >> MODQ_SHIFT_2) & MODQ_MASK;
        let h2 = low_u32(packed >> MODQ_BITS) & MODQ_MASK;
        let h3 = low_u32(packed) & MODQ_MASK;
        check &= h0.wrapping_sub(mq::MODULUS_U32);
        check &= h1.wrapping_sub(mq::MODULUS_U32);
        check &= h2.wrapping_sub(mq::MODULUS_U32);
        check &= h3.wrapping_sub(mq::MODULUS_U32);
        *target = [low_u16(h0), low_u16(h1), low_u16(h2), low_u16(h3)];
    }
    if (check & 0x8000) == 0 {
        return None;
    }
    Some(needed)
}

/// Encodes signed coefficients in `[-2^(nbits-1)+1, 2^(nbits-1)-1]` with `nbits` bits each.
///
/// Returns the number of bytes written.
pub(crate) fn trim_i8_encode(coeffs: &[i8], nbits: u32, output: &mut [u8]) -> usize {
    let mask = (1_u32.wrapping_shl(nbits)).wrapping_sub(1);
    let mut accumulator: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut written: usize = 0;
    for &coeff in coeffs {
        accumulator = accumulator.wrapping_shl(nbits) | (u32::from(coeff.cast_unsigned()) & mask);
        bit_count = bit_count.wrapping_add(nbits);
        // Bound: `bit_count` decreases by 8 per pass and starts below 16.
        while bit_count >= BYTE_BITS {
            bit_count = bit_count.wrapping_sub(BYTE_BITS);
            if let Some(slot) = output.get_mut(written) {
                *slot = low_u8(accumulator.wrapping_shr(bit_count));
            }
            written = written.wrapping_add(1);
        }
    }
    if bit_count > 0 {
        if let Some(slot) = output.get_mut(written) {
            *slot = low_u8(accumulator.wrapping_shl(BYTE_BITS.wrapping_sub(bit_count)));
        }
        written = written.wrapping_add(1);
    }
    written
}

/// Decodes `nbits`-bit signed coefficients (`2 <= nbits <= 8`), rejecting `-2^(nbits-1)` and
/// nonzero unused trailing bits.
pub(crate) fn trim_i8_decode(encoded: &[u8], coeffs: &mut [i8], nbits: u32) -> Option<usize> {
    let count = coeffs.len();
    let total_bits = count.checked_mul(usize::try_from(nbits).ok()?)?;
    let needed = total_bits.checked_add(7)? >> 3_u32;
    let bytes = encoded.get(..needed)?;
    let mask_low = 1_u32.wrapping_shl(nbits).wrapping_sub(1);
    let sign_bit = 1_u32.wrapping_shl(nbits.wrapping_sub(1));
    let forbidden = sign_bit.wrapping_neg();
    let mut accumulator: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut index: usize = 0;
    for &byte in bytes {
        accumulator = accumulator.wrapping_shl(BYTE_BITS) | u32::from(byte);
        bit_count = bit_count.wrapping_add(BYTE_BITS);
        // Bound: `bit_count` decreases by `nbits >= 2` per pass until `< nbits` or full.
        while bit_count >= nbits && index < count {
            bit_count = bit_count.wrapping_sub(nbits);
            let raw = accumulator.wrapping_shr(bit_count) & mask_low;
            let signed = raw | (raw & sign_bit).wrapping_neg();
            if signed == forbidden {
                return None;
            }
            let slot = coeffs.get_mut(index)?;
            *slot = low_i8(signed);
            index = index.wrapping_add(1);
        }
    }
    if index != count {
        return None;
    }
    if (accumulator & 1_u32.wrapping_shl(bit_count).wrapping_sub(1)) != 0 {
        return None;
    }
    Some(needed)
}

/// Golomb-Rice encodes signed 16-bit coefficients stored as `u16` bit patterns into `output`
/// with zero padding.
///
/// Returns `false` if any coefficient exceeds `2047` in magnitude or if the encoding overflows
/// `output`.
pub(crate) fn comp_encode_u16_bits(coeffs_bits: &[u16], output: &mut [u8]) -> bool {
    let mut accumulator: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut written: usize = 0;
    for &bits in coeffs_bits {
        let value = i32::from(bits.cast_signed());
        if !(-COMP_MAX_ABS..=COMP_MAX_ABS).contains(&value) {
            return false;
        }
        let sign_mask = (value >> 16).cast_unsigned();
        let magnitude = (value.cast_unsigned() ^ sign_mask).wrapping_sub(sign_mask);
        accumulator = accumulator.wrapping_shl(BYTE_BITS)
            | (sign_mask & COMP_SIGN_MASK)
            | (magnitude & COMP_LOW_MASK);
        bit_count = bit_count.wrapping_add(BYTE_BITS);
        let high = magnitude >> COMP_LOW_BITS;
        let unary_bits = high.wrapping_add(1);
        accumulator = accumulator.wrapping_shl(unary_bits) | 1;
        bit_count = bit_count.wrapping_add(unary_bits);
        // Bound: `bit_count` is at most 31 and decreases by 8 on each iteration.
        while bit_count >= BYTE_BITS {
            bit_count = bit_count.wrapping_sub(BYTE_BITS);
            let Some(slot) = output.get_mut(written) else { return false };
            *slot = low_u8(accumulator.wrapping_shr(bit_count));
            written = written.wrapping_add(1);
        }
    }
    if bit_count > 0 {
        let Some(slot) = output.get_mut(written) else { return false };
        *slot = low_u8(accumulator.wrapping_shl(BYTE_BITS.wrapping_sub(bit_count)));
        written = written.wrapping_add(1);
    }
    if let Some(tail) = output.get_mut(written..) {
        for slot in tail.iter_mut() {
            *slot = 0;
        }
    }
    true
}

/// Golomb-Rice decodes `encoded` into `output` (internal `mq` representation `[1, q]`) while
/// accumulating the exact squared L2 norm of the decoded signed `s2` polynomial.
///
/// Rejects truncated input, `|coeff| > 2047`, negative zero (`-0`), nonzero unused bits in the
/// last consumed byte, and nonzero trailing padding bytes.
pub(crate) fn comp_decode_to_mq_and_sqnorm(encoded: &[u8], output: &mut [u16]) -> Option<u32> {
    let mut position: usize = 0;
    let mut accumulator: u32 = 0;
    let mut bit_count: u32 = 0;
    let mut norm_sq: u32 = 0;
    for slot in output.iter_mut() {
        let byte = *encoded.get(position)?;
        position = position.wrapping_add(1);
        accumulator = accumulator.wrapping_shl(BYTE_BITS) | u32::from(byte);
        let sign_bit = accumulator.wrapping_shr(bit_count.wrapping_add(COMP_LOW_BITS)) & 1;
        let mut magnitude = accumulator.wrapping_shr(bit_count) & COMP_LOW_MASK;
        // Bound: at most 16 unary bits are read before `magnitude > 2047` aborts.
        loop {
            if bit_count == 0 {
                let next_byte = *encoded.get(position)?;
                position = position.wrapping_add(1);
                accumulator = accumulator.wrapping_shl(BYTE_BITS) | u32::from(next_byte);
                bit_count = BYTE_BITS;
            }
            bit_count = bit_count.wrapping_sub(1);
            if (accumulator.wrapping_shr(bit_count) & 1) != 0 {
                break;
            }
            magnitude = magnitude.wrapping_add(COMP_HIGH_STEP);
            if magnitude > COMP_MAX_ABS_U32 {
                return None;
            }
        }
        if (sign_bit & (magnitude.wrapping_sub(1) >> 31_u32)) != 0 {
            return None;
        }
        let sign_mask = sign_bit.wrapping_neg();
        let signed = low_u16((magnitude ^ sign_mask).wrapping_sub(sign_mask)).cast_signed();
        let signed_i32 = i32::from(signed);
        norm_sq = norm_sq.wrapping_add(signed_i32.wrapping_mul(signed_i32).cast_unsigned());
        *slot = mq::signed_to_int(signed);
    }
    if bit_count > 0 && (accumulator & 1_u32.wrapping_shl(bit_count).wrapping_sub(1)) != 0 {
        return None;
    }
    let tail = encoded.get(position..)?;
    for &pad in tail {
        if pad != 0 {
            return None;
        }
    }
    Some(norm_sq)
}

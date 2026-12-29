//! Canonical compact integers.
//!
//! The two low bits of the first byte select the mode: one byte for values up to `0x3F`, two
//! for values up to `0x3FFF`, four for values up to `0x3FFF_FFFF`, and otherwise a length byte
//! followed by the value's significant bytes, least significant first.

use core::error::Error;
use core::fmt;

use crate::cast;
use crate::output::EncodeError;

/// Largest encoding: a `u128` in big-integer mode, one length byte and sixteen value bytes.
pub const MAX_ENCODED_BYTES: usize = 17;

/// Largest value of single-byte mode.
const MAX_SINGLE_BYTE_VALUE: u128 = 0x3F;

/// Largest value of two-byte mode.
const MAX_TWO_BYTE_VALUE: u128 = 0x3FFF;

/// Largest value of four-byte mode.
const MAX_FOUR_BYTE_VALUE: u128 = 0x3FFF_FFFF;

/// Bits of the first byte that select the mode.
const MODE_BITS: u32 = 2;

/// The mode bits themselves.
const MODE_MASK: u8 = 0b11;

/// Mode bits of single-byte mode.
const SINGLE_BYTE_MODE: u8 = 0b00;

/// Mode bits of two-byte mode.
const TWO_BYTE_MODE: u8 = 0b01;

/// Mode bits of four-byte mode.
const FOUR_BYTE_MODE: u8 = 0b10;

/// Mode bits of big-integer mode.
const BIG_INTEGER_MODE: u8 = 0b11;

/// Value bytes big-integer mode stores at least; its length byte counts the bytes above these.
const BIG_INTEGER_MIN_BYTES: u8 = 4;

/// Bytes of the encoding in single-byte mode.
const SINGLE_BYTE_LEN: usize = 1;

/// Bytes of the encoding in two-byte mode.
const TWO_BYTE_LEN: usize = 2;

/// Bytes of the encoding in four-byte mode.
const FOUR_BYTE_LEN: usize = 4;

/// Bytes of a `u128`.
const U128_BYTES: usize = size_of::<u128>();

/// Shift from the bottom of a four-byte value to its top byte.
const FOUR_BYTE_TOP_SHIFT: u32 = 24;

/// Reasons [`decode`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CompactError {
    /// The length byte of big-integer mode names more than sixteen value bytes.
    Malformed,
    /// The value has a shorter encoding.
    NonMinimal,
    /// The input ends inside the encoding.
    UnexpectedEnd,
    /// The value does not fit the requested integer type.
    ValueTooLarge,
}

impl fmt::Display for CompactError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "SCALE compact integer length exceeds sixteen bytes",
            Self::NonMinimal => "SCALE compact integer is not minimally encoded",
            Self::UnexpectedEnd => "input ended before the SCALE compact integer completed",
            Self::ValueTooLarge => "SCALE compact integer exceeds the target integer range",
        })
    }
}

impl Error for CompactError {}

/// Number of bytes in the encoding of `value`.
#[must_use]
pub const fn byte_len(value: u128) -> usize {
    if value <= MAX_SINGLE_BYTE_VALUE {
        SINGLE_BYTE_LEN
    } else if value <= MAX_TWO_BYTE_VALUE {
        TWO_BYTE_LEN
    } else if value <= MAX_FOUR_BYTE_VALUE {
        FOUR_BYTE_LEN
    } else {
        #[expect(
            clippy::arithmetic_side_effects,
            reason = "at most seventeen: one length byte and sixteen value bytes"
        )]
        let len = SINGLE_BYTE_LEN + cast::widen_u32_to_usize(significant_bytes(value));
        len
    }
}

/// Number of bytes up to the most significant nonzero byte of `value`.
const fn significant_bytes(value: u128) -> u32 {
    value.bit_width().div_ceil(u8::BITS)
}

// laws: unverified -- splits mutable output slice via slice chunk helpers
/// Encodes `value` at the front of `output`, and returns the number of bytes written.
pub fn encode_into(value: u128, output: &mut [u8]) -> Result<usize, EncodeError> {
    if value <= MAX_SINGLE_BYTE_VALUE {
        let Some((slot, _)) = output.split_first_chunk_mut() else {
            return Err(EncodeError::OutputTooSmall);
        };
        *slot = [cast::truncate_u128_to_u8(value << MODE_BITS)];
        return Ok(SINGLE_BYTE_LEN);
    }
    if value <= MAX_TWO_BYTE_VALUE {
        let Some((slot, _)) = output.split_first_chunk_mut() else {
            return Err(EncodeError::OutputTooSmall);
        };
        *slot = cast::truncate_u128_to_u16((value << MODE_BITS) | u128::from(TWO_BYTE_MODE))
            .to_le_bytes();
        return Ok(TWO_BYTE_LEN);
    }
    if value <= MAX_FOUR_BYTE_VALUE {
        let Some((slot, _)) = output.split_first_chunk_mut() else {
            return Err(EncodeError::OutputTooSmall);
        };
        *slot = cast::truncate_u128_to_u32((value << MODE_BITS) | u128::from(FOUR_BYTE_MODE))
            .to_le_bytes();
        return Ok(FOUR_BYTE_LEN);
    }
    encode_big_integer_into(value, output)
}

/// Encodes `value`, which is above [`MAX_FOUR_BYTE_VALUE`], in big-integer mode at the front of
/// `output`, and returns the number of bytes written.
fn encode_big_integer_into(value: u128, output: &mut [u8]) -> Result<usize, EncodeError> {
    let significant_len = significant_bytes(value);
    let len = cast::widen_u32_to_usize(significant_len);
    let Some((first, rest)) = output.split_first_mut() else {
        return Err(EncodeError::OutputTooSmall);
    };
    let Some((slot, _)) = rest.split_at_mut_checked(len) else {
        return Err(EncodeError::OutputTooSmall);
    };
    // reason: `value > MAX_FOUR_BYTE_VALUE`, so `significant_len` is in `4..=16`.
    let length_byte =
        cast::truncate_u32_to_u8(significant_len).wrapping_sub(BIG_INTEGER_MIN_BYTES) << MODE_BITS;
    *first = length_byte | BIG_INTEGER_MODE;
    let le = value.to_le_bytes();
    if let Some((source, _)) = le.split_at_checked(len) {
        #[expect(clippy::disallowed_methods, reason = "both sides were split to `len`")]
        slot.copy_from_slice(source);
    }
    // reason: `len` is in `4..=16`, so `SINGLE_BYTE_LEN + len` is in `5..=17`.
    let written = SINGLE_BYTE_LEN.wrapping_add(len);
    Ok(written)
}

// laws: unverified -- generic target integer parameter and slice splitting
/// Decodes a canonical compact integer from the front of `input`, and returns it with the rest.
pub fn decode<T: TryFrom<u64> + TryFrom<u128>>(input: &[u8]) -> Result<(T, &[u8]), CompactError> {
    let Some((&first, after)) = input.split_first() else {
        return Err(CompactError::UnexpectedEnd);
    };
    match first & MODE_MASK {
        SINGLE_BYTE_MODE => narrow(u64::from(first >> MODE_BITS), after),
        TWO_BYTE_MODE => {
            let Some((&bytes, rest)) = input.split_first_chunk() else {
                return Err(CompactError::UnexpectedEnd);
            };
            let value = u64::from(u16::from_le_bytes(bytes) >> MODE_BITS);
            if u128::from(value) <= MAX_SINGLE_BYTE_VALUE {
                return Err(CompactError::NonMinimal);
            }
            narrow(value, rest)
        }
        FOUR_BYTE_MODE => {
            let Some((&bytes, rest)) = input.split_first_chunk() else {
                return Err(CompactError::UnexpectedEnd);
            };
            let value = u64::from(u32::from_le_bytes(bytes) >> MODE_BITS);
            if u128::from(value) <= MAX_TWO_BYTE_VALUE {
                return Err(CompactError::NonMinimal);
            }
            narrow(value, rest)
        }
        _ => decode_big_integer(first, after),
    }
}

/// Decodes the value bytes of big-integer mode, whose first byte is `first`, from the front of
/// `after`.
///
/// The value is assembled only once it is known to fit `T`, in the narrowest of `u64` and `u128`
/// that holds it.
fn decode_big_integer<T: TryFrom<u64> + TryFrom<u128>>(
    first: u8,
    after: &[u8],
) -> Result<(T, &[u8]), CompactError> {
    #[expect(clippy::arithmetic_side_effects, reason = "the length byte is at most 63, plus four")]
    let len = usize::from((first >> MODE_BITS) + BIG_INTEGER_MIN_BYTES);
    if len > U128_BYTES {
        return Err(CompactError::Malformed);
    }
    let Some((significant, rest)) = after.split_at_checked(len) else {
        return Err(CompactError::UnexpectedEnd);
    };
    let Some((&top, _)) = significant.split_last() else {
        return Err(CompactError::UnexpectedEnd);
    };
    if top == 0
        || (len == FOUR_BYTE_LEN && u128::from(top) <= MAX_FOUR_BYTE_VALUE >> FOUR_BYTE_TOP_SHIFT)
    {
        return Err(CompactError::NonMinimal);
    }
    if len > size_of::<T>() {
        return Err(CompactError::ValueTooLarge);
    }
    if len <= size_of::<u64>() {
        let mut bytes = [0_u8; size_of::<u64>()];
        if let Some((target, _)) = bytes.split_at_mut_checked(len) {
            #[expect(clippy::disallowed_methods, reason = "both sides have length `len`")]
            target.copy_from_slice(significant);
        }
        return narrow(u64::from_le_bytes(bytes), rest);
    }
    let mut bytes = [0_u8; U128_BYTES];
    if let Some((target, _)) = bytes.split_at_mut_checked(len) {
        #[expect(clippy::disallowed_methods, reason = "both sides have length `len`")]
        target.copy_from_slice(significant);
    }
    let value = u128::from_le_bytes(bytes);
    let Ok(wide) = T::try_from(value) else { return Err(CompactError::ValueTooLarge) };
    Ok((wide, rest))
}

/// Returns `value` as a `T` with `rest`.
fn narrow<T: TryFrom<u64>>(value: u64, rest: &[u8]) -> Result<(T, &[u8]), CompactError> {
    let Ok(narrowed) = T::try_from(value) else { return Err(CompactError::ValueTooLarge) };
    Ok((narrowed, rest))
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::fmt::Debug;

    use testing::SplitMix64;

    use super::*;

    /// Encodes `value` into a fresh buffer and returns the buffer with the bytes written.
    fn encoded(value: u128) -> ([u8; MAX_ENCODED_BYTES], usize) {
        let mut buffer = [0_u8; MAX_ENCODED_BYTES];
        let Ok(written) = encode_into(value, &mut buffer) else {
            panic!("{value} fits seventeen bytes")
        };
        (buffer, written)
    }

    /// The bytes `encode_into` writes for `value`.
    fn bytes(value: u128) -> Vec<u8> {
        let (buffer, written) = encoded(value);
        Vec::from(buffer.get(..written).unwrap_or(&[]))
    }

    /// Asserts that `value` round-trips through `T` and consumes exactly its encoding.
    fn assert_round_trip<T: TryFrom<u64> + TryFrom<u128> + Copy + PartialEq + Debug>(value: T)
    where
        u128: From<T>,
    {
        let wire = bytes(u128::from(value));
        assert_eq!(wire.len(), byte_len(u128::from(value)));
        assert_eq!(decode::<T>(&wire), Ok((value, &[][..])));
    }

    /// A length below `bound` drawn from `random`.
    fn length(random: &mut SplitMix64, bound: u64) -> usize {
        let drawn = random.draw().checked_rem(bound).unwrap_or(0);
        usize::try_from(drawn).unwrap_or(0)
    }

    /// Asserts how the two-byte input `[first, second]` decodes: canonically, or by the failure of
    /// its mode.
    fn assert_two_bytes(first: u8, second: u8) {
        let input = [first, second];
        let mode = first & MODE_MASK;
        match decode::<u128>(&input) {
            Ok((value, rest)) => {
                let consumed = input.len().saturating_sub(rest.len());
                assert_eq!(bytes(value), input.get(..consumed).unwrap_or(&[]));
            }
            Err(CompactError::NonMinimal) => assert_eq!(mode, TWO_BYTE_MODE),
            Err(CompactError::UnexpectedEnd) => assert!(mode >= FOUR_BYTE_MODE),
            Err(CompactError::Malformed) => assert_eq!(mode, BIG_INTEGER_MODE),
            Err(CompactError::ValueTooLarge) => panic!("every value fits u128"),
        }
    }

    #[test]
    fn compact_byte_len_includes_every_payload_byte() {
        assert_eq!(byte_len(0x1_0000_0000), 6);
        assert_eq!(byte_len(u128::MAX), MAX_ENCODED_BYTES);
    }

    #[test]
    fn compact_byte_len_measures_exactly_what_encoding_writes() {
        for value in [
            0,
            0x3F,
            0x40,
            0x3FFF,
            0x4000,
            0x3FFF_FFFF,
            0x4000_0000,
            u128::from(u64::MAX),
            u128::MAX,
        ] {
            assert_eq!(encoded(value).1, byte_len(value), "{value:#x}");
        }
    }

    #[test]
    fn compact_vectors_match_the_scale_specification() {
        assert_eq!(bytes(0), [0x00]);
        assert_eq!(bytes(1), [0x04]);
        assert_eq!(bytes(0x3F), [0xFC]);
        assert_eq!(bytes(0x40), [0x01, 0x01]);
        assert_eq!(bytes(0x3FFF), [0xFD, 0xFF]);
        assert_eq!(bytes(0x4000), [0x02, 0x00, 0x01, 0x00]);
        assert_eq!(bytes(0x3FFF_FFFF), [0xFE, 0xFF, 0xFF, 0xFF]);
        assert_eq!(bytes(0x4000_0000), [0x03, 0x00, 0x00, 0x00, 0x40]);
        assert_eq!(bytes(0x1_0000_0000), [0x07, 0x00, 0x00, 0x00, 0x00, 0x01]);
        let mut maximum = alloc::vec![0x33];
        maximum.extend([0xFF; 16]);
        assert_eq!(bytes(u128::MAX), maximum);
    }

    #[test]
    fn compact_exhausts_the_u8_domain_and_every_narrowing_edge() {
        for value in 0..=u8::MAX {
            assert_round_trip(value);
        }
        assert_round_trip(u16::from(u8::MAX) + 1);
        assert_round_trip(u32::from(u16::MAX) + 1);
        assert_round_trip(u64::from(u32::MAX) + 1);
        assert_round_trip(u128::from(u64::MAX) + 1);
        assert_round_trip(u128::MAX);
        assert_eq!(decode::<u8>(&bytes(u128::from(u8::MAX) + 1)), Err(CompactError::ValueTooLarge));
        assert_eq!(
            decode::<u16>(&bytes(u128::from(u16::MAX) + 1)),
            Err(CompactError::ValueTooLarge)
        );
        assert_eq!(
            decode::<u32>(&bytes(u128::from(u32::MAX) + 1)),
            Err(CompactError::ValueTooLarge)
        );
        assert_eq!(
            decode::<u64>(&bytes(u128::from(u64::MAX) + 1)),
            Err(CompactError::ValueTooLarge)
        );
    }

    #[test]
    fn compact_rejects_non_canonical_encodings() {
        let non_minimal: [&[u8]; 6] = [
            &[0x01, 0x00],
            &[0xFD, 0x00],
            &[0x02, 0x00, 0x00, 0x00],
            &[0xFE, 0xFF, 0x00, 0x00],
            &[0x03, 0xFF, 0xFF, 0xFF, 0x3F],
            &[0x07, 0x00, 0x00, 0x00, 0x40, 0x00],
        ];
        for input in non_minimal {
            assert_eq!(decode::<u32>(input), Err(CompactError::NonMinimal), "{input:x?}");
            assert_eq!(decode::<u64>(input), Err(CompactError::NonMinimal), "{input:x?}");
        }
        let mut seventeen = alloc::vec![0x37];
        seventeen.extend([0xFF; 17]);
        assert_eq!(decode::<u32>(&seventeen), Err(CompactError::Malformed));
        assert_eq!(decode::<u64>(&seventeen), Err(CompactError::Malformed));
    }

    #[test]
    fn compact_length_beyond_sixteen_bytes_is_malformed_before_the_input_ends() {
        assert_eq!(decode::<u128>(&[0x33]), Err(CompactError::UnexpectedEnd));
        assert_eq!(decode::<u128>(&[0x37]), Err(CompactError::Malformed));
        assert_eq!(decode::<u128>(&[0xFF]), Err(CompactError::Malformed));
    }

    #[test]
    fn compact_truncation_reports_end_of_input() {
        let wire = [0x03, 0x00, 0x00, 0x00, 0x40];
        for len in 0..wire.len() {
            assert_eq!(
                decode::<u64>(wire.get(..len).unwrap_or(&[])),
                Err(CompactError::UnexpectedEnd)
            );
        }
        assert_eq!(decode::<u64>(&wire), Ok((0x4000_0000, &[][..])));
    }

    #[test]
    fn compact_decoding_returns_the_bytes_after_the_value() {
        assert_eq!(decode::<u8>(&[0x04, 0xAA, 0xBB]), Ok((1, &[0xAA, 0xBB][..])));
    }

    #[test]
    fn compact_every_input_of_one_and_two_bytes_decodes_canonically_or_fails_by_mode() {
        for first in 0..=u8::MAX {
            for second in 0..=u8::MAX {
                assert_two_bytes(first, second);
            }
            assert_eq!(decode::<u128>(&[first]).is_ok(), first & MODE_MASK == SINGLE_BYTE_MODE);
        }
    }

    #[test]
    fn compact_random_values_round_trip_at_every_width() {
        let mut random = SplitMix64::new(0x5CA1_E000_C0DE_0001);
        for _ in 0..10_000_u32 {
            let wide = (u128::from(random.draw()) << 64_u32) | u128::from(random.draw());
            let shift = u32::try_from(length(&mut random, 128)).unwrap_or(0);
            assert_round_trip(wide.wrapping_shr(shift));
        }
    }

    #[test]
    fn compact_random_inputs_decode_canonically_or_fail() {
        let mut random = SplitMix64::new(0x5CA1_E000_C0DE_0002);
        for _ in 0..10_000_u32 {
            let mut buffer = [0_u8; MAX_ENCODED_BYTES + 2];
            for byte in &mut buffer {
                *byte = random.draw().to_le_bytes()[0];
            }
            let input = buffer.get(..length(&mut random, 20)).unwrap_or(&[]);
            if let Ok((value, rest)) = decode::<u128>(input) {
                assert_eq!(bytes(value), input.get(..input.len() - rest.len()).unwrap_or(&[]));
            }
        }
    }

    #[test]
    fn compact_encoding_into_a_short_output_writes_nothing() {
        for value in [0x3F, 0x3FFF, 0x3FFF_FFFF, 0x4000_0000, u128::MAX] {
            let mut output = [0xA5_u8; MAX_ENCODED_BYTES];
            let short = output.get_mut(..byte_len(value) - 1).unwrap_or(&mut []);
            assert_eq!(encode_into(value, short), Err(EncodeError::OutputTooSmall));
            assert_eq!(output, [0xA5; MAX_ENCODED_BYTES]);
        }
    }
}

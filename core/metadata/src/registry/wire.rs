//! SCALE reads at the metadata boundary, where every failure of the codec is `Malformed`.
//!
//! The metadata arrives whole, so a short input is as malformed as a noncanonical one; the
//! reads below replace each failure of `scale` by [`ViewError::Malformed`].

use core::error::Error;
use core::fmt;

use bittensor_scale::{compact, primitive};

use crate::cast;
use crate::registry::TypeId;

/// Number of distinct byte values, which bounds the variant indexes and the extrinsic versions.
pub(crate) const BYTE_VALUES: usize = 1 << u8::BITS;

/// Mask of the 2-bit SCALE compact mode tag.
const COMPACT_MODE_MASK: u8 = 0b11;

/// Minimum canonical value for a 2-byte SCALE compact integer.
const TWO_BYTE_MIN: u32 = 64;

/// Reasons a read of metadata bytes fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewError {
    /// The bytes are not the encoding the metadata declares.
    Malformed,
}

impl fmt::Display for ViewError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "metadata bytes are malformed",
        })
    }
}

impl Error for ViewError {}

/// Reads one byte.
pub(crate) const fn byte(input: &[u8]) -> Result<(u8, &[u8]), ViewError> {
    let Some((&value, rest)) = input.split_first() else { return Err(ViewError::Malformed) };
    Ok((value, rest))
}

/// Reads a little-endian `u32`.
pub(crate) fn word(input: &[u8]) -> Result<(u32, &[u8]), ViewError> {
    let Ok(read) = primitive::decode::<u32>(input) else { return Err(ViewError::Malformed) };
    Ok(read)
}

/// Reads a boolean byte of 0 or 1.
pub(crate) const fn boolean(input: &[u8]) -> Result<(bool, &[u8]), ViewError> {
    let Ok(read) = primitive::decode_bool(input) else { return Err(ViewError::Malformed) };
    Ok(read)
}

/// Slow path for 4-byte and big-integer canonical compact `u32` values.
// reason: keeps 4-byte and big-integer compact decoding out of the hot 1-byte/2-byte fast path.
#[cold]
#[inline(never)]
fn compact_u32_slow(input: &[u8]) -> Result<(u32, &[u8]), ViewError> {
    let Ok(read) = compact::decode::<u32>(input) else { return Err(ViewError::Malformed) };
    Ok(read)
}

/// Reads a canonical compact `u32`.
#[inline]
pub(crate) fn compact_u32(input: &[u8]) -> Result<(u32, &[u8]), ViewError> {
    let Some((&first, rest)) = input.split_first() else { return Err(ViewError::Malformed) };
    match first & COMPACT_MODE_MASK {
        0 => Ok((u32::from(first >> 2), rest)),
        1 => {
            let Some((&second, tail)) = rest.split_first() else {
                return Err(ViewError::Malformed);
            };
            let value = u32::from(u16::from_le_bytes([first, second]) >> 2);
            if value < TWO_BYTE_MIN {
                return Err(ViewError::Malformed);
            }
            Ok((value, tail))
        }
        _ => compact_u32_slow(input),
    }
}

/// Reads a sequence length: a canonical compact `u32`.
#[inline]
pub(crate) fn length(input: &[u8]) -> Result<(u32, &[u8]), ViewError> {
    compact_u32(input)
}

/// Reads a byte sequence.
#[inline]
pub(crate) fn bytes(input: &[u8]) -> Result<(&[u8], &[u8]), ViewError> {
    let (len, rest) = length(input)?;
    take(rest, cast::widen_u32_to_usize(len))
}

/// Validates a non-ASCII byte slice as UTF-8 out of line so ASCII callers do not allocate
/// `core::str::from_utf8`'s 16-byte result slot or save callee registers on Cortex-M33.
// reason: keeps `core::str::from_utf8`'s 40-byte stack frame off ASCII fast-path callers on
// Cortex-M33 (PR2/PR3).
#[inline(never)]
#[cold]
fn utf8_bytes_slow(value: &[u8]) -> Result<&[u8], ViewError> {
    if core::str::from_utf8(value).is_err() {
        return Err(ViewError::Malformed);
    }
    Ok(value)
}

/// Checks that `value` is valid UTF-8, skipping full validation for ASCII strings.
#[inline]
pub(crate) fn utf8_bytes(value: &[u8]) -> Result<&[u8], ViewError> {
    if !value.is_ascii() {
        return utf8_bytes_slow(value);
    }
    Ok(value)
}

/// Reads a UTF-8 string, returned as its bytes.
// reason: prevents inlining into 40 callers across crates, saving 6 KB code size on Cortex-M33.
#[inline(never)]
pub(crate) fn text(input: &[u8]) -> Result<(&[u8], &[u8]), ViewError> {
    let (value, rest) = bytes(input)?;
    if !value.is_ascii() {
        let _: &[u8] = utf8_bytes_slow(value)?;
    }
    Ok((value, rest))
}

/// Takes `len` bytes off the front of `input`.
pub(crate) const fn take(input: &[u8], len: usize) -> Result<(&[u8], &[u8]), ViewError> {
    let Some(split) = input.split_at_checked(len) else { return Err(ViewError::Malformed) };
    Ok(split)
}

/// Skips a sequence of strings, such as documentation.
pub(crate) fn skip_strings(input: &[u8]) -> Result<&[u8], ViewError> {
    let (count, mut rest) = length(input)?;
    for _ in 0..count {
        (_, rest) = text(rest)?;
    }
    Ok(rest)
}

/// Skips a sequence of length-prefixed strings whose UTF-8 was already validated in pass 1.
pub(crate) fn skip_strings_unchecked(input: &[u8]) -> Result<&[u8], ViewError> {
    let (count, mut rest) = length(input)?;
    for _ in 0..count {
        (_, rest) = bytes(rest)?;
    }
    Ok(rest)
}

/// Reads a compact type id below `type_count`.
pub(crate) fn type_id(input: &[u8], type_count: u32) -> Result<(TypeId, &[u8]), ViewError> {
    let (id, rest) = compact_u32(input)?;
    if id >= type_count {
        return Err(ViewError::Malformed);
    }
    Ok((TypeId::new(id), rest))
}

/// Returns the position of `part` inside `bytes`, when `part` lies wholly inside it.
pub(crate) fn offset_in(bytes: &[u8], part: &[u8]) -> Result<usize, ViewError> {
    let start = bytes.as_ptr().addr();
    let address = part.as_ptr().addr();
    let Some(offset) = address.checked_sub(start) else { return Err(ViewError::Malformed) };
    let Some(after) = bytes.len().checked_sub(offset) else { return Err(ViewError::Malformed) };
    if part.len() > after {
        return Err(ViewError::Malformed);
    }
    Ok(offset)
}

/// Returns the number of bytes of `input` that `rest` no longer holds.
pub(crate) const fn consumed(input: &[u8], rest: &[u8]) -> usize {
    input.len().saturating_sub(rest.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn metadata_spans_reject_oversized_lengths_without_consuming_input() {
        for length in [0xFFFF_FFFA_u32, 0xFFFF_FFFB, 0xFFFF_FFFE, 0xFFFF_FFFF] {
            let input = [0_u8; 5];
            let len = usize::try_from(length).unwrap();
            assert_eq!(take(&input, len), Err(ViewError::Malformed));
            assert_eq!(input.len(), 5);
        }
    }

    #[test]
    fn take_accepts_the_whole_input_and_rejects_one_byte_more() {
        let input = [1_u8, 2, 3];
        assert_eq!(take(&input, 3), Ok((&input[..], &[][..])));
        assert_eq!(take(&input, 4), Err(ViewError::Malformed));
    }

    #[test]
    fn offsets_lie_inside_their_owner() {
        let bytes = *b"0123456789abcdef";
        let owner = &bytes[4..12];
        assert_eq!(offset_in(owner, &bytes[11..13]), Err(ViewError::Malformed));
        assert_eq!(offset_in(owner, &bytes[3..4]), Err(ViewError::Malformed));
        assert_eq!(offset_in(owner, &bytes[12..12]), Ok(8));
        assert_eq!(offset_in(owner, &bytes[13..13]), Err(ViewError::Malformed));
        assert_eq!(offset_in(owner, owner), Ok(0));
    }

    #[test]
    fn type_ids_below_the_count_are_accepted_and_the_count_is_rejected() {
        assert_eq!(type_id(&[4], 2), Ok((TypeId::new(1), &[][..])));
        assert_eq!(type_id(&[8], 2), Err(ViewError::Malformed));
    }

    #[test]
    fn strings_must_be_utf8() {
        assert_eq!(text(&[8, 0xFE, 0xFD]), Err(ViewError::Malformed));
        assert_eq!(text(&[4, b'a']), Ok((&b"a"[..], &[][..])));
    }
}

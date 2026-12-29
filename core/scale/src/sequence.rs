//! Sequences: a compact length in the `u32` domain, then that many elements.

use core::error::Error;
use core::iter::FusedIterator;
use core::{fmt, slice};

use crate::cast;
use crate::compact::{self, CompactError};
use crate::primitive::Primitive;

/// Reasons a sequence of a given length has no encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LengthError {
    /// The length exceeds `u32::MAX`, or the encoding exceeds the address space.
    TooLong,
}

impl fmt::Display for LengthError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::TooLong => "SCALE sequence length exceeds the encodable bound",
        })
    }
}

impl Error for LengthError {}

/// Reasons a sequence encoder writes nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceEncodeError {
    /// The output holds fewer bytes than the encoding.
    OutputTooSmall,
    /// The length exceeds `u32::MAX`, or the encoding exceeds the address space.
    TooLong,
}

impl fmt::Display for SequenceEncodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::OutputTooSmall => "output buffer is smaller than the SCALE sequence encoding",
            Self::TooLong => "SCALE sequence length exceeds the encodable bound",
        })
    }
}

impl Error for SequenceEncodeError {}

/// Reasons a sequence decoder rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SequenceError {
    /// The length prefix is not a canonical compact `u32`; the inner error says why.
    MalformedLength(CompactError),
    /// The input ends inside the elements.
    UnexpectedEnd,
}

impl From<CompactError> for SequenceError {
    fn from(source: CompactError) -> Self {
        Self::MalformedLength(source)
    }
}

impl fmt::Display for SequenceError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MalformedLength(_) => "SCALE sequence length prefix is invalid",
            Self::UnexpectedEnd => "input ended before the SCALE sequence completed",
        })
    }
}

impl Error for SequenceError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedLength(source) => Some(source),
            Self::UnexpectedEnd => None,
        }
    }
}

/// Reasons a validated sequence decoder rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ElementsError {
    /// An element is outside the domain of the sequence's type.
    InvalidElement {
        /// Position of the first such element.
        index: usize,
    },
    /// The sequence itself is rejected; the inner error says why.
    MalformedSequence(SequenceError),
}

impl From<SequenceError> for ElementsError {
    fn from(source: SequenceError) -> Self {
        Self::MalformedSequence(source)
    }
}

impl fmt::Display for ElementsError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::InvalidElement { index } => {
                write!(f, "SCALE sequence element at index {index} is invalid")
            }
            Self::MalformedSequence(_) => f.write_str("SCALE sequence framing is invalid"),
        }
    }
}

impl Error for ElementsError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::InvalidElement { index: _ } => None,
            Self::MalformedSequence(source) => Some(source),
        }
    }
}

/// Reasons [`decode_str`] rejects its input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StrError {
    /// The byte sequence is rejected; the inner error says why.
    MalformedSequence(SequenceError),
    /// The bytes are not UTF-8.
    MalformedUtf8,
}

impl From<SequenceError> for StrError {
    fn from(source: SequenceError) -> Self {
        Self::MalformedSequence(source)
    }
}

impl fmt::Display for StrError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::MalformedSequence(_) => "SCALE string framing is invalid",
            Self::MalformedUtf8 => "SCALE string bytes are not valid UTF-8",
        })
    }
}

impl Error for StrError {
    // laws: unverified -- returns a trait object error source
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::MalformedSequence(source) => Some(source),
            Self::MalformedUtf8 => None,
        }
    }
}

// laws: unverified -- holds slice::Iter over generic Primitive wire elements
/// The elements of a decoded sequence, read from the input as they are taken.
#[derive(Debug, Clone)]
pub struct Elements<'input, T: Primitive> {
    /// The wire forms not yet taken.
    wires: slice::Iter<'input, T::Wire>,
}

impl<'input, T: Primitive> Elements<'input, T> {
    // laws: unverified -- wraps slice::Iter over generic Primitive wire elements
    /// The wire forms of the elements not yet taken.
    #[must_use]
    pub fn wires(&self) -> &'input [T::Wire] {
        self.wires.as_slice()
    }
}

impl<T: Primitive> Iterator for Elements<'_, T> {
    type Item = T;

    // laws: unverified -- advances slice::Iter over generic Primitive wire elements
    fn next(&mut self) -> Option<T> {
        self.wires.next().map(|wire| T::from_wire(*wire))
    }

    // laws: unverified -- queries slice::Iter size hint over generic wire elements
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.wires.size_hint()
    }
}

impl<T: Primitive> ExactSizeIterator for Elements<'_, T> {}

impl<T: Primitive> FusedIterator for Elements<'_, T> {}

// laws: unverified -- holds slice::Iter backed by NonNull pointer pattern type
/// The validated booleans of a decoded SCALE boolean sequence.
#[derive(Debug, Clone)]
pub struct BoolElements<'input> {
    /// The validated `0`/`1` wire bytes not yet taken.
    bytes: slice::Iter<'input, u8>,
}

impl<'input> BoolElements<'input> {
    // laws: unverified -- reads slice::Iter backed by NonNull pointer pattern type
    /// The validated `0`/`1` wire bytes not yet taken.
    #[must_use]
    pub fn as_bytes(&self) -> &'input [u8] {
        self.bytes.as_slice()
    }
}

impl Iterator for BoolElements<'_> {
    type Item = bool;

    // laws: unverified -- advances slice::Iter backed by NonNull pointer pattern type
    fn next(&mut self) -> Option<bool> {
        self.bytes.next().map(|&byte| byte != 0)
    }

    // laws: unverified -- queries slice::Iter backed by NonNull pointer pattern type
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.bytes.size_hint()
    }
}

impl ExactSizeIterator for BoolElements<'_> {}

impl FusedIterator for BoolElements<'_> {}

/// Encoded width of one SCALE `char` (`u32` little-endian wire form).
const CHAR_WIRE_BYTES: usize = size_of::<u32>();

// laws: unverified -- holds slice::Iter backed by NonNull pointer pattern type
/// The validated Unicode scalar values of a decoded SCALE character sequence.
#[derive(Debug, Clone)]
pub struct CharElements<'input> {
    /// The validated little-endian `u32` wire forms not yet taken.
    wires: slice::Iter<'input, [u8; CHAR_WIRE_BYTES]>,
}

impl<'input> CharElements<'input> {
    // laws: unverified -- reads slice::Iter backed by NonNull pointer pattern type
    /// The validated little-endian `u32` wire forms not yet taken.
    #[must_use]
    pub fn wires(&self) -> &'input [[u8; CHAR_WIRE_BYTES]] {
        self.wires.as_slice()
    }
}

impl Iterator for CharElements<'_> {
    type Item = char;

    // laws: unverified -- advances slice::Iter backed by NonNull pointer pattern type
    fn next(&mut self) -> Option<char> {
        self.wires.next().and_then(|&wire| char::from_u32(u32::from_le_bytes(wire)))
    }

    // laws: unverified -- queries slice::Iter backed by NonNull pointer pattern type
    fn size_hint(&self) -> (usize, Option<usize>) {
        self.wires.size_hint()
    }
}

impl ExactSizeIterator for CharElements<'_> {}

impl FusedIterator for CharElements<'_> {}

/// The element count and raw wire bytes of a decoded sequence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RawSequence<'input> {
    /// Number of elements in the sequence.
    pub count: usize,
    /// Contiguous wire bytes of all elements.
    pub payload: &'input [u8],
}

// laws: unverified -- nonlinear symbolic product of element_bytes and length exceeds solver arithmetic
/// Number of bytes in the encoding of a sequence of `length` elements, each `element_bytes` wide.
pub fn byte_len_for(element_bytes: usize, length: usize) -> Result<usize, LengthError> {
    let Ok(wire_length) = u32::try_from(length) else { return Err(LengthError::TooLong) };
    let Some(payload) = length.checked_mul(element_bytes) else {
        return Err(LengthError::TooLong);
    };
    let Some(len) = compact::byte_len(u128::from(wire_length)).checked_add(payload) else {
        return Err(LengthError::TooLong);
    };
    Ok(len)
}

// laws: unverified -- generic Primitive parameter delegates to nonlinear byte_len_for
/// Number of bytes in the encoding of a sequence of `length` elements of type `T`.
pub fn byte_len<T: Primitive>(length: usize) -> Result<usize, LengthError> {
    byte_len_for(size_of::<T::Wire>(), length)
}

// laws: unverified -- generic iterator and mutable slice splitting
/// Encodes `values` with their length at the front of `output`, and returns the number of bytes
/// written.
pub fn encode_into<T: Primitive, I: ExactSizeIterator<Item = T>>(
    values: I,
    output: &mut [u8],
) -> Result<usize, SequenceEncodeError> {
    let length = values.len();
    let Ok(len) = byte_len::<T>(length) else { return Err(SequenceEncodeError::TooLong) };
    let Some((target, _)) = output.split_at_mut_checked(len) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    let payload = write_length(length, target)?;
    let (slots, _) = T::wires_mut(payload);
    // reason: the payload was cut to `length` wire forms, one for each value.
    for (slot, value) in slots.iter_mut().zip(values) {
        *slot = value.to_wire();
    }
    Ok(len)
}

// laws: unverified -- generic Primitive wire slice copy and mutable slice splitting
/// Encodes the values whose wire forms are `wires` with their length at the front of `output`,
/// and returns the number of bytes written.
pub fn encode_wires_into<T: Primitive>(
    wires: &[T::Wire],
    output: &mut [u8],
) -> Result<usize, SequenceEncodeError> {
    let length = wires.len();
    let Ok(len) = byte_len::<T>(length) else { return Err(SequenceEncodeError::TooLong) };
    let Some((target, _)) = output.split_at_mut_checked(len) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    let payload = write_length(length, target)?;
    let (slots, _) = T::wires_mut(payload);
    let Some((slots, _)) = slots.split_at_mut_checked(length) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    #[expect(clippy::disallowed_methods, reason = "slots was cut to wires.len() above")]
    slots.copy_from_slice(wires);
    Ok(len)
}

// laws: unverified -- delegates to core::str::from_utf8 which has no MIR body
/// Validates that `bytes` are UTF-8.
pub const fn validate_str(bytes: &[u8]) -> Result<&str, StrError> {
    match str::from_utf8(bytes) {
        Ok(text) => Ok(text),
        Err(_) => Err(StrError::MalformedUtf8),
    }
}

// laws: unverified -- iterates arbitrary byte slice via slice::Iter::position
/// Validates that every byte in `bytes` is a SCALE boolean (`0` or `1`), returning the validated
/// slice.
pub fn validate_bools(bytes: &[u8]) -> Result<&[u8], ElementsError> {
    if let Some(index) = bytes.iter().position(|&byte| byte > 1) {
        return Err(ElementsError::InvalidElement { index });
    }
    Ok(bytes)
}

// laws: unverified -- generic iterator parameter over arbitrary Unicode scalar stream
/// Validates that every `u32` in `values` is a Unicode scalar value, returning the count of
/// validated values.
pub fn validate_chars<I: Iterator<Item = u32>>(values: I) -> Result<usize, ElementsError> {
    let mut count: usize = 0;
    for value in values {
        if char::from_u32(value).is_none() {
            return Err(ElementsError::InvalidElement { index: count });
        }
        count = count.saturating_add(1);
    }
    Ok(count)
}

// laws: unverified -- splits mutable output slice and copies byte payload
/// Encodes `bytes` with their length at the front of `output`, and returns the number of bytes
/// written.
pub fn encode_bytes_into(bytes: &[u8], output: &mut [u8]) -> Result<usize, SequenceEncodeError> {
    let Ok(len) = byte_len::<u8>(bytes.len()) else { return Err(SequenceEncodeError::TooLong) };
    let Some((target, _)) = output.split_at_mut_checked(len) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    let payload = write_length(bytes.len(), target)?;
    let Some((slot, _)) = payload.split_at_mut_checked(bytes.len()) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    #[expect(clippy::disallowed_methods, reason = "slot was cut to bytes.len() above")]
    slot.copy_from_slice(bytes);
    Ok(len)
}

/// Writes the compact `length` at the front of `target`, and returns the bytes after it.
fn write_length(length: usize, target: &mut [u8]) -> Result<&mut [u8], SequenceEncodeError> {
    let Ok(wide) = u128::try_from(length) else { return Err(SequenceEncodeError::TooLong) };
    let Ok(prefix) = compact::encode_into(wide, target) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    let Some((_, payload)) = target.split_at_mut_checked(prefix) else {
        return Err(SequenceEncodeError::OutputTooSmall);
    };
    Ok(payload)
}

// laws: unverified -- delegates to compact::decode which splits slice prefix
/// Decodes a sequence length in the `u32` domain from the front of `input`.
pub fn decode_length(input: &[u8]) -> Result<(usize, &[u8]), CompactError> {
    let (length, rest) = compact::decode::<u32>(input)?;
    Ok((cast::widen_u32_to_usize(length), rest))
}

// laws: unverified -- splits input slice via compact::decode and split_at_checked
/// Decodes a sequence of `element_bytes`-wide elements from the front of `input`, returning its
/// element count and raw wire bytes with the remaining bytes.
pub fn decode_raw(
    input: &[u8],
    element_bytes: usize,
) -> Result<(RawSequence<'_>, &[u8]), SequenceError> {
    let (count, rest) = decode_length(input).map_err(SequenceError::MalformedLength)?;
    let Some(byte_count) = count.checked_mul(element_bytes) else {
        return Err(SequenceError::UnexpectedEnd);
    };
    let Some((payload, after)) = rest.split_at_checked(byte_count) else {
        return Err(SequenceError::UnexpectedEnd);
    };
    Ok((RawSequence { count, payload }, after))
}

// laws: unverified -- generic Primitive parameter and slice splitting
/// Decodes a sequence of fixed-width elements from the front of `input`, and returns its
/// elements with the rest.
pub fn decode<T: Primitive>(input: &[u8]) -> Result<(Elements<'_, T>, &[u8]), SequenceError> {
    let (length, rest) = decode_length(input).map_err(SequenceError::MalformedLength)?;
    let (wires, _) = T::wires(rest);
    let Some((elements, _)) = wires.split_at_checked(length) else {
        return Err(SequenceError::UnexpectedEnd);
    };
    let Some((_, after)) = rest.split_at_checked(size_of_val(elements)) else {
        return Err(SequenceError::UnexpectedEnd);
    };
    Ok((Elements { wires: elements.iter() }, after))
}

// laws: unverified -- delegates to decode and validate_bools over slices
/// Decodes a sequence of booleans, each a byte of 0 or 1, from the front of `input`.
pub fn decode_bools(input: &[u8]) -> Result<(BoolElements<'_>, &[u8]), ElementsError> {
    let (elements, rest) = decode::<u8>(input)?;
    let validated = validate_bools(elements.wires().as_flattened())?;
    Ok((BoolElements { bytes: validated.iter() }, rest))
}

// laws: unverified -- delegates to decode and validate_chars over slices
/// Decodes a sequence of Unicode scalar values, each a little-endian `u32`, from the front of
/// `input`.
pub fn decode_chars(input: &[u8]) -> Result<(CharElements<'_>, &[u8]), ElementsError> {
    let (elements, rest) = decode::<u32>(input)?;
    let _ = validate_chars(elements.clone())?;
    Ok((CharElements { wires: elements.wires().iter() }, rest))
}

// laws: unverified -- splits byte sequence via decode_length and split_at_checked
/// Decodes a byte sequence from the front of `input`, and returns its bytes with the rest.
pub fn decode_bytes(input: &[u8]) -> Result<(&[u8], &[u8]), SequenceError> {
    let (length, rest) = decode_length(input).map_err(SequenceError::MalformedLength)?;
    let Some(split) = rest.split_at_checked(length) else {
        return Err(SequenceError::UnexpectedEnd);
    };
    Ok(split)
}

// laws: unverified -- delegates to decode_bytes and core::str::from_utf8
/// Decodes a UTF-8 string from the front of `input`, and returns it with the rest.
pub fn decode_str(input: &[u8]) -> Result<(&str, &[u8]), StrError> {
    let (bytes, rest) = decode_bytes(input).map_err(StrError::MalformedSequence)?;
    let text = validate_str(bytes)?;
    Ok((text, rest))
}

#[cfg(test)]
mod tests {
    use core::iter;

    use testing::SplitMix64;

    use super::*;

    /// One more than the largest SCALE sequence length.
    const TOO_LONG: usize = 1 << 32;

    #[test]
    fn byte_length_overflow_fails_before_writing() {
        assert_eq!(byte_len::<u8>(TOO_LONG), Err(LengthError::TooLong));
        assert_eq!(byte_len::<u8>(TOO_LONG - 1), Ok(5 + TOO_LONG - 1));
        let mut output = [0xA5_u8; 8];
        assert_eq!(
            encode_into(iter::repeat_n(0_u16, TOO_LONG), &mut output),
            Err(SequenceEncodeError::TooLong)
        );
        assert_eq!(output, [0xA5; 8]);
        assert_eq!(byte_len::<[u8; 32]>(usize::MAX / 2), Err(LengthError::TooLong));
    }

    #[test]
    fn fixed_sequences_round_trip_and_count_what_they_write() {
        let values = [1_u32, 2];
        assert_eq!(byte_len::<u32>(values.len()), Ok(9));
        let mut buffer = [0_u8; 9];
        assert_eq!(encode_into(values.into_iter(), &mut buffer), Ok(9));
        assert_eq!(buffer, [0x08, 1, 0, 0, 0, 2, 0, 0, 0]);
        let Ok((elements, rest)) = decode::<u32>(&buffer) else { panic!("the sequence decodes") };
        assert_eq!(elements.len(), 2);
        assert!(elements.eq(values));
        assert_eq!(rest, &[]);
    }

    #[test]
    fn fixed_sequences_of_wide_carriers_keep_their_bytes() {
        let values = [[0x11_u8; 16], [0x22; 16]];
        let mut buffer = [0_u8; 33];
        assert_eq!(encode_into(values.into_iter(), &mut buffer), Ok(33));
        let Ok((elements, rest)) = decode::<[u8; 16]>(&buffer) else {
            panic!("the sequence decodes")
        };
        assert!(elements.eq(values));
        assert_eq!(rest, &[]);
    }

    #[test]
    fn wire_forms_encode_as_their_values_and_decode_back() {
        let values = [[0x11_u8; 32], [0x22; 32], [0x33; 32]];
        let mut by_value = [0_u8; 97];
        let mut by_wire = [0xA5_u8; 97];
        assert_eq!(encode_into(values.into_iter(), &mut by_value), Ok(97));
        assert_eq!(encode_wires_into::<[u8; 32]>(&values, &mut by_wire), Ok(97));
        assert_eq!(by_wire, by_value);
        let Ok((mut elements, rest)) = decode::<[u8; 32]>(&by_wire) else {
            panic!("the sequence decodes")
        };
        assert_eq!((elements.wires(), rest), (&values[..], &[][..]));
        assert_eq!(elements.next(), Some([0x11; 32]));
        assert_eq!(elements.wires(), &values[1..]);
        let mut short = [0xA5_u8; 96];
        assert_eq!(
            encode_wires_into::<[u8; 32]>(&values, &mut short),
            Err(SequenceEncodeError::OutputTooSmall)
        );
        assert_eq!(short, [0xA5; 96]);
    }

    #[test]
    fn fixed_sequence_encoding_into_a_short_output_writes_nothing() {
        let mut output = [0xA5_u8; 8];
        assert_eq!(
            encode_into([1_u32, 2].into_iter(), &mut output),
            Err(SequenceEncodeError::OutputTooSmall)
        );
        assert_eq!(output, [0xA5; 8]);
        assert_eq!(
            encode_bytes_into(b"hello", &mut output[..5]),
            Err(SequenceEncodeError::OutputTooSmall)
        );
        assert_eq!(output, [0xA5; 8]);
    }

    #[test]
    fn fixed_sequence_validation_rejects_invalid_elements() {
        assert_eq!(
            decode_bools(&[0x08, 1, 2]).map(|(_, rest)| rest),
            Err(ElementsError::InvalidElement { index: 1 })
        );
        assert_eq!(
            decode_bools(&[0x08, 1]).map(|(_, rest)| rest),
            Err(ElementsError::MalformedSequence(SequenceError::UnexpectedEnd))
        );
        let Ok((bools, after)) = decode_bools(&[0x08, 1, 0, 9]) else {
            panic!("two booleans decode")
        };
        assert!(bools.eq([true, false]));
        assert_eq!(after, &[9]);
        let surrogate = [0x04, 0x00, 0xD8, 0x00, 0x00];
        assert_eq!(
            decode_chars(&surrogate).map(|(_, rest)| rest),
            Err(ElementsError::InvalidElement { index: 0 })
        );
        let beyond = [0x08, 0x41, 0, 0, 0, 0x00, 0x00, 0x11, 0x00];
        assert_eq!(
            decode_chars(&beyond).map(|(_, rest)| rest),
            Err(ElementsError::InvalidElement { index: 1 })
        );
        let Ok((chars, _)) = decode_chars(&[0x04, 0xFF, 0xFF, 0x10, 0x00]) else {
            panic!("U+10FFFF decodes")
        };
        assert!(chars.eq(['\u{10FFFF}']));
    }

    #[test]
    fn every_byte_is_judged_as_a_boolean_element() {
        for byte in 0..=u8::MAX {
            let input = [0x04, byte];
            let result = decode_bools(&input).map(|(_, rest)| rest);
            if byte <= 1 {
                assert_eq!(result, Ok(&[][..]));
            } else {
                assert_eq!(result, Err(ElementsError::InvalidElement { index: 0 }));
            }
        }
    }

    #[test]
    fn bytes_round_trip() {
        let mut buffer = [0_u8; 16];
        assert_eq!(encode_bytes_into(b"hello", &mut buffer), Ok(6));
        assert_eq!(buffer.get(..6), Some(&[0x14, b'h', b'e', b'l', b'l', b'o'][..]));
        assert_eq!(decode_bytes(buffer.get(..6).unwrap_or(&[])), Ok((&b"hello"[..], &[][..])));
        assert_eq!(decode_str(buffer.get(..7).unwrap_or(&[])), Ok(("hello", &[0][..])));
    }

    #[test]
    fn decode_length_permits_zero_sized_sequence_elements() {
        assert_eq!(decode_length(&[0x10]), Ok((4, &[][..])));
    }

    #[test]
    fn byte_sequences_reject_large_missing_payloads() {
        for length in [0xFFFF_FFFA_u32, 0xFFFF_FFFB, 0xFFFF_FFFE, 0xFFFF_FFFF] {
            let [low, second, third, high] = length.to_le_bytes();
            let input = [0x03, low, second, third, high];
            assert_eq!(decode_bytes(&input), Err(SequenceError::UnexpectedEnd));
            assert_eq!(
                decode::<[u8; 32]>(&input).map(|(_, rest)| rest),
                Err(SequenceError::UnexpectedEnd)
            );
        }
    }

    #[test]
    fn a_non_canonical_length_is_a_malformed_length() {
        assert_eq!(
            decode_bytes(&[0x01, 0x00]),
            Err(SequenceError::MalformedLength(CompactError::NonMinimal))
        );
        assert_eq!(
            decode_str(&[]),
            Err(StrError::MalformedSequence(SequenceError::MalformedLength(
                CompactError::UnexpectedEnd
            )))
        );
    }

    #[test]
    fn strings_reject_invalid_utf8() {
        assert_eq!(decode_str(&[0x04, 0xFF]), Err(StrError::MalformedUtf8));
    }

    #[test]
    fn sequence_lengths_enforce_the_compact_u32_wire_domain() {
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let Ok(maximum_len) = compact::encode_into(u128::from(u32::MAX), &mut buffer) else {
            panic!("fits")
        };
        let maximum = buffer.get(..maximum_len).unwrap_or(&[]);
        assert_eq!(decode_length(maximum), Ok((cast::widen_u32_to_usize(u32::MAX), &[][..])));
        let Ok(beyond_len) = compact::encode_into(u128::from(u32::MAX) + 1, &mut buffer) else {
            panic!("fits")
        };
        assert_eq!(
            decode_length(buffer.get(..beyond_len).unwrap_or(&[])),
            Err(CompactError::ValueTooLarge)
        );
    }

    #[test]
    fn random_byte_sequences_decode_canonically_or_fail() {
        let mut random = SplitMix64::new(0x5E9E_0000_0000_0001);
        for _ in 0..10_000_u32 {
            let mut buffer = [0_u8; 24];
            for byte in &mut buffer {
                *byte = random.draw().to_le_bytes()[0];
            }
            if let Some(first) = buffer.first_mut() {
                *first &= 0x7F;
            }
            let len = usize::try_from(random.draw().checked_rem(25).unwrap_or(0)).unwrap_or(0);
            let input = buffer.get(..len).unwrap_or(&[]);
            if let Ok((bytes, rest)) = decode_bytes(input) {
                let consumed = len - rest.len();
                let mut output = [0_u8; 24];
                assert_eq!(encode_bytes_into(bytes, &mut output), Ok(consumed));
                assert_eq!(output.get(..consumed), input.get(..consumed));
            }
        }
    }
}

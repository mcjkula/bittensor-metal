//! Recursive Length Prefix: the canonical framing of byte strings and lists.
//!
//! A decoder reads one item and returns it with the unread rest, so a caller walks a list by
//! decoding its payload item by item. Traversal is caller-driven and has no depth limit; each
//! item is checked for canonical framing when it is read.

use core::error::Error;
use core::{fmt, slice};

/// Largest payload of a short string or list, whose length the first byte holds.
const MAX_SHORT_PAYLOAD_BYTES: usize = 55;

/// Largest first byte of a single byte below 0x80, which is its own encoding.
const MAX_SINGLE_BYTE: u8 = 0x7F;

/// First byte of a short string.
const SHORT_BYTES_BASE: u8 = 0x80;

/// Largest first byte of a short string.
const MAX_SHORT_BYTES: u8 = 0xB7;

/// First byte of a long string whose length takes one byte.
const LONG_BYTES_BASE: u8 = 0xB8;

/// Largest first byte of a long string.
const MAX_LONG_BYTES: u8 = 0xBF;

/// First byte of a short list.
const SHORT_LIST_BASE: u8 = 0xC0;

/// Largest first byte of a short list.
const MAX_SHORT_LIST: u8 = 0xF7;

/// First byte of a long list whose length takes one byte.
const LONG_LIST_BASE: u8 = 0xF8;

/// Bytes of a `usize`, the widest length a long form may declare.
const LENGTH_BYTES: usize = size_of::<usize>();

/// Bytes of the longest prefix: the first byte and a `usize` length.
pub const MAX_PREFIX_BYTES: usize = 1 + LENGTH_BYTES;

/// One decoded item: a byte string or a list, with its payload.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Item<'input> {
    /// A byte string and its bytes.
    Bytes(&'input [u8]),
    /// A list and the encodings of its items; they are checked when they are decoded.
    List(&'input [u8]),
}

/// Reasons bytes are not one canonical item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// A long form declares a length wider than a `usize`.
    LengthOverflow,
    /// The framing is truncated, non-minimal, or followed by bytes that belong to no item.
    Malformed,
}

impl fmt::Display for DecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::LengthOverflow => "RLP length prefix exceeds usize",
            Self::Malformed => "RLP item framing is malformed or non-canonical",
        })
    }
}

impl Error for DecodeError {}

/// Reasons an encoded length is not measured.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MeasureError {
    /// The prefix and the payload together exceed a `usize`.
    LengthOverflow,
}

impl fmt::Display for MeasureError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::LengthOverflow => "RLP encoded length exceeds usize",
        })
    }
}

impl Error for MeasureError {}

/// The prefix of one string or list: its first byte, then its big-endian length when the
/// payload is long.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Prefix {
    /// The prefix bytes, followed by zeros.
    bytes: [u8; MAX_PREFIX_BYTES],
    /// Number of prefix bytes, at most [`MAX_PREFIX_BYTES`].
    len: u8,
}

impl Prefix {
    // laws: unverified -- slices fixed prefix buffer to runtime byte length
    /// The bytes of the prefix.
    #[must_use]
    pub fn as_bytes(&self) -> &[u8] {
        self.bytes.get(..usize::from(self.len)).unwrap_or(&[])
    }

    /// Number of bytes of the prefix.
    #[must_use]
    pub fn len(self) -> usize {
        usize::from(self.len)
    }

    /// Whether the prefix has no byte: a single byte below 0x80 is its own encoding.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.len == 0
    }

    /// The prefix of a short or long form whose payload holds `payload_len` bytes.
    fn short_or_long(short_base: u8, long_base: u8, payload_len: usize) -> Self {
        if let Ok(short) = u8::try_from(payload_len)
            && payload_len <= MAX_SHORT_PAYLOAD_BYTES
        {
            let mut bytes = [0_u8; MAX_PREFIX_BYTES];
            let [first, ..] = &mut bytes;
            // reason: both short bases have no bit below 0x40, and a short length is below 0x40.
            *first = short_base | short;
            return Self { bytes, len: 1 };
        }
        Self::long(long_base, payload_len)
    }

    /// The prefix of a long form: `long_base` plus the count of length bytes, then the
    /// significant big-endian bytes of `payload_len`.
    fn long(long_base: u8, payload_len: usize) -> Self {
        let total_bytes = usize::BITS / u8::BITS;
        let leading = (payload_len.leading_zeros() / u8::BITS).min(total_bytes.saturating_sub(1));
        let shifted = payload_len.wrapping_shl(leading.saturating_mul(u8::BITS));
        let count = u8::try_from(total_bytes.saturating_sub(leading)).unwrap_or(1);
        let first = long_base.saturating_add(count);
        Self { bytes: pack_long_bytes(first, shifted), len: count.saturating_add(1) }
    }
}

/// Packs the long-form prefix byte and significant big-endian length bytes into a prefix buffer.
#[cfg(target_pointer_width = "32")]
const fn pack_long_bytes(first: u8, shifted: usize) -> [u8; MAX_PREFIX_BYTES] {
    let [b0, b1, b2, b3] = shifted.to_be_bytes();
    [first, b0, b1, b2, b3]
}

/// Packs the long-form prefix byte and significant big-endian length bytes into a prefix buffer.
#[cfg(target_pointer_width = "64")]
const fn pack_long_bytes(first: u8, shifted: usize) -> [u8; MAX_PREFIX_BYTES] {
    let [b0, b1, b2, b3, b4, b5, b6, b7] = shifted.to_be_bytes();
    [first, b0, b1, b2, b3, b4, b5, b6, b7]
}

/// The prefix of a list whose payload holds `payload_len` bytes.
#[must_use]
pub fn list_prefix(payload_len: usize) -> Prefix {
    Prefix::short_or_long(SHORT_LIST_BASE, MAX_SHORT_LIST, payload_len)
}

/// The prefix of the byte string `payload`; empty for a single byte below 0x80.
#[must_use]
pub fn bytes_prefix(payload: &[u8]) -> Prefix {
    // reason: a single byte below 0x80 is its own canonical RLP encoding.
    if let [byte] = payload
        && *byte <= MAX_SINGLE_BYTE
    {
        return Prefix { bytes: [0; MAX_PREFIX_BYTES], len: 0 };
    }
    Prefix::short_or_long(SHORT_BYTES_BASE, MAX_SHORT_BYTES, payload.len())
}

/// Bytes of the encoding of the byte string `payload`.
pub fn encoded_bytes_len(payload: &[u8]) -> Result<usize, MeasureError> {
    if let [byte] = payload
        && *byte <= MAX_SINGLE_BYTE
    {
        return Ok(1);
    }
    encoded_payload_len(payload.len())
}

/// Bytes of the encoding of a list whose payload holds `payload_len` bytes.
pub fn encoded_list_len(payload_len: usize) -> Result<usize, MeasureError> {
    encoded_payload_len(payload_len)
}

// laws: unverified -- splits RLP input slice via core::slice::split_first
/// Decodes `input` as exactly one item.
pub fn decode(input: &[u8]) -> Result<Item<'_>, DecodeError> {
    let (item, rest) = decode_item(input)?;
    if !rest.is_empty() {
        return Err(DecodeError::Malformed);
    }
    Ok(item)
}

// laws: unverified -- splits RLP input slice via core::slice::split_first
/// Decodes the item at the front of `input`, and returns it with the bytes after it.
pub fn decode_item(input: &[u8]) -> Result<(Item<'_>, &[u8]), DecodeError> {
    let (first, after_first) = input.split_first().ok_or(DecodeError::Malformed)?;
    match *first {
        0..=MAX_SINGLE_BYTE => Ok((Item::Bytes(slice::from_ref(first)), after_first)),
        SHORT_BYTES_BASE..=MAX_SHORT_BYTES => {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "the arm holds the byte at or above the base"
            )]
            let length = usize::from(*first - SHORT_BYTES_BASE);
            let (payload, rest) =
                after_first.split_at_checked(length).ok_or(DecodeError::Malformed)?;
            if let [byte] = payload
                && *byte <= MAX_SINGLE_BYTE
            {
                return Err(DecodeError::Malformed);
            }
            Ok((Item::Bytes(payload), rest))
        }
        LONG_BYTES_BASE..=MAX_LONG_BYTES => {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "the arm holds the byte above the base"
            )]
            let length_len = *first - MAX_SHORT_BYTES;
            let (payload, rest) = long_payload(after_first, length_len)?;
            Ok((Item::Bytes(payload), rest))
        }
        SHORT_LIST_BASE..=MAX_SHORT_LIST => {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "the arm holds the byte at or above the base"
            )]
            let length = usize::from(*first - SHORT_LIST_BASE);
            let (payload, rest) =
                after_first.split_at_checked(length).ok_or(DecodeError::Malformed)?;
            Ok((Item::List(payload), rest))
        }
        LONG_LIST_BASE..=u8::MAX => {
            #[expect(
                clippy::arithmetic_side_effects,
                reason = "the arm holds the byte above the base"
            )]
            let length_len = *first - MAX_SHORT_LIST;
            let (payload, rest) = long_payload(after_first, length_len)?;
            Ok((Item::List(payload), rest))
        }
    }
}

/// The payload of a long form whose length takes `length_len` bytes at the front of
/// `after_first`, and the bytes after it.
fn long_payload(after_first: &[u8], length_len: u8) -> Result<(&[u8], &[u8]), DecodeError> {
    let length_len = usize::from(length_len);
    let (length_bytes, after_length) =
        after_first.split_at_checked(length_len).ok_or(DecodeError::Malformed)?;
    if length_bytes.first() == Some(&0) {
        return Err(DecodeError::Malformed);
    }
    if length_len > LENGTH_BYTES {
        return Err(DecodeError::LengthOverflow);
    }
    let mut length: usize = 0;
    for byte in length_bytes {
        // reason: at most LENGTH_BYTES bytes are shifted in, checked above, so no bit is lost.
        length = (length << u8::BITS) | usize::from(*byte);
    }
    if length <= MAX_SHORT_PAYLOAD_BYTES {
        return Err(DecodeError::Malformed);
    }
    after_length.split_at_checked(length).ok_or(DecodeError::Malformed)
}

/// Bytes of the encoding of a payload of `length` bytes: the payload, the first byte and, for
/// a long payload, the significant bytes of its length.
fn encoded_payload_len(length: usize) -> Result<usize, MeasureError> {
    let length_bytes = if length <= MAX_SHORT_PAYLOAD_BYTES {
        0
    } else {
        usize::try_from(length.bit_width().div_ceil(u8::BITS)).unwrap_or(LENGTH_BYTES)
    };
    length
        .checked_add(length_bytes)
        .and_then(|sum| sum.checked_add(1))
        .ok_or(MeasureError::LengthOverflow)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;
    use crate::tests;

    /// Decodes `input` and every item below it, and fails at the first malformed one.
    fn decode_all(input: &[u8]) -> Result<(), DecodeError> {
        let mut open = Vec::from([decode(input)?]);
        while let Some(item) = open.pop() {
            let Item::List(payload) = item else { continue };
            let mut rest = payload;
            while !rest.is_empty() {
                let (child, after) = decode_item(rest)?;
                open.push(child);
                rest = after;
            }
        }
        Ok(())
    }

    #[test]
    fn malformed_framing_is_rejected() {
        assert_eq!(decode(&[]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0x81, 0x00]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0xB8, 0x01, 0x00]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0x82, 0x01]), Err(DecodeError::Malformed));
        assert_eq!(decode_all(&[0xC2, 0xC1, 0x81]), Err(DecodeError::Malformed));
        assert_eq!(decode_all(&[0xC2, 0x81, 0x00]), Err(DecodeError::Malformed));
        assert_eq!(decode_all(&[0xC0, 0x80]), Err(DecodeError::Malformed));
    }

    #[test]
    fn a_single_low_byte_decodes_as_bytes_and_never_as_a_list() {
        assert_eq!(decode(&[0x01]), Ok(Item::Bytes(&[0x01])));
    }

    #[test]
    fn lengths_wider_than_a_usize_overflow() {
        let encoded = [1_u8; 1 + LENGTH_BYTES];
        let wider = u8::try_from(LENGTH_BYTES + 1).unwrap();
        assert_eq!(long_payload(&encoded, wider), Err(DecodeError::LengthOverflow));
        assert_eq!(long_payload(&encoded[..LENGTH_BYTES], wider), Err(DecodeError::Malformed));
        let mut leading_zero = [1_u8; 1 + LENGTH_BYTES];
        leading_zero[0] = 0;
        assert_eq!(long_payload(&leading_zero, wider), Err(DecodeError::Malformed));
    }

    #[test]
    fn a_length_of_usize_width_is_read_and_its_payload_is_missing() {
        let encoded = [0xFF_u8; LENGTH_BYTES];
        let widest = u8::try_from(LENGTH_BYTES).unwrap();
        assert_eq!(long_payload(&encoded, widest), Err(DecodeError::Malformed));
    }

    #[test]
    fn prefix_carriers_initialize_unused_bytes() {
        let raw = bytes_prefix(&[1]);
        assert_eq!(raw.len, 0);
        assert_eq!(raw.bytes, [0; MAX_PREFIX_BYTES]);
        assert!(raw.is_empty());

        let empty_list = list_prefix(0);
        assert_eq!(empty_list.len(), 1);
        assert_eq!(empty_list.bytes[0], 0xC0);
        assert!(empty_list.bytes[1..].iter().all(|byte| *byte == 0));
    }

    #[test]
    fn long_prefixes_write_the_significant_length_bytes() {
        assert_eq!(list_prefix(56).as_bytes(), [0xF8, 56]);
        assert_eq!(list_prefix(0x0102).as_bytes(), [0xF9, 1, 2]);
        assert_eq!(bytes_prefix(&[0; 55]).as_bytes(), [0xB7]);
        assert_eq!(bytes_prefix(&[0; 56]).as_bytes(), [0xB8, 56]);
        assert_eq!(bytes_prefix(&[0x80]).as_bytes(), [0x81]);
        assert_eq!(bytes_prefix(&[]).as_bytes(), [0x80]);
        let widest = list_prefix(usize::MAX);
        assert_eq!(widest.len(), MAX_PREFIX_BYTES);
        assert_eq!(widest.as_bytes()[1..], [0xFF; LENGTH_BYTES]);
    }

    #[test]
    fn encoded_lengths_count_the_prefix_and_overflow_at_the_top() {
        assert_eq!(encoded_bytes_len(&[0x7F]), Ok(1));
        assert_eq!(encoded_bytes_len(&[0x80]), Ok(2));
        assert_eq!(encoded_list_len(55), Ok(56));
        assert_eq!(encoded_list_len(56), Ok(58));
        assert_eq!(encoded_list_len(usize::MAX - 1 - LENGTH_BYTES), Ok(usize::MAX));
        assert_eq!(encoded_list_len(usize::MAX - LENGTH_BYTES), Err(MeasureError::LengthOverflow));
    }

    #[test]
    fn the_iterative_reader_has_no_artificial_nesting_domain() {
        let encoded: [u8; 271] = tests::hex(
            "f9010cf90109f90106f90103f90100f8fef8fcf8faf8f8f8f6f8f4f8f2f8f0f8eef8ecf8eaf8e8f8e6f8e4f8e2f8e0f8def8dcf8daf8d8f8d6f8d4f8d2f8d0f8cef8ccf8caf8c8f8c6f8c4f8c2f8c0f8bef8bcf8baf8b8f8b6f8b4f8b2f8b0f8aef8acf8aaf8a8f8a6f8a4f8a2f8a0f89ef89cf89af898f896f894f892f890f88ef88cf88af888f886f884f882f880f87ef87cf87af878f876f874f872f870f86ef86cf86af868f866f864f862f860f85ef85cf85af858f856f854f852f850f84ef84cf84af848f846f844f842f840f83ef83cf83af838f7f6f5f4f3f2f1f0efeeedecebeae9e8e7e6e5e4e3e2e1e0dfdedddcdbdad9d8d7d6d5d4d3d2d1d0cfcecdcccbcac9c8c7c6c5c4c3c2c180",
        );
        let mut item = decode(&encoded).unwrap();
        for _ in 0..160_u32 {
            let Item::List(payload) = item else { panic!("every level is a list") };
            let (child, rest) = decode_item(payload).unwrap();
            assert_eq!(rest, []);
            item = child;
        }
        assert_eq!(item, Item::Bytes(&[]));
    }

    #[test]
    fn long_lengths_reject_nonminimal_framing_and_truncation() {
        assert_eq!(decode(&[0xF8, 0x01, 0x80]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0xB8, 0x38]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0xF8, 0x38]), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0x80, 0x00]), Err(DecodeError::Malformed));
        let mut bytes = [0x80_u8; 59];
        bytes[0] = 0xB9;
        bytes[1] = 0x00;
        bytes[2] = 0x38;
        assert_eq!(decode(&bytes), Err(DecodeError::Malformed));
        bytes[0] = 0xF9;
        assert_eq!(decode(&bytes), Err(DecodeError::Malformed));
        assert_eq!(decode(&[0xBC]), Err(DecodeError::Malformed));
        let mut five_byte_leading_zero = [0x80_u8; 62];
        five_byte_leading_zero[0] = 0xBC;
        five_byte_leading_zero[1] = 0x00;
        five_byte_leading_zero[2] = 0x00;
        five_byte_leading_zero[3] = 0x00;
        five_byte_leading_zero[4] = 0x00;
        five_byte_leading_zero[5] = 0x38;
        assert_eq!(decode(&five_byte_leading_zero), Err(DecodeError::Malformed));
    }

    #[test]
    fn iterative_descendants_retain_canonicality() {
        let encoded: [u8; 274] = tests::hex(
            "f9010ff9010cf90109f90106f90103f90100f8fef8fcf8faf8f8f8f6f8f4f8f2f8f0f8eef8ecf8eaf8e8f8e6f8e4f8e2f8e0f8def8dcf8daf8d8f8d6f8d4f8d2f8d0f8cef8ccf8caf8c8f8c6f8c4f8c2f8c0f8bef8bcf8baf8b8f8b6f8b4f8b2f8b0f8aef8acf8aaf8a8f8a6f8a4f8a2f8a0f89ef89cf89af898f896f894f892f890f88ef88cf88af888f886f884f882f880f87ef87cf87af878f876f874f872f870f86ef86cf86af868f866f864f862f860f85ef85cf85af858f856f854f852f850f84ef84cf84af848f846f844f842f840f83ef83cf83af838f7f6f5f4f3f2f1f0efeeedecebeae9e8e7e6e5e4e3e2e1e0dfdedddcdbdad9d8d7d6d5d4d3d2d1d0cfcecdcccbcac9c8c7c6c5c4c3c28100",
        );
        let mut item = decode(&encoded).unwrap();
        for _ in 0..159_u32 {
            let Item::List(payload) = item else { panic!("every level is a list") };
            let (child, rest) = decode_item(payload).unwrap();
            assert_eq!(rest, []);
            item = child;
        }
        let Item::List(payload) = item else { panic!("the last level is a list") };
        assert_eq!(decode_item(payload), Err(DecodeError::Malformed));
    }
}

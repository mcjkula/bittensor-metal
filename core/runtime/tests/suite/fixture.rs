//! The opened metadata fixtures, the hex text of the vectors, and byte edits of a fixture.

use core::str;

use bittensor_metadata::decode::census;
use bittensor_metadata::decode::open::Metadata;
use bittensor_scale::compact;

/// Bytes of an implicit value of the spec-432 transaction extensions.
pub(crate) const IMPLICIT_BYTES: usize = 73;

/// The explicit values of the captured transaction: mortal era, nonce, no tip, no metadata hash.
pub(crate) const EXTENSION: [u8; 8] = [0x26, 0x00, 0xB6, 0xE0, 0x01, 0x00, 0x00, 0x00];

/// The bytes of the hex text `text`.
pub(crate) fn bytes(text: &str) -> Vec<u8> {
    let (pairs, rest) = text.as_bytes().as_chunks::<2>();
    assert!(rest.is_empty(), "hex text holds whole bytes");
    pairs
        .iter()
        .map(|pair| u8::from_str_radix(str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// The bytes of the hex text `text`, which holds exactly `N` of them.
pub(crate) fn array<const N: usize>(text: &str) -> [u8; N] {
    <[u8; N]>::try_from(bytes(text)).unwrap()
}

/// A workspace large enough for `encoded`.
pub(crate) fn workspace(encoded: &[u8]) -> Vec<u8> {
    vec![0_u8; census::workspace_len(encoded).unwrap()]
}

/// Opens `encoded` in `workspace`.
pub(crate) fn open<'bytes>(encoded: &'bytes [u8], workspace: &'bytes mut [u8]) -> Metadata<'bytes> {
    Metadata::init(encoded, workspace).unwrap()
}

/// The compact encoding of `value`.
pub(crate) fn compact_bytes(value: u128) -> Vec<u8> {
    let mut encoded = [0_u8; compact::MAX_ENCODED_BYTES];
    let len = compact::encode_into(value, &mut encoded).unwrap();
    Vec::from(&encoded[..len])
}

/// The offset of the first occurrence of `needle` at or after `from` in `haystack`.
pub(crate) fn position(haystack: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    (from..haystack.len()).find(|&start| haystack[start..].starts_with(needle))
}

/// `encoded` with the occurrence of `original` at `start` replaced by `changed`.
pub(crate) fn replaced_at(
    encoded: &[u8],
    start: usize,
    original: &[u8],
    changed: &[u8],
) -> Vec<u8> {
    let end = start.checked_add(original.len()).unwrap();
    assert_eq!(&encoded[start..end], original);
    [&encoded[..start], changed, &encoded[end..]].concat()
}

/// `encoded` with every non-overlapping occurrence of `original` replaced by `changed` of the
/// same length, and the number of occurrences.
pub(crate) fn replaced(encoded: &[u8], original: &[u8], changed: &[u8]) -> (Vec<u8>, usize) {
    assert_eq!(original.len(), changed.len());
    let mut edited = Vec::from(encoded);
    let mut count = 0_usize;
    let mut from = 0_usize;
    while let Some(start) = position(&edited, original, from) {
        edited = replaced_at(&edited, start, original, changed);
        count = count.checked_add(1).unwrap();
        from = start.checked_add(changed.len()).unwrap();
    }
    (edited, count)
}

/// The implicit transaction extension values for `spec_version`, `genesis_hash`, and
/// `checkpoint_hash`.
pub(crate) fn implicit(
    spec_version: u32,
    genesis_hash: &[u8; 32],
    checkpoint_hash: &[u8; 32],
) -> [u8; IMPLICIT_BYTES] {
    let parts: [&[u8]; 5] =
        [&spec_version.to_le_bytes(), &1_u32.to_le_bytes(), genesis_hash, checkpoint_hash, &[0]];
    <[u8; IMPLICIT_BYTES]>::try_from(parts.concat()).unwrap()
}

//! Storage keys: the hashed prefix of an entry, the hashed parts after it, and the parts read
//! back from a key whose hashers keep them.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;

use crate::decode::QueryError;
use crate::decode::encoding::StorageKeyEncoding;
use crate::decode::open::{Metadata, MetadataView};
use crate::decode::pallet::StorageHasher;
use crate::depth::Depth;
use crate::query;
use crate::value::walk;

/// Bytes of the prefix of every key: the hashed pallet prefix and the hashed entry name.
pub const PREFIX_BYTES: usize = 2 * hash::TWOX_128_BYTES;

/// Bytes of the longest digest a storage hasher writes.
pub const MAX_STORAGE_DIGEST_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Maximum storage key parts cached during pass 1 to avoid a second walk when copying output.
const CACHED_KEY_PARTS: usize = 8;

/// Reasons a hashed key part has no size.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeySizeError {
    /// The digest and the key together overflow the address space.
    LengthOverflow,
}

impl fmt::Display for KeySizeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::LengthOverflow => "hashed storage key length overflows",
        })
    }
}

impl Error for KeySizeError {}

/// Reasons a storage key cannot be read back into its parts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyDecodeError {
    /// The metadata is malformed.
    Malformed,
    /// The key is not a key of the entry.
    MalformedStorageKey,
    /// A hasher of the entry does not keep its part, so the part cannot be read back.
    OpaqueStorageKey,
    /// The output bytes or lengths slice is smaller than the decoded key parts.
    OutputTooSmall {
        /// The parts and bytes required.
        required: Extent,
    },
    /// The pallet has no such storage entry.
    UnknownStorageEntry,
    /// A type id names no type of the registry.
    UnknownType,
}

impl fmt::Display for KeyDecodeError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match *self {
            Self::Malformed => f.write_str("metadata is malformed"),
            Self::MalformedStorageKey => f.write_str("storage key does not match the entry"),
            Self::OpaqueStorageKey => f.write_str("storage key hasher does not keep the key"),
            Self::OutputTooSmall { required } => write!(
                f,
                "output buffer is smaller than the required {} parts and {} bytes",
                required.count, required.bytes,
            ),
            Self::UnknownStorageEntry => f.write_str("pallet has no such storage entry"),
            Self::UnknownType => f.write_str("type id names no registered type"),
        }
    }
}

impl Error for KeyDecodeError {}

/// The parts of a key read back: how many, and their bytes together.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Extent {
    /// Number of parts.
    pub count: usize,
    /// Bytes of all parts.
    pub bytes: usize,
}

// laws: unverified -- derived Debug formats borrowed slices through a trait object
/// Where the parts of a key are copied.
#[derive(Debug)]
pub struct KeyParts<'output> {
    /// The parts, one after another.
    pub bytes: &'output mut [u8],
    /// The length of each part.
    pub lengths: &'output mut [usize],
}

/// Returns the length of the hashed part of `key_len` bytes.
pub const fn hashed_key_len(hasher: StorageHasher, key_len: usize) -> Result<usize, KeySizeError> {
    if !hasher.carries_key() {
        return Ok(hasher.digest_len());
    }
    let Some(size) = hasher.digest_len().checked_add(key_len) else {
        return Err(KeySizeError::LengthOverflow);
    };
    Ok(size)
}

// laws: unverified -- splits mutable byte slice via core::slice::split_at_mut_checked
/// The prefix of every key of the entry `entry` of the pallet `pallet`: the `twox_128` of each
/// name. Constant names give a constant prefix.
pub const fn hashed_key_prefix(pallet: &[u8], entry: &[u8]) -> [u8; PREFIX_BYTES] {
    let mut prefix = [0_u8; PREFIX_BYTES];
    let (mut digests, _) = prefix.as_chunks_mut::<{ hash::TWOX_128_BYTES }>();
    let names: [&[u8]; 2] = [pallet, entry];
    let mut rest = names.as_slice();
    // Bound: each pass consumes one of the 2 names in `names`.
    while let (Some((digest, later)), Some((name, after))) =
        (digests.split_first_mut(), rest.split_first())
    {
        hash::twox_128(name, digest);
        digests = later;
        rest = after;
    }
    prefix
}

// laws: unverified -- splits mutable byte slice via core::slice::split_at_mut_checked
/// Writes the prefix of every key of the entry `entry` of the pallet `pallet` at the front of
/// `output`, or returns `None` when `output` is shorter than [`PREFIX_BYTES`].
pub fn write_hashed_key_prefix(pallet: &[u8], entry: &[u8], output: &mut [u8]) -> Option<usize> {
    let (prefix, _) = output.split_first_chunk_mut::<PREFIX_BYTES>()?;
    *prefix = hashed_key_prefix(pallet, entry);
    Some(PREFIX_BYTES)
}

// laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
/// Writes the hashed part of `key` at the front of `output` and returns its length, or `None`
/// when `output` is shorter.
pub fn write_hashed_key(key: &[u8], hasher: StorageHasher, output: &mut [u8]) -> Option<usize> {
    let digest_len = write_digest(key, hasher, output)?;
    if !hasher.carries_key() {
        return Some(digest_len);
    }
    let end = digest_len.checked_add(key.len())?;
    let slot = output.get_mut(digest_len..end)?;
    // reason: `slot` was cut to the length of `key` just above.
    for (byte, &source) in slot.iter_mut().zip(key) {
        *byte = source;
    }
    Some(end)
}

// laws: unverified -- indexes mutable slice subrange via core::slice::get_mut
/// Writes the digest of `key` at the front of `output` and returns its length, or `None` when
/// `output` is shorter.
pub fn write_digest(key: &[u8], hasher: StorageHasher, output: &mut [u8]) -> Option<usize> {
    let slot = output.get_mut(..hasher.digest_len())?;
    match hasher {
        StorageHasher::Blake2_128 | StorageHasher::Blake2_128Concat => {
            hash::blake2_128_public(key, slot.as_mut_array()?);
        }
        StorageHasher::Blake2_256 => hash::blake2_256_public(key, slot.as_mut_array()?),
        StorageHasher::Twox128 => hash::twox_128(key, slot.as_mut_array()?),
        StorageHasher::Twox256 => hash::twox_256(key, slot.as_mut_array()?),
        StorageHasher::Twox64Concat => hash::twox_64(key, slot.as_mut_array()?),
        StorageHasher::Identity => {}
    }
    Some(hasher.digest_len())
}

// laws: unverified -- indexes slice subrange via core::slice::get
/// Measures the parts of `key`, a key of the entry `entry_name` of the pallet `pallet_name`,
/// without writing to an output buffer.
pub fn measure_key(
    metadata: &Metadata<'_>,
    pallet_name: &[u8],
    entry_name: &[u8],
    key: &[u8],
) -> Result<Extent, KeyDecodeError> {
    measure_key_in_view(&metadata.view(), pallet_name, entry_name, key)
}

// laws: unverified -- indexes slice subrange via core::slice::get
/// Measures the parts of `key` against a compact [`MetadataView`] without writing to an output
/// buffer.
pub fn measure_key_in_view(
    metadata: &MetadataView<'_, '_>,
    pallet_name: &[u8],
    entry_name: &[u8],
    key: &[u8],
) -> Result<Extent, KeyDecodeError> {
    let selected = metadata.storage_key_encoding(pallet_name, entry_name).map_err(looked_up)?;
    let Some(selected) = selected else { return Err(KeyDecodeError::UnknownStorageEntry) };
    decode_parts(metadata, &selected, key, None, None)
}

// laws: unverified -- indexes slice subrange via core::slice::get
/// Reads the parts of `key`, a key of the entry `entry_name` of the pallet `pallet_name`.
///
/// When `output` holds every part, the parts and the length of each are copied there; otherwise
/// nothing is written and [`KeyDecodeError::OutputTooSmall`] reports the required extent.
pub fn decode_key(
    metadata: &Metadata<'_>,
    pallet_name: &[u8],
    entry_name: &[u8],
    key: &[u8],
    output: &mut KeyParts<'_>,
) -> Result<Extent, KeyDecodeError> {
    decode_key_in_view(&metadata.view(), pallet_name, entry_name, key, output)
}

// laws: unverified -- indexes slice subrange via core::slice::get
/// Reads the parts of `key` against a compact [`MetadataView`].
pub fn decode_key_in_view(
    metadata: &MetadataView<'_, '_>,
    pallet_name: &[u8],
    entry_name: &[u8],
    key: &[u8],
    output: &mut KeyParts<'_>,
) -> Result<Extent, KeyDecodeError> {
    let selected = metadata.storage_key_encoding(pallet_name, entry_name).map_err(looked_up)?;
    let Some(selected) = selected else { return Err(KeyDecodeError::UnknownStorageEntry) };
    let mut cached = [(0_usize, 0_usize); CACHED_KEY_PARTS];
    let required = decode_parts(metadata, &selected, key, None, Some(&mut cached))?;
    let Some(bytes) = output.bytes.get_mut(..required.bytes) else {
        return Err(KeyDecodeError::OutputTooSmall { required });
    };
    let Some(lengths) = output.lengths.get_mut(..required.count) else {
        return Err(KeyDecodeError::OutputTooSmall { required });
    };
    if required.count <= CACHED_KEY_PARTS {
        copy_cached_parts(key, &cached, required.count, bytes, lengths)?;
        return Ok(required);
    }
    decode_parts(metadata, &selected, key, Some(KeyParts { bytes, lengths }), None)
}

/// Copies up to [`CACHED_KEY_PARTS`] verified parts directly from `key` without a second walk.
fn copy_cached_parts(
    key: &[u8],
    cached: &[(usize, usize); CACHED_KEY_PARTS],
    count: usize,
    bytes: &mut [u8],
    lengths: &mut [usize],
) -> Result<(), KeyDecodeError> {
    let Some(spans) = cached.get(..count) else { return Err(KeyDecodeError::Malformed) };
    let mut output_offset: usize = 0;
    for (index, &(start, len)) in spans.iter().enumerate() {
        let end = start.checked_add(len).ok_or(KeyDecodeError::Malformed)?;
        let Some(encoded) = key.get(start..end) else { return Err(KeyDecodeError::Malformed) };
        output_offset = copy_part(encoded, output_offset, bytes)?;
        let Some(slot) = lengths.get_mut(index) else { return Err(KeyDecodeError::Malformed) };
        *slot = len;
    }
    Ok(())
}

/// Verifies `key` when `parts` is `None`, otherwise copies its parts there.
fn decode_parts(
    metadata: &MetadataView<'_, '_>,
    selected: &StorageKeyEncoding,
    key: &[u8],
    mut parts: Option<KeyParts<'_>>,
    mut cached: Option<&mut [(usize, usize); CACHED_KEY_PARTS]>,
) -> Result<Extent, KeyDecodeError> {
    let verify = parts.is_none();
    if verify {
        let _: &[u8] = verify_prefix(metadata, selected, key)?;
    }
    if selected.field_count == 0 {
        return Ok(Extent { count: 0, bytes: 0 });
    }
    let hashers = metadata.byte_slice(selected.hashers).map_err(looked_up)?;
    let Some(key_ty) = selected.key_ty else { return Err(KeyDecodeError::Malformed) };
    let mut part_types =
        query::key_fields(metadata, key_ty, hashers.len()).map_err(looked_up)?.iter();
    let mut key_offset = PREFIX_BYTES;
    let mut output_offset: usize = 0;
    for (index, &hasher_index) in hashers.iter().enumerate() {
        let Some(hasher) = StorageHasher::try_from_index(hasher_index) else {
            return Err(KeyDecodeError::Malformed);
        };
        if !hasher.carries_key() {
            return Err(KeyDecodeError::OpaqueStorageKey);
        }
        let rest = key.get(key_offset..).unwrap_or(&[]);
        let Some((digest, after_digest)) = rest.split_at_checked(hasher.digest_len()) else {
            return Err(KeyDecodeError::MalformedStorageKey);
        };
        let Some(Ok(part_ty)) = part_types.next() else { return Err(KeyDecodeError::Malformed) };
        let Ok(size) = walk::encoded_len(metadata, part_ty, after_digest, Depth::ROOT) else {
            return Err(KeyDecodeError::MalformedStorageKey);
        };
        let Some(encoded) = after_digest.get(..size) else {
            return Err(KeyDecodeError::MalformedStorageKey);
        };
        if verify {
            let _: &[u8] = verify_digest(hasher, digest, encoded)?;
        }
        let part_start = key_offset.saturating_add(hasher.digest_len());
        if let Some(spans) = cached.as_deref_mut()
            && let Some(slot) = spans.get_mut(index)
        {
            *slot = (part_start, size);
        }
        if let Some(KeyParts { bytes, lengths }) = parts.as_mut() {
            let _: usize = copy_part(encoded, output_offset, bytes)?;
            let Some(slot) = lengths.get_mut(index) else { return Err(KeyDecodeError::Malformed) };
            *slot = size;
        }
        output_offset = output_offset.saturating_add(size);
        key_offset = part_start.saturating_add(size);
    }
    if verify && key_offset != key.len() {
        return Err(KeyDecodeError::MalformedStorageKey);
    }
    Ok(Extent { count: hashers.len(), bytes: output_offset })
}

/// Checks that `key` begins with the entry's prefix, and is only that when it has no parts, and
/// returns the bytes after the prefix.
fn verify_prefix<'key>(
    metadata: &MetadataView<'_, '_>,
    selected: &StorageKeyEncoding,
    key: &'key [u8],
) -> Result<&'key [u8], KeyDecodeError> {
    let pallet = metadata.byte_slice(selected.prefix).map_err(looked_up)?;
    let entry = metadata.byte_slice(selected.name).map_err(looked_up)?;
    let expected = hashed_key_prefix(pallet, entry);
    let Some((prefix, parts)) = key.split_at_checked(PREFIX_BYTES) else {
        return Err(KeyDecodeError::MalformedStorageKey);
    };
    if prefix != expected || (selected.field_count == 0 && !parts.is_empty()) {
        return Err(KeyDecodeError::MalformedStorageKey);
    }
    Ok(parts)
}

/// Checks the digest of one part a key keeps, and returns the part.
fn verify_digest<'key>(
    hasher: StorageHasher,
    digest: &[u8],
    encoded: &'key [u8],
) -> Result<&'key [u8], KeyDecodeError> {
    let mut expected = [0_u8; hash::BLAKE2_128_BYTES];
    match hasher {
        StorageHasher::Identity => {}
        StorageHasher::Blake2_128Concat => hash::blake2_128_public(encoded, &mut expected),
        StorageHasher::Twox64Concat => {
            let Some((lane, _)) = expected.split_first_chunk_mut::<{ hash::TWOX_64_BYTES }>()
            else {
                return Err(KeyDecodeError::Malformed);
            };
            hash::twox_64(encoded, lane);
        }
        StorageHasher::Blake2_128
        | StorageHasher::Blake2_256
        | StorageHasher::Twox128
        | StorageHasher::Twox256 => return Err(KeyDecodeError::OpaqueStorageKey),
    }
    if expected.get(..digest.len()) != Some(digest) {
        return Err(KeyDecodeError::MalformedStorageKey);
    }
    Ok(encoded)
}

/// Copies one part to `output` at `offset` and returns its end.
fn copy_part(part: &[u8], offset: usize, output: &mut [u8]) -> Result<usize, KeyDecodeError> {
    let end = offset.checked_add(part.len()).ok_or(KeyDecodeError::Malformed)?;
    let Some(slot) = output.get_mut(offset..end) else { return Err(KeyDecodeError::Malformed) };
    // reason: `slot` was cut to the length of `part` just above.
    for (byte, &source) in slot.iter_mut().zip(part) {
        *byte = source;
    }
    Ok(end)
}

/// Maps a failed lookup to a failed key decode.
const fn looked_up(failure: QueryError) -> KeyDecodeError {
    match failure {
        QueryError::Malformed => KeyDecodeError::Malformed,
        QueryError::UnknownType => KeyDecodeError::UnknownType,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every storage hasher, by wire index.
    fn hashers() -> impl Iterator<Item = StorageHasher> {
        (0..7).map(|index| StorageHasher::try_from_index(index).unwrap())
    }

    #[test]
    fn prefix_extent_owns_every_storage_hasher_size() {
        let key = [0xA5_u8; 32];
        for hasher in hashers() {
            let carries_key = matches!(
                hasher,
                StorageHasher::Blake2_128Concat
                    | StorageHasher::Twox64Concat
                    | StorageHasher::Identity
            );
            for key_len in [0, 1, 32] {
                let kept = key_len * usize::from(carries_key);
                let expected = hasher.digest_len() + kept;
                assert_eq!(hashed_key_len(hasher, key_len), Ok(expected));
                let mut bytes = [0_u8; 64];
                assert_eq!(write_hashed_key(&key[..key_len], hasher, &mut bytes), Some(expected));
            }
        }
    }

    #[test]
    fn prefix_and_components_compose_a_storage_key() {
        let mut got = [0_u8; 128];
        let mut written = write_hashed_key_prefix(b"Pallet", b"Entry", &mut got).unwrap();
        written += write_hashed_key(b"one", StorageHasher::Identity, &mut got[written..]).unwrap();
        written +=
            write_hashed_key(b"two", StorageHasher::Twox64Concat, &mut got[written..]).unwrap();
        let mut pallet = [0_u8; 16];
        let mut entry = [0_u8; 16];
        let mut two = [0_u8; 8];
        hash::twox_128(b"Pallet", &mut pallet);
        hash::twox_128(b"Entry", &mut entry);
        hash::twox_64(b"two", &mut two);
        let expected = [&pallet[..], &entry, b"one", &two, b"two"];
        let mut offset = 0;
        for part in expected {
            assert_eq!(&got[offset..offset + part.len()], part);
            offset += part.len();
        }
        assert_eq!(written, offset);
    }

    #[test]
    fn component_length_rejects_overflow() {
        for hasher in [StorageHasher::Blake2_128Concat, StorageHasher::Twox64Concat] {
            assert_eq!(hashed_key_len(hasher, usize::MAX), Err(KeySizeError::LengthOverflow));
        }
    }
}

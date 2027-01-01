//! Canonical Substrate block header decoding, BLAKE2b-256 hashing, and digest iteration.
//!
//! Decodes Substrate headers with 32-byte BLAKE2b-256 hashes and `Compact<u32>` block numbers,
//! rejecting non-canonical compact encodings, unknown digest tags, and trailing bytes.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;
use bittensor_scale::{compact, sequence};

/// Bytes of a Substrate header hash (`parent_hash`, `state_root`, `extrinsics_root`, block hash).
pub const HASH_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Bytes of a consensus, seal, or pre-runtime engine identifier inside a digest item.
pub const ENGINE_ID_BYTES: usize = 4;

/// Digest item tag carrying opaque bytes (`DigestItem::Opaque`).
const DIGEST_OPAQUE: u8 = 0;

/// Digest item tag carrying a consensus engine message (`DigestItem::Consensus`).
const DIGEST_CONSENSUS: u8 = 4;

/// Digest item tag carrying a block seal (`DigestItem::Seal`).
const DIGEST_SEAL: u8 = 5;

/// Digest item tag carrying a pre-runtime message (`DigestItem::PreRuntime`).
const DIGEST_PRE_RUNTIME: u8 = 6;

/// Digest item tag marking a runtime environment update (`DigestItem::RuntimeEnvironmentUpdated`).
const DIGEST_RUNTIME_ENVIRONMENT_UPDATED: u8 = 8;

/// Why a Substrate header encoding is rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeaderError {
    /// Header bytes are truncated, non-canonical, or carry an unknown digest tag.
    Malformed,
    /// Complete header bytes are followed by unconsumed trailing input.
    UnexpectedTrailingBytes,
}

impl fmt::Display for HeaderError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "substrate block header is malformed",
            Self::UnexpectedTrailingBytes => "substrate block header has trailing bytes",
        })
    }
}

impl Error for HeaderError {}

/// One validated Substrate header digest item borrowing the encoded header bytes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestItem<'bytes> {
    /// Opaque digest payload (tag `0`).
    Opaque(&'bytes [u8]),
    /// Consensus engine message (tag `4`).
    Consensus {
        /// Four-byte consensus engine identifier (for example `*b"FRNK"` or `*b"aura"`).
        engine_id: [u8; ENGINE_ID_BYTES],
        /// Engine-specific payload bytes.
        data: &'bytes [u8],
    },
    /// Block seal (tag `5`).
    Seal {
        /// Four-byte consensus engine identifier.
        engine_id: [u8; ENGINE_ID_BYTES],
        /// Seal payload bytes.
        data: &'bytes [u8],
    },
    /// Pre-runtime engine message (tag `6`).
    PreRuntime {
        /// Four-byte consensus engine identifier.
        engine_id: [u8; ENGINE_ID_BYTES],
        /// Pre-runtime payload bytes.
        data: &'bytes [u8],
    },
    /// Marker signaling a runtime environment update (tag `8`).
    RuntimeEnvironmentUpdated,
}

/// A validated canonical Substrate block header borrowing its wire encoding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header<'bytes> {
    /// Exact SCALE encoding of this header.
    encoded: &'bytes [u8],
    /// Parent block hash.
    parent_hash: &'bytes [u8; HASH_BYTES],
    /// Block number.
    number: u32,
    /// State trie root.
    state_root: &'bytes [u8; HASH_BYTES],
    /// Ordered extrinsics trie root.
    extrinsics_root: &'bytes [u8; HASH_BYTES],
    /// Byte offset of the SCALE-encoded digest `Vec<DigestItem>` inside `encoded`.
    digest_offset: usize,
    /// Number of digest items validated in `digest_items`.
    digest_count: usize,
    /// Validated encoded digest items following the digest length prefix.
    digest_items: &'bytes [u8],
}

impl<'bytes> Header<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes a complete canonical Substrate header, rejecting trailing bytes.
    pub fn decode(encoded: &'bytes [u8]) -> Result<Self, HeaderError> {
        let (header, rest) = Self::decode_prefix(encoded)?;
        if !rest.is_empty() {
            return Err(HeaderError::UnexpectedTrailingBytes);
        }
        Ok(header)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one canonical Substrate header from the front of `input`.
    ///
    /// Returns the decoded header together with any remaining trailing slice.
    pub fn decode_prefix(input: &'bytes [u8]) -> Result<(Self, &'bytes [u8]), HeaderError> {
        let (parent_hash, rest) = take_chunk::<HASH_BYTES>(input)?;
        let (number, rest) = compact::decode::<u32>(rest).map_err(malformed)?;
        let (state_root, rest) = take_chunk::<HASH_BYTES>(rest)?;
        let (extrinsics_root, rest) = take_chunk::<HASH_BYTES>(rest)?;
        let digest_offset = input.len().saturating_sub(rest.len());
        let (digest_count, items_start) = sequence::decode_length(rest).map_err(malformed)?;
        let mut cursor = items_start;
        for _ in 0..digest_count {
            let (_, next) = decode_digest_item(cursor)?;
            cursor = next;
        }
        let items_len = items_start.len().saturating_sub(cursor.len());
        let digest_items = items_start.get(..items_len).ok_or(HeaderError::Malformed)?;
        let encoded_len = input.len().saturating_sub(cursor.len());
        let encoded = input.get(..encoded_len).ok_or(HeaderError::Malformed)?;
        Ok((
            Self {
                encoded,
                parent_hash,
                number,
                state_root,
                extrinsics_root,
                digest_offset,
                digest_count,
                digest_items,
            },
            cursor,
        ))
    }

    /// Borrows the exact SCALE-encoded header bytes.
    #[must_use]
    pub const fn encoded(&self) -> &'bytes [u8] {
        self.encoded
    }

    /// Borrows the parent block hash.
    #[must_use]
    pub const fn parent_hash(&self) -> &'bytes [u8; HASH_BYTES] {
        self.parent_hash
    }

    /// Returns the block number.
    #[must_use]
    pub const fn number(&self) -> u32 {
        self.number
    }

    /// Borrows the state trie root.
    #[must_use]
    pub const fn state_root(&self) -> &'bytes [u8; HASH_BYTES] {
        self.state_root
    }

    /// Borrows the extrinsics trie root.
    #[must_use]
    pub const fn extrinsics_root(&self) -> &'bytes [u8; HASH_BYTES] {
        self.extrinsics_root
    }

    /// Returns the byte offset of the SCALE-encoded digest vector inside [`Self::encoded`].
    #[must_use]
    pub const fn digest_offset(&self) -> usize {
        self.digest_offset
    }

    /// Borrows the SCALE-encoded digest vector (length prefix plus items).
    #[must_use]
    pub fn digest_bytes(&self) -> &'bytes [u8] {
        self.encoded.get(self.digest_offset..).unwrap_or(&[])
    }

    /// Returns the number of digest items in this header.
    #[must_use]
    pub const fn digest_count(&self) -> usize {
        self.digest_count
    }

    /// Returns an iterator over every validated [`DigestItem`] in order.
    #[must_use]
    pub const fn digests(&self) -> DigestIter<'bytes> {
        DigestIter { remaining_count: self.digest_count, remaining_bytes: self.digest_items }
    }

    // laws: unverified -- hashes header bytes via foreign bittensor_crypto BLAKE2b-256 function
    /// Computes the canonical BLAKE2b-256 block hash of this header.
    #[must_use]
    pub fn hash(&self) -> [u8; HASH_BYTES] {
        let mut digest = [0_u8; HASH_BYTES];
        self.hash_into(&mut digest);
        digest
    }

    // laws: unverified -- hashes header bytes via foreign bittensor_crypto BLAKE2b-256 function
    /// Writes the canonical BLAKE2b-256 block hash of this header into `output`.
    pub fn hash_into(&self, output: &mut [u8; HASH_BYTES]) {
        hash::blake2_256_public(self.encoded, output);
    }
}

/// Result of advancing a digest cursor by one item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestStep<'bytes> {
    /// Decoded digest item.
    pub item: DigestItem<'bytes>,
    /// Unread digest items remaining after `item`.
    pub remaining_count: usize,
    /// Unread encoded digest bytes remaining after `item`.
    pub remaining_bytes: &'bytes [u8],
}

/// Iterator over validated [`DigestItem`]s of a decoded [`Header`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DigestIter<'bytes> {
    /// Number of unread items remaining.
    remaining_count: usize,
    /// Unread SCALE-encoded digest item bytes.
    remaining_bytes: &'bytes [u8],
}

impl<'bytes> DigestIter<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one digest item from the front of `remaining_bytes`, validating its tag and length.
    pub fn decode_next(
        remaining_count: usize,
        remaining_bytes: &'bytes [u8],
    ) -> Result<Option<DigestStep<'bytes>>, HeaderError> {
        if remaining_count == 0 {
            if !remaining_bytes.is_empty() {
                return Err(HeaderError::UnexpectedTrailingBytes);
            }
            return Ok(None);
        }
        let (item, rest) = decode_digest_item(remaining_bytes)?;
        let next_count = remaining_count.saturating_sub(1);
        if next_count == 0 && !rest.is_empty() {
            return Err(HeaderError::UnexpectedTrailingBytes);
        }
        Ok(Some(DigestStep { item, remaining_count: next_count, remaining_bytes: rest }))
    }

    /// Returns the number of unread digest items remaining.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.remaining_count
    }

    /// Borrows the remaining unread encoded digest item bytes.
    #[must_use]
    pub const fn remaining_bytes(&self) -> &'bytes [u8] {
        self.remaining_bytes
    }
}

impl<'bytes> Iterator for DigestIter<'bytes> {
    type Item = DigestItem<'bytes>;

    // laws: unverified -- iterates or splits byte slices via core::slice
    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining_count == 0 {
            return None;
        }
        let (item, rest) = decode_digest_item(self.remaining_bytes).ok()?;
        self.remaining_count = self.remaining_count.saturating_sub(1);
        self.remaining_bytes = rest;
        Some(item)
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.remaining_count, Some(self.remaining_count))
    }
}

impl ExactSizeIterator for DigestIter<'_> {
    fn len(&self) -> usize {
        self.remaining_count
    }
}

/// Decodes one [`DigestItem`] from the front of `input`.
fn decode_digest_item(input: &[u8]) -> Result<(DigestItem<'_>, &[u8]), HeaderError> {
    let (&tag, after_tag) = input.split_first().ok_or(HeaderError::Malformed)?;
    match tag {
        DIGEST_OPAQUE => {
            let (data, rest) = sequence::decode_bytes(after_tag).map_err(malformed)?;
            Ok((DigestItem::Opaque(data), rest))
        }
        DIGEST_CONSENSUS => {
            let (&engine_id, after_engine) = take_chunk::<ENGINE_ID_BYTES>(after_tag)?;
            let (data, rest) = sequence::decode_bytes(after_engine).map_err(malformed)?;
            Ok((DigestItem::Consensus { engine_id, data }, rest))
        }
        DIGEST_SEAL => {
            let (&engine_id, after_engine) = take_chunk::<ENGINE_ID_BYTES>(after_tag)?;
            let (data, rest) = sequence::decode_bytes(after_engine).map_err(malformed)?;
            Ok((DigestItem::Seal { engine_id, data }, rest))
        }
        DIGEST_PRE_RUNTIME => {
            let (&engine_id, after_engine) = take_chunk::<ENGINE_ID_BYTES>(after_tag)?;
            let (data, rest) = sequence::decode_bytes(after_engine).map_err(malformed)?;
            Ok((DigestItem::PreRuntime { engine_id, data }, rest))
        }
        DIGEST_RUNTIME_ENVIRONMENT_UPDATED => {
            Ok((DigestItem::RuntimeEnvironmentUpdated, after_tag))
        }
        _ => Err(HeaderError::Malformed),
    }
}

/// Splits `N` bytes from the front of `input`.
fn take_chunk<const N: usize>(input: &[u8]) -> Result<(&[u8; N], &[u8]), HeaderError> {
    input.split_first_chunk::<N>().ok_or(HeaderError::Malformed)
}

/// Maps any SCALE decode error to [`HeaderError::Malformed`].
fn malformed<E>(_err: E) -> HeaderError {
    HeaderError::Malformed
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use super::*;

    const PREFIX: [u8; 97] = [0; 97];

    fn with_digest(digest: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::from(PREFIX);
        encoded.extend_from_slice(digest);
        encoded
    }

    #[test]
    fn substrate_header_digest_variants_require_canonical_complete_bytes() {
        let digests: [&[u8]; 7] = [
            &[0],
            &[4, 0, 4, 0xFF],
            &[4, 4, b'F', b'R', b'N', b'K', 4, 0xFF],
            &[4, 5, b'B', b'A', b'B', b'E', 4, 0xFF],
            &[4, 6, b'a', b'u', b'r', b'a', 4, 0xFF],
            &[4, 8],
            &[8, 0, 0, 8],
        ];
        for digest in digests {
            let encoded = with_digest(digest);
            let decoded = Header::decode(&encoded).unwrap();
            assert_eq!(decoded.number(), 0);
            assert_eq!(decoded.digest_offset(), PREFIX.len());
            assert_eq!(decoded.digest_bytes(), digest);
            assert_eq!(decoded.digests().len(), decoded.digest_count());
            for length in 0..encoded.len() {
                assert_eq!(Header::decode(&encoded[..length]), Err(HeaderError::Malformed));
            }
            let mut trailing = encoded.clone();
            trailing.push(0);
            assert_eq!(Header::decode(&trailing), Err(HeaderError::UnexpectedTrailingBytes));
            let (prefix_decoded, rest) = Header::decode_prefix(&trailing).unwrap();
            assert_eq!(prefix_decoded, decoded);
            assert_eq!(rest, &[0_u8]);
        }
        let mut unknown = with_digest(&[4, 0]);
        for tag in 0..=u8::MAX {
            if matches!(tag, 0 | 4..=6 | 8) {
                continue;
            }
            *unknown.last_mut().unwrap() = tag;
            assert_eq!(Header::decode(&unknown), Err(HeaderError::Malformed));
        }
        assert_eq!(Header::decode(&with_digest(&[1, 0])), Err(HeaderError::Malformed));
        let mut too_large = Vec::from([0_u8; 32]);
        too_large.extend_from_slice(&[7, 0, 0, 0, 0, 1]);
        too_large.extend_from_slice(&[0; 64]);
        too_large.push(0);
        assert_eq!(Header::decode(&too_large), Err(HeaderError::Malformed));
    }

    #[test]
    fn header_exposes_roots_hash_and_typed_digests() {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&[1_u8; 32]);
        encoded.extend_from_slice(&[0xA9, 0x01]); // Compact(106) = (106 << 2) | 1 = 425 = 0x01A9
        encoded.extend_from_slice(&[2_u8; 32]);
        encoded.extend_from_slice(&[3_u8; 32]);
        encoded.extend_from_slice(&[8, 4, b'F', b'R', b'N', b'K', 8, 0xAA, 0xBB, 8]);
        let decoded = Header::decode(&encoded).unwrap();
        assert_eq!(decoded.parent_hash(), &[1_u8; 32]);
        assert_eq!(decoded.number(), 106);
        assert_eq!(decoded.state_root(), &[2_u8; 32]);
        assert_eq!(decoded.extrinsics_root(), &[3_u8; 32]);
        let items: Vec<_> = decoded.digests().collect();
        assert_eq!(
            items,
            alloc::vec![
                DigestItem::Consensus { engine_id: *b"FRNK", data: &[0xAA, 0xBB] },
                DigestItem::RuntimeEnvironmentUpdated,
            ]
        );
        let mut expected_hash = [0_u8; HASH_BYTES];
        hash::blake2_256_public(&encoded, &mut expected_hash);
        assert_eq!(decoded.hash(), expected_hash);
    }
}

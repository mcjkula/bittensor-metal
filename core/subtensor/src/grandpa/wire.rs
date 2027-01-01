//! Wire types and codecs for Subtensor post-quantum GRANDPA (`subtensor_pq_consensus`).
//!
//! Decodes canonical tagged `PqAuthorityId` (`0x00 || [u8; 32]` or `0x01 || scheme || Compact || pk`),
//! escaped/tagged `AuthoritySignature` (`[0xFF, 0xFF, 0x00]` canonical legacy escape,
//! `[0xFF, 0xFF, 1..=4]` PQ signature, or unescaped 64-byte legacy signature), and pre-PQ v498
//! raw legacy wire forms without heap allocation.

use bittensor_crypto::mldsa::{self, ml44, ml87};
use bittensor_crypto::{ed25519, slhdsa};
use bittensor_runtime::grandpa::engine::{self, CommitError, DecodedPrecommit, PrecommitStep};
use bittensor_runtime::header;
use bittensor_scale::sequence;

use crate::grandpa::PqGrandpaError;

/// Canonical `PqAuthorityId::Legacy` SCALE tag.
const AUTHORITY_TAG_LEGACY: u8 = 0;

/// Canonical `PqAuthorityId::Pq` SCALE tag.
const AUTHORITY_TAG_PQ: u8 = 1;

/// Two-byte escape prefix marking an escaped legacy or post-quantum `AuthoritySignature`.
pub const SIGNATURE_ESCAPE_PREFIX: [u8; 2] = [0xFF, 0xFF];

/// Escape discriminant for a legacy Ed25519 signature starting with `[0xFF, 0xFF]`.
const SIGNATURE_TAG_LEGACY_ESCAPED: u8 = 0;

/// Bytes of an encoded `u64` authority weight.
const WEIGHT_BYTES: usize = size_of::<u64>();

/// Bytes of one legacy authority entry: `id ([u8; 32]) || weight (u64 LE)`.
const LEGACY_AUTHORITY_BYTES: usize = ed25519::PUBLIC_KEY_BYTES + WEIGHT_BYTES;

/// Scheme tag carried by every Subtensor post-quantum consensus authority key and signature
/// (`subtensor_pq_consensus::ConsensusSchemeId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum ConsensusSchemeId {
    /// FIPS 205 `SLH-DSA-SHAKE-128s` (32 B public key, 7,856 B signature).
    SlhDsaShake128s = 1,
    /// FIPS 204 `ML-DSA-44` (1,312 B public key, 2,420 B signature).
    MlDsa44 = 2,
    /// FIPS 204 `ML-DSA-65` (1,952 B public key, 3,309 B signature).
    MlDsa65 = 3,
    /// FIPS 204 `ML-DSA-87` (2,592 B public key, 4,627 B signature).
    MlDsa87 = 4,
}

const _: () = assert!(
    size_of::<ConsensusSchemeId>() == 1 && align_of::<ConsensusSchemeId>() == 1,
    "ConsensusSchemeId has the exact layout of its 1-byte wire tag"
);

impl ConsensusSchemeId {
    /// Parses a wire scheme tag (`1..=4`).
    #[must_use]
    pub const fn decode_tag(tag: u8) -> Option<Self> {
        match tag {
            1 => Some(Self::SlhDsaShake128s),
            2 => Some(Self::MlDsa44),
            3 => Some(Self::MlDsa65),
            4 => Some(Self::MlDsa87),
            _ => None,
        }
    }

    /// Returns the wire scheme tag (`1..=4`).
    #[must_use]
    pub const fn tag(self) -> u8 {
        match self {
            Self::SlhDsaShake128s => 1,
            Self::MlDsa44 => 2,
            Self::MlDsa65 => 3,
            Self::MlDsa87 => 4,
        }
    }

    /// Returns the exact raw public-key byte length for this scheme.
    #[must_use]
    pub const fn public_len(self) -> usize {
        match self {
            Self::SlhDsaShake128s => slhdsa::PUBLIC_KEY_BYTES,
            Self::MlDsa44 => ml44::PUBLIC_KEY_BYTES,
            Self::MlDsa65 => mldsa::PUBLIC_KEY_BYTES,
            Self::MlDsa87 => ml87::PUBLIC_KEY_BYTES,
        }
    }

    /// Returns the exact raw signature byte length for this scheme.
    #[must_use]
    pub const fn signature_len(self) -> usize {
        match self {
            Self::SlhDsaShake128s => slhdsa::SIGNATURE_BYTES,
            Self::MlDsa44 => ml44::SIGNATURE_BYTES,
            Self::MlDsa65 => mldsa::SIGNATURE_BYTES,
            Self::MlDsa87 => ml87::SIGNATURE_BYTES,
        }
    }
}

/// Wire format of an encoded authority list or justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AuthorityFormat {
    /// Post-upgrade canonical SCALE format (`PqAuthorityId` and escaped `AuthoritySignature`).
    Canonical,
    /// Pre-upgrade v498 legacy format (raw 32-byte Ed25519 IDs and raw 64-byte signatures).
    Legacy,
}

/// Borrowed Subtensor GRANDPA authority public key (`subtensor_pq_consensus::PqAuthorityId`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum PqAuthorityId<'bytes> {
    /// Legacy 32-byte Ed25519 public key.
    Legacy(&'bytes [u8; ed25519::PUBLIC_KEY_BYTES]),
    /// Tagged post-quantum public key whose slice length matches `scheme.public_len()`.
    Pq {
        /// Consensus post-quantum scheme identifier.
        scheme: ConsensusSchemeId,
        /// Exact raw public-key bytes for `scheme`.
        public: &'bytes [u8],
    },
}

impl<'bytes> PqAuthorityId<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one canonical SCALE-encoded `PqAuthorityId` from the front of `input`.
    pub fn decode_canonical_prefix(
        input: &'bytes [u8],
    ) -> Result<(Self, &'bytes [u8]), PqGrandpaError> {
        let (&tag, rest) = input.split_first().ok_or(PqGrandpaError::Malformed)?;
        match tag {
            AUTHORITY_TAG_LEGACY => {
                let (bytes, tail) = rest
                    .split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>()
                    .ok_or(PqGrandpaError::Malformed)?;
                Ok((Self::Legacy(bytes), tail))
            }
            AUTHORITY_TAG_PQ => {
                let (&scheme_tag, after_scheme) =
                    rest.split_first().ok_or(PqGrandpaError::Malformed)?;
                let scheme =
                    ConsensusSchemeId::decode_tag(scheme_tag).ok_or(PqGrandpaError::Malformed)?;
                let (public, tail) = sequence::decode_bytes(after_scheme)
                    .map_err(|_err| PqGrandpaError::Malformed)?;
                if public.len() != scheme.public_len() {
                    return Err(PqGrandpaError::Malformed);
                }
                Ok((Self::Pq { scheme, public }, tail))
            }
            _ => Err(PqGrandpaError::Malformed),
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one pre-PQ v498 raw 32-byte legacy authority ID from the front of `input`.
    pub fn decode_legacy_prefix(
        input: &'bytes [u8],
    ) -> Result<(Self, &'bytes [u8]), PqGrandpaError> {
        let (bytes, tail) = input
            .split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>()
            .ok_or(PqGrandpaError::Malformed)?;
        Ok((Self::Legacy(bytes), tail))
    }

    /// Returns the post-quantum scheme when this authority is post-quantum, or `None` for legacy.
    #[must_use]
    pub const fn scheme(&self) -> Option<ConsensusSchemeId> {
        match *self {
            Self::Legacy(_) => None,
            Self::Pq { scheme, public: _ } => Some(scheme),
        }
    }

    /// Borrows the 32-byte legacy key when this authority is [`Self::Legacy`].
    #[must_use]
    pub const fn legacy_bytes(&self) -> Option<&'bytes [u8; ed25519::PUBLIC_KEY_BYTES]> {
        match *self {
            Self::Legacy(bytes) => Some(bytes),
            Self::Pq { scheme: _, public: _ } => None,
        }
    }

    /// Borrows the raw scheme-untagged public key bytes.
    #[must_use]
    pub const fn raw_public_bytes(&self) -> &'bytes [u8] {
        match *self {
            Self::Legacy(bytes) => bytes.as_slice(),
            Self::Pq { scheme: _, public } => public,
        }
    }
}

/// Borrowed Subtensor GRANDPA authority signature (`sp_consensus_grandpa::AuthoritySignature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AuthoritySignature<'bytes> {
    /// Legacy 64-byte Ed25519 signature.
    Legacy(&'bytes [u8; ed25519::SIGNATURE_BYTES]),
    /// `SLH-DSA-SHAKE-128s` 7,856-byte signature.
    Slh(&'bytes [u8; slhdsa::SIGNATURE_BYTES]),
    /// `ML-DSA-44`, `ML-DSA-65`, or `ML-DSA-87` signature matching `scheme.signature_len()`.
    Ml {
        /// ML-DSA scheme identifier (`MlDsa44`, `MlDsa65`, or `MlDsa87`).
        scheme: ConsensusSchemeId,
        /// Exact raw signature bytes for `scheme`.
        signature: &'bytes [u8],
    },
}

impl<'bytes> AuthoritySignature<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one canonical escaped/tagged `AuthoritySignature` from the front of `input`.
    pub fn decode_canonical_prefix(
        input: &'bytes [u8],
    ) -> Result<(Self, &'bytes [u8]), PqGrandpaError> {
        let (&[first, second, third], after_prefix) =
            input.split_first_chunk::<3>().ok_or(PqGrandpaError::Malformed)?;
        if [first, second] != SIGNATURE_ESCAPE_PREFIX {
            let (legacy, tail) = input
                .split_first_chunk::<{ ed25519::SIGNATURE_BYTES }>()
                .ok_or(PqGrandpaError::Malformed)?;
            return Ok((Self::Legacy(legacy), tail));
        }
        if third == SIGNATURE_TAG_LEGACY_ESCAPED {
            let (legacy, tail) = after_prefix
                .split_first_chunk::<{ ed25519::SIGNATURE_BYTES }>()
                .ok_or(PqGrandpaError::Malformed)?;
            if legacy[0] != SIGNATURE_ESCAPE_PREFIX[0] || legacy[1] != SIGNATURE_ESCAPE_PREFIX[1] {
                return Err(PqGrandpaError::Malformed);
            }
            return Ok((Self::Legacy(legacy), tail));
        }
        let scheme = ConsensusSchemeId::decode_tag(third).ok_or(PqGrandpaError::Malformed)?;
        let (sig_bytes, tail) = after_prefix
            .split_at_checked(scheme.signature_len())
            .ok_or(PqGrandpaError::Malformed)?;
        match scheme {
            ConsensusSchemeId::SlhDsaShake128s => {
                let slh = <&[u8; slhdsa::SIGNATURE_BYTES]>::try_from(sig_bytes)
                    .map_err(|_err| PqGrandpaError::Malformed)?;
                Ok((Self::Slh(slh), tail))
            }
            ConsensusSchemeId::MlDsa44
            | ConsensusSchemeId::MlDsa65
            | ConsensusSchemeId::MlDsa87 => Ok((Self::Ml { scheme, signature: sig_bytes }, tail)),
        }
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes one pre-PQ v498 unescaped 64-byte legacy Ed25519 signature from `input`.
    pub fn decode_legacy_prefix(
        input: &'bytes [u8],
    ) -> Result<(Self, &'bytes [u8]), PqGrandpaError> {
        let (legacy, tail) = input
            .split_first_chunk::<{ ed25519::SIGNATURE_BYTES }>()
            .ok_or(PqGrandpaError::Malformed)?;
        Ok((Self::Legacy(legacy), tail))
    }
}

/// One weighted Subtensor GRANDPA authority entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PqAuthority<'bytes> {
    /// Authority public key (legacy or tagged PQ).
    pub id: PqAuthorityId<'bytes>,
    /// Positive voting weight.
    pub weight: u64,
}

/// Validated zero-copy Subtensor GRANDPA authority list in canonical or legacy wire format.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PqAuthorities<'bytes> {
    /// Full SCALE-encoded authority list (compact count plus entries).
    encoded: &'bytes [u8],
    /// Validated entry bytes following the compact count.
    entries: &'bytes [u8],
    /// Wire encoding of `entries`.
    format: AuthorityFormat,
    /// Number of authorities (`>= 1`).
    count: usize,
    /// Total voting weight (`>= 1`, no overflow).
    total_weight: u64,
    /// Number of post-quantum authorities in the set.
    pq_count: usize,
    /// Number of legacy Ed25519 authorities in the set.
    legacy_count: usize,
}

impl<'bytes> PqAuthorities<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes and validates a complete SCALE-encoded Subtensor authority list in `format`.
    pub fn decode(encoded: &'bytes [u8], format: AuthorityFormat) -> Result<Self, PqGrandpaError> {
        let (authorities, rest) = Self::decode_prefix(encoded, format)?;
        if !rest.is_empty() {
            return Err(PqGrandpaError::Malformed);
        }
        Ok(authorities)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes and validates one Subtensor authority list from the front of `input`.
    pub fn decode_prefix(
        input: &'bytes [u8],
        format: AuthorityFormat,
    ) -> Result<(Self, &'bytes [u8]), PqGrandpaError> {
        let (count, after_len) =
            sequence::decode_length(input).map_err(|_err| PqGrandpaError::Malformed)?;
        if count == 0 {
            return Err(PqGrandpaError::InvalidAuthoritySet);
        }
        if format == AuthorityFormat::Legacy {
            let body_len =
                count.checked_mul(LEGACY_AUTHORITY_BYTES).ok_or(PqGrandpaError::Malformed)?;
            let (entries, rest) =
                after_len.split_at_checked(body_len).ok_or(PqGrandpaError::Malformed)?;
            let total_weight = sum_legacy_weights(entries)?;
            let encoded_len = input.len().saturating_sub(rest.len());
            let encoded = input.get(..encoded_len).ok_or(PqGrandpaError::Malformed)?;
            return Ok((
                Self {
                    encoded,
                    entries,
                    format,
                    count,
                    total_weight,
                    pq_count: 0,
                    legacy_count: count,
                },
                rest,
            ));
        }
        let mut cursor = after_len;
        let mut total_weight: u64 = 0;
        let mut pq_count: usize = 0;
        let mut legacy_count: usize = 0;
        for _ in 0..count {
            let (id, after_id) = PqAuthorityId::decode_canonical_prefix(cursor)?;
            let (&weight_bytes, next) =
                after_id.split_first_chunk::<8>().ok_or(PqGrandpaError::Malformed)?;
            let weight = u64::from_le_bytes(weight_bytes);
            if weight == 0 {
                return Err(PqGrandpaError::InvalidAuthoritySet);
            }
            total_weight =
                total_weight.checked_add(weight).ok_or(PqGrandpaError::InvalidAuthoritySet)?;
            if id.scheme().is_some() {
                pq_count = pq_count.saturating_add(1);
            } else {
                legacy_count = legacy_count.saturating_add(1);
            }
            cursor = next;
        }
        let entries_len = after_len.len().saturating_sub(cursor.len());
        let entries = after_len.get(..entries_len).ok_or(PqGrandpaError::Malformed)?;
        let encoded_len = input.len().saturating_sub(cursor.len());
        let encoded = input.get(..encoded_len).ok_or(PqGrandpaError::Malformed)?;
        Ok((Self { encoded, entries, format, count, total_weight, pq_count, legacy_count }, cursor))
    }

    /// Borrows the exact SCALE-encoded authority list bytes.
    #[must_use]
    pub const fn encoded(&self) -> &'bytes [u8] {
        self.encoded
    }

    /// Returns the wire format of [`Self::encoded`].
    #[must_use]
    pub const fn format(&self) -> AuthorityFormat {
        self.format
    }

    /// Returns the number of authorities in this set.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Always returns `false` because empty sets are rejected at decode time.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Returns the sum of all authority weights.
    #[must_use]
    pub const fn total_weight(&self) -> u64 {
        self.total_weight
    }

    /// Returns the strict `> 2/3` supermajority threshold for this set.
    #[must_use]
    pub const fn threshold(&self) -> u64 {
        match engine::supermajority_threshold(self.total_weight) {
            Some(value) => value,
            None => 1,
        }
    }

    /// Returns `true` when at least one authority uses a post-quantum scheme.
    #[must_use]
    pub const fn is_pq_activated(&self) -> bool {
        self.pq_count != 0
    }

    /// Returns `true` when every authority uses a post-quantum scheme.
    #[must_use]
    pub const fn is_all_pq(&self) -> bool {
        self.pq_count != 0 && self.legacy_count == 0
    }

    /// Returns `true` when transitioning from `self` to `next` violates Subtensor's PQ
    /// anti-downgrade law: once PQ is active, `next` must keep at least one PQ authority, and
    /// once all authorities are PQ, `next` must contain no legacy authorities.
    #[must_use]
    pub const fn downgrades_to(&self, next: &Self) -> bool {
        let drops_pq = !next.is_pq_activated();
        let reintroduces_legacy = self.is_all_pq() && next.legacy_count != 0;
        self.is_pq_activated() && (drops_pq || reintroduces_legacy)
    }

    /// Returns an iterator over every [`PqAuthority`] in wire order.
    #[must_use]
    pub const fn iter(&self) -> PqAuthorityIter<'bytes> {
        PqAuthorityIter { remaining: self.entries, format: self.format }
    }

    /// Looks up `id` in this set, returning `(first_index, combined_weight)`.
    pub(crate) fn lookup(&self, id: &PqAuthorityId<'_>) -> Option<(usize, u64)> {
        let mut first: Option<usize> = None;
        let mut combined: u64 = 0;
        let mut index: usize = 0;
        for authority in self.iter() {
            if authority.id == *id {
                if first.is_none() {
                    first = Some(index);
                }
                combined = combined.saturating_add(authority.weight);
            }
            index = index.saturating_add(1);
        }
        first.map(|first_index| (first_index, combined))
    }
}

impl<'bytes> IntoIterator for &PqAuthorities<'bytes> {
    type Item = PqAuthority<'bytes>;
    type IntoIter = PqAuthorityIter<'bytes>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterator over [`PqAuthority`] entries of a validated [`PqAuthorities`] list.
#[derive(Debug, Clone, Copy)]
pub struct PqAuthorityIter<'bytes> {
    /// Remaining encoded authority entries.
    remaining: &'bytes [u8],
    /// Wire encoding of `remaining`.
    format: AuthorityFormat,
}

impl<'bytes> Iterator for PqAuthorityIter<'bytes> {
    type Item = PqAuthority<'bytes>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.remaining.is_empty() {
            return None;
        }
        let (id, after_id) = match self.format {
            AuthorityFormat::Canonical => {
                PqAuthorityId::decode_canonical_prefix(self.remaining).ok()?
            }
            AuthorityFormat::Legacy => PqAuthorityId::decode_legacy_prefix(self.remaining).ok()?,
        };
        let (&weight_bytes, next) = after_id.split_first_chunk::<8>()?;
        self.remaining = next;
        Some(PqAuthority { id, weight: u64::from_le_bytes(weight_bytes) })
    }
}

/// Decoded Subtensor GRANDPA signed precommit step.
pub(crate) type PqPrecommitStep<'bytes> =
    PrecommitStep<'bytes, PqAuthorityId<'bytes>, AuthoritySignature<'bytes>>;

/// Decodes one canonical or legacy signed precommit from the front of `input`.
pub(crate) fn decode_precommit(
    input: &[u8],
    format: AuthorityFormat,
) -> Result<PqPrecommitStep<'_>, CommitError> {
    let (&target_hash, rest) =
        input.split_first_chunk::<{ header::HASH_BYTES }>().ok_or(CommitError::Malformed)?;
    let (&target_num_bytes, rest) = rest.split_first_chunk::<4>().ok_or(CommitError::Malformed)?;
    let (signature, rest) = match format {
        AuthorityFormat::Canonical => AuthoritySignature::decode_canonical_prefix(rest),
        AuthorityFormat::Legacy => AuthoritySignature::decode_legacy_prefix(rest),
    }
    .map_err(|_err| CommitError::Malformed)?;
    let (id, rest) = match format {
        AuthorityFormat::Canonical => PqAuthorityId::decode_canonical_prefix(rest),
        AuthorityFormat::Legacy => PqAuthorityId::decode_legacy_prefix(rest),
    }
    .map_err(|_err| CommitError::Malformed)?;
    Ok(PrecommitStep {
        precommit: DecodedPrecommit {
            target_hash,
            target_number: u32::from_le_bytes(target_num_bytes),
            signature,
            id,
        },
        rest,
    })
}

/// Sums weights of legacy 40-byte authority entries, rejecting zero weights or `u64` overflow.
fn sum_legacy_weights(entries: &[u8]) -> Result<u64, PqGrandpaError> {
    let (chunks, remainder) = entries.as_chunks::<LEGACY_AUTHORITY_BYTES>();
    if !remainder.is_empty() || chunks.is_empty() {
        return Err(PqGrandpaError::InvalidAuthoritySet);
    }
    let mut total: u64 = 0;
    for chunk in chunks {
        let (_, weight_bytes) = chunk
            .split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>()
            .ok_or(PqGrandpaError::Malformed)?;
        let weight_arr = <[u8; WEIGHT_BYTES]>::try_from(weight_bytes)
            .map_err(|_err| PqGrandpaError::Malformed)?;
        let weight = u64::from_le_bytes(weight_arr);
        if weight == 0 {
            return Err(PqGrandpaError::InvalidAuthoritySet);
        }
        total = total.checked_add(weight).ok_or(PqGrandpaError::InvalidAuthoritySet)?;
    }
    Ok(total)
}

//! Classical Substrate GRANDPA finality and checkpoint-based warp-sync verification.
//!
//! Supports Ed25519 authority sets (`Vec<([u8; 32], u64)>`), `FRNK` `ConsensusLog` decoding,
//! `GrandpaJustification` verification, and checkpoint-based `WarpSyncProof` verification without
//! heap allocation. Unauthenticated `ForcedChange` digests are explicitly refused during warp sync.

use core::error::Error;
use core::fmt;

use bittensor_crypto::ed25519;
use bittensor_scale::sequence;

use crate::header::{self, DigestItem, Header};

pub mod engine;

use crate::grandpa::engine::{
    CommitError, CommitTarget, DecodedPrecommit, PrecommitStep, SchemeAdapter,
    VerifiedJustification,
};

/// GRANDPA consensus engine identifier (`*b"FRNK"`).
pub const GRANDPA_ENGINE_ID: [u8; header::ENGINE_ID_BYTES] = *b"FRNK";

/// Bytes of an encoded `u64` authority weight.
const WEIGHT_BYTES: usize = size_of::<u64>();

/// Bytes of one classical encoded authority entry: `id ([u8; 32]) || weight (u64 LE)`.
pub const CLASSICAL_AUTHORITY_BYTES: usize = ed25519::PUBLIC_KEY_BYTES + WEIGHT_BYTES;

/// Required alignment (in bytes) of a GRANDPA verification workspace (`1`).
pub const WORKSPACE_ALIGNMENT: usize = engine::WORKSPACE_ALIGNMENT;

/// `ConsensusLog::ScheduledChange` discriminant.
const LOG_SCHEDULED_CHANGE: u8 = 1;

/// `ConsensusLog::ForcedChange` discriminant.
const LOG_FORCED_CHANGE: u8 = 2;

/// `ConsensusLog::OnDisabled` discriminant.
const LOG_ON_DISABLED: u8 = 3;

/// `ConsensusLog::Pause` discriminant.
const LOG_PAUSE: u8 = 4;

/// `ConsensusLog::Resume` discriminant.
const LOG_RESUME: u8 = 5;

/// One classical GRANDPA authority (32-byte Ed25519 public key and positive weight).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Authority {
    /// Ed25519 public key bytes.
    pub id: [u8; ed25519::PUBLIC_KEY_BYTES],
    /// Positive voting weight.
    pub weight: u64,
}

/// Validated zero-copy classical GRANDPA authority list (`SCALE Vec<([u8; 32], u64)>`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Authorities<'bytes> {
    /// Full SCALE-encoded authority list (compact count plus entries).
    encoded: &'bytes [u8],
    /// Entry bytes following the compact length prefix (`count * 40` bytes).
    entries: &'bytes [u8],
    /// Number of authorities (`>= 1`).
    count: usize,
    /// Sum of all authority weights (`>= 1`, no overflow).
    total_weight: u64,
}

impl<'bytes> Authorities<'bytes> {
    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes and validates a complete SCALE-encoded classical authority list.
    ///
    /// Rejects empty lists, zero-weight authorities, weight overflow, and trailing bytes.
    pub fn decode(encoded: &'bytes [u8]) -> Result<Self, GrandpaError> {
        let (authorities, rest) = Self::decode_prefix(encoded)?;
        if !rest.is_empty() {
            return Err(GrandpaError::Malformed);
        }
        Ok(authorities)
    }

    // laws: unverified -- iterates or splits byte slices via core::slice
    /// Decodes and validates one classical authority list from the front of `input`.
    pub fn decode_prefix(input: &'bytes [u8]) -> Result<(Self, &'bytes [u8]), GrandpaError> {
        let (count, after_len) =
            sequence::decode_length(input).map_err(|_err| GrandpaError::Malformed)?;
        if count == 0 {
            return Err(GrandpaError::InvalidAuthoritySet);
        }
        let body_len =
            count.checked_mul(CLASSICAL_AUTHORITY_BYTES).ok_or(GrandpaError::Malformed)?;
        let (entries, rest) =
            after_len.split_at_checked(body_len).ok_or(GrandpaError::Malformed)?;
        let total_weight = sum_classical_weights(entries)?;
        let encoded_len = input.len().saturating_sub(rest.len());
        let encoded = input.get(..encoded_len).ok_or(GrandpaError::Malformed)?;
        Ok((Self { encoded, entries, count, total_weight }, rest))
    }

    /// Borrows the exact SCALE-encoded authority list bytes.
    #[must_use]
    pub const fn encoded(&self) -> &'bytes [u8] {
        self.encoded
    }

    /// Returns the number of authority entries.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.count
    }

    /// Always returns `false` because empty authority sets are rejected at decode time.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.count == 0
    }

    /// Returns the sum of all authority weights.
    #[must_use]
    pub const fn total_weight(&self) -> u64 {
        self.total_weight
    }

    /// Returns the strict `> 2/3` supermajority threshold for this authority set.
    #[must_use]
    pub const fn threshold(&self) -> u64 {
        match engine::supermajority_threshold(self.total_weight) {
            Some(value) => value,
            None => 1,
        }
    }

    /// Returns an iterator over every [`Authority`] in wire order.
    #[must_use]
    pub const fn iter(&self) -> AuthorityIter<'bytes> {
        AuthorityIter { remaining: self.entries }
    }

    /// Looks up `id`, returning `(first_index, combined_weight)` matching `VoterSet::new`.
    fn lookup(&self, id: &[u8; ed25519::PUBLIC_KEY_BYTES]) -> Option<(usize, u64)> {
        let mut first: Option<usize> = None;
        let mut combined: u64 = 0;
        let mut index: usize = 0;
        for authority in self.iter() {
            if &authority.id == id {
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

impl<'bytes> IntoIterator for &Authorities<'bytes> {
    type Item = Authority;
    type IntoIter = AuthorityIter<'bytes>;

    fn into_iter(self) -> Self::IntoIter {
        self.iter()
    }
}

/// Iterator over [`Authority`] entries of a validated [`Authorities`] list.
#[derive(Debug, Clone, Copy)]
pub struct AuthorityIter<'bytes> {
    /// Remaining encoded 40-byte entries.
    remaining: &'bytes [u8],
}

impl Iterator for AuthorityIter<'_> {
    type Item = Authority;

    fn next(&mut self) -> Option<Self::Item> {
        let (chunk, rest) = self.remaining.split_first_chunk::<CLASSICAL_AUTHORITY_BYTES>()?;
        self.remaining = rest;
        let (id, weight_bytes) = chunk.split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>()?;
        let weight_arr = <[u8; WEIGHT_BYTES]>::try_from(weight_bytes).ok()?;
        Some(Authority { id: *id, weight: u64::from_le_bytes(weight_arr) })
    }
}

/// Scheduled GRANDPA authority set change decoded from a `FRNK` digest item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScheduledChange<'bytes> {
    /// Next authority set taking effect after `delay` blocks.
    pub next_authorities: Authorities<'bytes>,
    /// Delay in finalized blocks (`0` for warp-sync handoff blocks).
    pub delay: u32,
}

/// Decoded classical `FRNK` `ConsensusLog<u32>` digest item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConsensusLog<'bytes> {
    /// Standard scheduled authority set change (tag `1`).
    ScheduledChange(ScheduledChange<'bytes>),
    /// Forced authority set change with median finalized block number (tag `2`).
    ForcedChange {
        /// Median last finalized block number.
        median_last_finalized: u32,
        /// Replacement authority set and delay.
        change: ScheduledChange<'bytes>,
    },
    /// Authority at the given index is disabled until the next set change (tag `3`).
    OnDisabled(u64),
    /// Pause the current authority set after `delay` blocks (tag `4`).
    Pause(u32),
    /// Resume the current authority set after `delay` blocks (tag `5`).
    Resume(u32),
}

/// Why classical GRANDPA justification or warp-proof verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrandpaError {
    /// A voter submitted more than one precommit in a justification.
    DuplicateVoter,
    /// Commit contains no precommits.
    EmptyCommit,
    /// Warp-sync fragment justification target does not match the fragment header.
    HeaderJustificationMismatch,
    /// Precommit weight did not reach strict `> 2/3` supermajority.
    InsufficientWeight,
    /// Caller workspace is smaller than `required` bytes.
    InsufficientWorkspace {
        /// Exact minimum workspace bytes required.
        required: usize,
    },
    /// Precommit ancestry proof is invalid, cyclic, or mismatches block numbers.
    InvalidAncestry,
    /// Authority set is empty, has a zero weight, or overflows `u64` total weight.
    InvalidAuthoritySet,
    /// A precommit Ed25519 signature failed verification.
    InvalidSignature,
    /// Encoded justification, warp proof, header, or authority list is malformed.
    Malformed,
    /// Non-final or unfinished warp-sync fragment lacks a `ScheduledChange` digest.
    MissingAuthoritySetChange,
    /// Warp-sync fragment authority change has a non-zero delay.
    NonZeroDelay,
    /// Advancing `set_id` overflowed `u64`.
    SetIdOverflow,
    /// Commit target does not equal the unique `> 2/3` GHOST block.
    TargetMismatch,
    /// Warp-sync fragment header carries an unauthenticated `ForcedChange` digest.
    UnauthenticatedForcedChange,
    /// A precommit voter is not in the authority set.
    UnknownVoter,
    /// `votes_ancestries` includes a header unused by any precommit.
    UnusedAncestryHeader,
}

impl GrandpaError {
    /// Maps a shared commit-engine failure to its [`GrandpaError`] counterpart.
    const fn from_commit(source: CommitError) -> Self {
        match source {
            CommitError::DuplicateVoter => Self::DuplicateVoter,
            CommitError::EmptyCommit => Self::EmptyCommit,
            CommitError::InsufficientWeight => Self::InsufficientWeight,
            CommitError::InsufficientWorkspace { required } => {
                Self::InsufficientWorkspace { required }
            }
            CommitError::InvalidAncestry => Self::InvalidAncestry,
            CommitError::InvalidAuthoritySet => Self::InvalidAuthoritySet,
            CommitError::InvalidSignature => Self::InvalidSignature,
            CommitError::Malformed => Self::Malformed,
            CommitError::TargetMismatch => Self::TargetMismatch,
            CommitError::UnknownVoter => Self::UnknownVoter,
            CommitError::UnusedAncestryHeader => Self::UnusedAncestryHeader,
        }
    }
}

impl fmt::Display for GrandpaError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "GRANDPA proof or authority list is malformed",
            Self::InvalidAuthoritySet => {
                "GRANDPA authority set is empty, zero-weight, or overflows"
            }
            Self::InsufficientWorkspace { required: _ } => {
                "GRANDPA verification workspace is too small"
            }
            Self::EmptyCommit => "GRANDPA commit contains no precommits",
            Self::UnknownVoter => "GRANDPA precommit voter is not in the authority set",
            Self::DuplicateVoter => "GRANDPA commit contains duplicate voter precommits",
            Self::InvalidSignature => "GRANDPA precommit signature failed verification",
            Self::InvalidAncestry => "GRANDPA precommit ancestry proof is invalid",
            Self::UnusedAncestryHeader => "GRANDPA justification contains unused ancestry headers",
            Self::InsufficientWeight => "GRANDPA commit weight is below > 2/3 supermajority",
            Self::TargetMismatch => "GRANDPA commit target does not match precommit GHOST",
            Self::HeaderJustificationMismatch => {
                "warp-sync fragment header does not match its justification target"
            }
            Self::UnauthenticatedForcedChange => {
                "warp-sync fragment contains an unauthenticated ForcedChange digest"
            }
            Self::NonZeroDelay => "warp-sync ScheduledChange must have zero delay",
            Self::MissingAuthoritySetChange => {
                "warp-sync fragment is missing a ScheduledChange digest"
            }
            Self::SetIdOverflow => "GRANDPA authority set_id overflowed u64",
        })
    }
}

impl Error for GrandpaError {}

/// Verified outcome of a classical GRANDPA [`verify_warp_proof`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedWarpProof<'bytes> {
    /// Final verified authority set identifier.
    pub set_id: u64,
    /// Final verified authority set (borrows either `initial_authorities` or the proof bytes).
    pub authorities: Authorities<'bytes>,
    /// Final verified block header.
    pub last_header: Header<'bytes>,
    /// Number of fragments verified (`>= 1`).
    pub fragment_count: usize,
    /// Whether the warp proof marked synchronization finished.
    pub is_finished: bool,
}

/// Returns the caller workspace bytes needed for `authority_count` authorities and
/// `ancestry_count` ancestry headers, or `None` on overflow.
#[must_use]
pub const fn workspace_len(authority_count: usize, ancestry_count: usize) -> Option<usize> {
    engine::workspace_len(authority_count, ancestry_count)
}

// laws: unverified -- iterates or splits byte slices via core::slice
/// Decodes one classical `FRNK` `ConsensusLog<u32>` digest payload.
pub fn decode_consensus_log(encoded: &[u8]) -> Result<ConsensusLog<'_>, GrandpaError> {
    let (&tag, rest) = encoded.split_first().ok_or(GrandpaError::Malformed)?;
    match tag {
        LOG_SCHEDULED_CHANGE => {
            let (next_authorities, rest) = Authorities::decode_prefix(rest)?;
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(GrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(GrandpaError::Malformed);
            }
            Ok(ConsensusLog::ScheduledChange(ScheduledChange {
                next_authorities,
                delay: u32::from_le_bytes(delay_bytes),
            }))
        }
        LOG_FORCED_CHANGE => {
            let (&median_bytes, rest) =
                rest.split_first_chunk::<4>().ok_or(GrandpaError::Malformed)?;
            let (next_authorities, rest) = Authorities::decode_prefix(rest)?;
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(GrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(GrandpaError::Malformed);
            }
            Ok(ConsensusLog::ForcedChange {
                median_last_finalized: u32::from_le_bytes(median_bytes),
                change: ScheduledChange {
                    next_authorities,
                    delay: u32::from_le_bytes(delay_bytes),
                },
            })
        }
        LOG_ON_DISABLED => {
            let (&index_bytes, tail) =
                rest.split_first_chunk::<8>().ok_or(GrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(GrandpaError::Malformed);
            }
            Ok(ConsensusLog::OnDisabled(u64::from_le_bytes(index_bytes)))
        }
        LOG_PAUSE => {
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(GrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(GrandpaError::Malformed);
            }
            Ok(ConsensusLog::Pause(u32::from_le_bytes(delay_bytes)))
        }
        LOG_RESUME => {
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(GrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(GrandpaError::Malformed);
            }
            Ok(ConsensusLog::Resume(u32::from_le_bytes(delay_bytes)))
        }
        _ => Err(GrandpaError::Malformed),
    }
}

/// Scans `header`'s `FRNK` consensus digests, refusing any `ForcedChange` or invalid `FRNK` log
/// and returning the earliest `ScheduledChange` if present.
pub fn find_scheduled_change<'bytes>(
    header: &Header<'bytes>,
) -> Result<Option<ScheduledChange<'bytes>>, GrandpaError> {
    let mut scheduled: Option<ScheduledChange<'bytes>> = None;
    for item in header.digests() {
        let DigestItem::Consensus { engine_id, data } = item else { continue };
        if engine_id != GRANDPA_ENGINE_ID {
            continue;
        }
        let log = decode_consensus_log(data)?;
        match log {
            ConsensusLog::ForcedChange { median_last_finalized: _, change: _ } => {
                return Err(GrandpaError::UnauthenticatedForcedChange);
            }
            ConsensusLog::ScheduledChange(change) => {
                if scheduled.is_none() {
                    scheduled = Some(change);
                }
            }
            ConsensusLog::OnDisabled(_) | ConsensusLog::Pause(_) | ConsensusLog::Resume(_) => {}
        }
    }
    Ok(scheduled)
}

/// Classical Ed25519 adapter over [`Authorities`].
struct ClassicalAdapter<'bytes> {
    /// Active authority set.
    authorities: Authorities<'bytes>,
}

impl<'bytes> SchemeAdapter<'bytes> for ClassicalAdapter<'bytes> {
    type Id = [u8; ed25519::PUBLIC_KEY_BYTES];
    type Sig = [u8; ed25519::SIGNATURE_BYTES];

    fn authority_summary(&self) -> Result<(usize, u64), CommitError> {
        Ok((self.authorities.len(), self.authorities.total_weight()))
    }

    fn lookup_voter(&self, id: &Self::Id) -> Option<(usize, u64)> {
        self.authorities.lookup(id)
    }

    fn decode_precommit(
        &self,
        input: &'bytes [u8],
    ) -> Result<PrecommitStep<'bytes, Self::Id, Self::Sig>, CommitError> {
        decode_classical_precommit(input)
    }

    // laws: unverified -- verifies Ed25519 signature via foreign bittensor_crypto function
    fn verify_signature(
        &mut self,
        payload: &[u8; engine::PRECOMMIT_PAYLOAD_BYTES],
        id: &Self::Id,
        signature: &Self::Sig,
    ) -> bool {
        let pk = ed25519::PublicKey { bytes: *id };
        let sig = ed25519::Signature { bytes: *signature };
        ed25519::verify(&sig, &pk, payload).unwrap_or(false)
    }
}

// laws: unverified -- verifies Ed25519 signatures via foreign bittensor_crypto function
/// Verifies a classical Ed25519 `GrandpaJustification` against `set_id` and `authorities`.
pub fn verify_justification(
    encoded: &[u8],
    set_id: u64,
    authorities: &Authorities<'_>,
    workspace: &mut [u8],
) -> Result<VerifiedJustification, GrandpaError> {
    let (frame, rest) = engine::parse_justification_prefix(encoded, decode_classical_precommit)
        .map_err(GrandpaError::from_commit)?;
    if !rest.is_empty() {
        return Err(GrandpaError::Malformed);
    }
    let mut adapter = ClassicalAdapter { authorities: *authorities };
    engine::verify_frame(&frame, set_id, &mut adapter, workspace).map_err(GrandpaError::from_commit)
}

// laws: unverified -- verifies Ed25519 signatures via foreign bittensor_crypto function
/// Verifies a classical checkpoint-based `WarpSyncProof` starting at `(initial_set_id,
/// initial_authorities)`.
///
/// Advances the authority set zero-copy from each fragment's `FRNK` `ScheduledChange` digest,
/// refuses any `ForcedChange`, enforces `delay == 0`, and permits an absent change only on the
/// final fragment when `is_finished` is `true`.
pub fn verify_warp_proof<'bytes>(
    encoded: &'bytes [u8],
    initial_set_id: u64,
    initial_authorities: &Authorities<'bytes>,
    workspace: &mut [u8],
) -> Result<VerifiedWarpProof<'bytes>, GrandpaError> {
    let (fragment_count, mut cursor) =
        sequence::decode_length(encoded).map_err(|_err| GrandpaError::Malformed)?;
    if fragment_count == 0 {
        return Err(GrandpaError::Malformed);
    }
    let (body_cursor, is_finished) = validate_warp_envelope(fragment_count, cursor)?;
    let _: &[u8] = body_cursor;

    let mut current_set_id = initial_set_id;
    let mut current_authorities = *initial_authorities;
    let mut last_header: Option<Header<'bytes>> = None;

    for fragment_index in 0..fragment_count {
        let (header, after_header) =
            Header::decode_prefix(cursor).map_err(|_err| GrandpaError::Malformed)?;
        let (frame, next_cursor) =
            engine::parse_justification_prefix(after_header, decode_classical_precommit)
                .map_err(GrandpaError::from_commit)?;
        cursor = next_cursor;

        let mut adapter = ClassicalAdapter { authorities: current_authorities };
        let verified = engine::verify_frame(&frame, current_set_id, &mut adapter, workspace)
            .map_err(GrandpaError::from_commit)?;
        let expected_target = CommitTarget { hash: header.hash(), number: header.number() };
        if verified.target != expected_target {
            return Err(GrandpaError::HeaderJustificationMismatch);
        }

        if let Some(change) = find_scheduled_change(&header)? {
            if change.delay != 0 {
                return Err(GrandpaError::NonZeroDelay);
            }
            current_set_id = current_set_id.checked_add(1).ok_or(GrandpaError::SetIdOverflow)?;
            current_authorities = change.next_authorities;
        } else if fragment_index.saturating_add(1) != fragment_count || !is_finished {
            return Err(GrandpaError::MissingAuthoritySetChange);
        }
        last_header = Some(header);
    }

    let last_header = last_header.ok_or(GrandpaError::Malformed)?;
    Ok(VerifiedWarpProof {
        set_id: current_set_id,
        authorities: current_authorities,
        last_header,
        fragment_count,
        is_finished,
    })
}

/// Validates the trailing `is_finished` boolean and full consumption of `WarpSyncProof` before
/// verifying any signatures.
fn validate_warp_envelope(
    fragment_count: usize,
    mut cursor: &[u8],
) -> Result<(&[u8], bool), GrandpaError> {
    for _ in 0..fragment_count {
        let (_, after_header) =
            Header::decode_prefix(cursor).map_err(|_err| GrandpaError::Malformed)?;
        let (_, next) =
            engine::parse_justification_prefix(after_header, decode_classical_precommit)
                .map_err(GrandpaError::from_commit)?;
        cursor = next;
    }
    let (&flag, tail) = cursor.split_first().ok_or(GrandpaError::Malformed)?;
    if !tail.is_empty() || flag > 1 {
        return Err(GrandpaError::Malformed);
    }
    Ok((tail, flag == 1))
}

/// Decoded classical Ed25519 signed precommit plus remaining bytes.
type ClassicalPrecommitStep<'bytes> =
    PrecommitStep<'bytes, [u8; ed25519::PUBLIC_KEY_BYTES], [u8; ed25519::SIGNATURE_BYTES]>;

/// Decodes one classical `SignedPrecommit`: `target_hash(32) || target_number(4) || sig(64) || id(32)`.
pub(crate) fn decode_classical_precommit(
    input: &[u8],
) -> Result<ClassicalPrecommitStep<'_>, CommitError> {
    let (&target_hash, rest) =
        input.split_first_chunk::<{ header::HASH_BYTES }>().ok_or(CommitError::Malformed)?;
    let (&target_num_bytes, rest) = rest.split_first_chunk::<4>().ok_or(CommitError::Malformed)?;
    let (&signature, rest) =
        rest.split_first_chunk::<{ ed25519::SIGNATURE_BYTES }>().ok_or(CommitError::Malformed)?;
    let (&id, rest) =
        rest.split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>().ok_or(CommitError::Malformed)?;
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

/// Sums weights of `entries` (`count * 40` bytes), rejecting zero weights or `u64` overflow.
fn sum_classical_weights(entries: &[u8]) -> Result<u64, GrandpaError> {
    let (chunks, remainder) = entries.as_chunks::<CLASSICAL_AUTHORITY_BYTES>();
    if !remainder.is_empty() || chunks.is_empty() {
        return Err(GrandpaError::InvalidAuthoritySet);
    }
    let mut total: u64 = 0;
    for chunk in chunks {
        let (_, weight_bytes) = chunk
            .split_first_chunk::<{ ed25519::PUBLIC_KEY_BYTES }>()
            .ok_or(GrandpaError::Malformed)?;
        let weight_arr =
            <[u8; WEIGHT_BYTES]>::try_from(weight_bytes).map_err(|_err| GrandpaError::Malformed)?;
        let weight = u64::from_le_bytes(weight_arr);
        if weight == 0 {
            return Err(GrandpaError::InvalidAuthoritySet);
        }
        total = total.checked_add(weight).ok_or(GrandpaError::InvalidAuthoritySet)?;
    }
    Ok(total)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_scale::compact;

    use super::*;

    fn encode_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; 5];
        let len =
            compact::encode_into(u128::from(u32::try_from(value).unwrap()), &mut buffer).unwrap();
        output.extend_from_slice(&buffer[..len]);
    }

    fn encode_authorities(list: &[([u8; 32], u64)]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encode_compact(list.len(), &mut encoded);
        for &(id, weight) in list {
            encoded.extend_from_slice(&id);
            encoded.extend_from_slice(&weight.to_le_bytes());
        }
        encoded
    }

    fn encode_header(parent: &[u8; 32], number: u32, consensus_logs: &[Vec<u8>]) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(parent);
        encode_compact(usize::try_from(number).unwrap(), &mut encoded);
        encoded.extend_from_slice(&[0x11_u8; 32]);
        encoded.extend_from_slice(&[0x22_u8; 32]);
        encode_compact(consensus_logs.len(), &mut encoded);
        for log in consensus_logs {
            encoded.push(4);
            encoded.extend_from_slice(&GRANDPA_ENGINE_ID);
            encode_compact(log.len(), &mut encoded);
            encoded.extend_from_slice(log);
        }
        encoded
    }

    fn make_keypair(seed_byte: u8) -> (ed25519::Seed, [u8; 32]) {
        let mut seed = ed25519::Seed::ZERO;
        seed.fill(&[seed_byte; 32]);
        let public_key = seed.public_key().bytes;
        (seed, public_key)
    }

    fn encode_justification(
        round: u64,
        set_id: u64,
        target: &CommitTarget,
        votes: &[(&ed25519::Seed, [u8; 32], CommitTarget)],
        ancestries: &[Vec<u8>],
    ) -> Vec<u8> {
        let mut encoded = Vec::new();
        encoded.extend_from_slice(&round.to_le_bytes());
        encoded.extend_from_slice(&target.hash);
        encoded.extend_from_slice(&target.number.to_le_bytes());
        encode_compact(votes.len(), &mut encoded);
        for (seed, public_key, vote_target) in votes {
            let payload = engine::localized_precommit_payload(
                &vote_target.hash,
                vote_target.number,
                round,
                set_id,
            );
            let signature = seed.sign(&payload).unwrap().bytes;
            encoded.extend_from_slice(&vote_target.hash);
            encoded.extend_from_slice(&vote_target.number.to_le_bytes());
            encoded.extend_from_slice(&signature);
            encoded.extend_from_slice(public_key);
        }
        encode_compact(ancestries.len(), &mut encoded);
        for header in ancestries {
            encoded.extend_from_slice(header);
        }
        encoded
    }

    #[test]
    fn classical_justification_verifies_ancestry_and_ghost() {
        let (s0, p0) = make_keypair(1);
        let (s1, p1) = make_keypair(2);
        let (s2, p2) = make_keypair(3);
        let (s3, p3) = make_keypair(4);
        let auth_bytes = encode_authorities(&[(p0, 1), (p1, 1), (p2, 1), (p3, 1)]);
        let authorities = Authorities::decode(&auth_bytes).unwrap();
        assert_eq!(authorities.threshold(), 3);

        let h10_bytes = encode_header(&[0_u8; 32], 10, &[]);
        let h10 = Header::decode(&h10_bytes).unwrap();
        let h11_bytes = encode_header(&h10.hash(), 11, &[]);
        let h11 = Header::decode(&h11_bytes).unwrap();
        let h12_bytes = encode_header(&h11.hash(), 12, &[]);
        let h12 = Header::decode(&h12_bytes).unwrap();
        let t10 = CommitTarget { hash: h10.hash(), number: 10 };
        let t11 = CommitTarget { hash: h11.hash(), number: 11 };
        let t12 = CommitTarget { hash: h12.hash(), number: 12 };

        let just = encode_justification(
            7,
            2,
            &t11,
            &[(&s0, p0, t10), (&s1, p1, t11), (&s2, p2, t11), (&s3, p3, t12)],
            &[h11_bytes.clone(), h12_bytes.clone()],
        );
        let required = workspace_len(4, 2).unwrap();
        let mut short_workspace = alloc::vec![0_u8; required - 1];
        assert_eq!(
            verify_justification(&just, 2, &authorities, &mut short_workspace),
            Err(GrandpaError::InsufficientWorkspace { required })
        );
        let mut workspace = alloc::vec![0_u8; required];
        let verified = verify_justification(&just, 2, &authorities, &mut workspace).unwrap();
        assert_eq!(verified, VerifiedJustification { round: 7, target: t11, precommit_count: 4 });

        let wrong_target = encode_justification(
            7,
            2,
            &t10,
            &[(&s0, p0, t10), (&s1, p1, t11), (&s2, p2, t11), (&s3, p3, t12)],
            &[h11_bytes, h12_bytes],
        );
        assert_eq!(
            verify_justification(&wrong_target, 2, &authorities, &mut workspace),
            Err(GrandpaError::TargetMismatch)
        );
    }

    #[test]
    fn classical_justification_rejects_duplicate_unknown_low_unused_and_tampered() {
        let (s0, p0) = make_keypair(1);
        let (s1, p1) = make_keypair(2);
        let (s2, p2) = make_keypair(3);
        let (_, p3) = make_keypair(4);
        let auth_bytes = encode_authorities(&[(p0, 1), (p1, 1), (p2, 1), (p3, 1)]);
        let authorities = Authorities::decode(&auth_bytes).unwrap();
        let h10_bytes = encode_header(&[0_u8; 32], 10, &[]);
        let h10 = Header::decode(&h10_bytes).unwrap();
        let h11_bytes = encode_header(&h10.hash(), 11, &[]);
        let t10 = CommitTarget { hash: h10.hash(), number: 10 };
        let mut ws = alloc::vec![0_u8; workspace_len(4, 2).unwrap()];

        let dup = encode_justification(
            7,
            2,
            &t10,
            &[(&s0, p0, t10), (&s0, p0, t10), (&s1, p1, t10)],
            &[],
        );
        assert_eq!(
            verify_justification(&dup, 2, &authorities, &mut ws),
            Err(GrandpaError::DuplicateVoter)
        );
        let low = encode_justification(7, 2, &t10, &[(&s0, p0, t10), (&s1, p1, t10)], &[]);
        assert_eq!(
            verify_justification(&low, 2, &authorities, &mut ws),
            Err(GrandpaError::InsufficientWeight)
        );
        let unused = encode_justification(
            7,
            2,
            &t10,
            &[(&s0, p0, t10), (&s1, p1, t10), (&s2, p2, t10)],
            &[h11_bytes],
        );
        assert_eq!(
            verify_justification(&unused, 2, &authorities, &mut ws),
            Err(GrandpaError::UnusedAncestryHeader)
        );
        let (sx, px) = make_keypair(99);
        let unknown = encode_justification(
            7,
            2,
            &t10,
            &[(&s0, p0, t10), (&s1, p1, t10), (&sx, px, t10)],
            &[],
        );
        assert_eq!(
            verify_justification(&unknown, 2, &authorities, &mut ws),
            Err(GrandpaError::UnknownVoter)
        );
        let mut bad_sig = encode_justification(
            7,
            2,
            &t10,
            &[(&s0, p0, t10), (&s1, p1, t10), (&s2, p2, t10)],
            &[],
        );
        bad_sig[8 + 32 + 4 + 1 + 32 + 4] ^= 0x01;
        assert_eq!(
            verify_justification(&bad_sig, 2, &authorities, &mut ws),
            Err(GrandpaError::InvalidSignature)
        );
    }

    #[test]
    fn classical_warp_proof_advances_authorities_and_refuses_forced_change() {
        let (s0, p0) = make_keypair(10);
        let (s1, p1) = make_keypair(11);
        let set0_bytes = encode_authorities(&[(p0, 1)]);
        let set1_bytes = encode_authorities(&[(p1, 1)]);
        let set0 = Authorities::decode(&set0_bytes).unwrap();

        let mut sched = Vec::from([LOG_SCHEDULED_CHANGE]);
        sched.extend_from_slice(&set1_bytes);
        sched.extend_from_slice(&0_u32.to_le_bytes());

        let h1_bytes = encode_header(&[0_u8; 32], 100, &[sched]);
        let h1 = Header::decode(&h1_bytes).unwrap();
        let t1 = CommitTarget { hash: h1.hash(), number: 100 };
        let j1 = encode_justification(1, 0, &t1, &[(&s0, p0, t1)], &[]);

        let h2_bytes = encode_header(&h1.hash(), 200, &[]);
        let h2 = Header::decode(&h2_bytes).unwrap();
        let t2 = CommitTarget { hash: h2.hash(), number: 200 };
        let j2 = encode_justification(2, 1, &t2, &[(&s1, p1, t2)], &[]);

        let mut warp = Vec::new();
        encode_compact(2, &mut warp);
        warp.extend_from_slice(&h1_bytes);
        warp.extend_from_slice(&j1);
        warp.extend_from_slice(&h2_bytes);
        warp.extend_from_slice(&j2);
        warp.push(1);

        let mut ws = [0_u8; 64];
        let verified = verify_warp_proof(&warp, 0, &set0, &mut ws).unwrap();
        assert_eq!(verified.set_id, 1);
        assert_eq!(verified.authorities.encoded(), set1_bytes.as_slice());
        assert_eq!(verified.last_header.hash(), h2.hash());
        assert_eq!(verified.fragment_count, 2);
        assert!(verified.is_finished);

        assert_eq!(
            verify_warp_proof(&[0x00, 0x01], 0, &set0, &mut ws),
            Err(GrandpaError::Malformed)
        );
        assert_eq!(
            verify_warp_proof(&[0x00, 0x00], 0, &set0, &mut ws),
            Err(GrandpaError::Malformed)
        );

        let mut unfinished = warp.clone();
        *unfinished.last_mut().unwrap() = 0;
        assert_eq!(
            verify_warp_proof(&unfinished, 0, &set0, &mut ws),
            Err(GrandpaError::MissingAuthoritySetChange)
        );

        let zero_weight_set = encode_authorities(&[(p1, 0)]);
        let mut bad_sched = Vec::from([LOG_SCHEDULED_CHANGE]);
        bad_sched.extend_from_slice(&zero_weight_set);
        bad_sched.extend_from_slice(&0_u32.to_le_bytes());
        let hbad_bytes = encode_header(&[0_u8; 32], 100, &[bad_sched]);
        let hbad = Header::decode(&hbad_bytes).unwrap();
        let tbad = CommitTarget { hash: hbad.hash(), number: 100 };
        let jbad = encode_justification(1, 0, &tbad, &[(&s0, p0, tbad)], &[]);
        let mut bad_warp = Vec::new();
        encode_compact(1, &mut bad_warp);
        bad_warp.extend_from_slice(&hbad_bytes);
        bad_warp.extend_from_slice(&jbad);
        bad_warp.push(1);
        assert_eq!(
            verify_warp_proof(&bad_warp, 0, &set0, &mut ws),
            Err(GrandpaError::InvalidAuthoritySet)
        );

        let mut forced = Vec::from([LOG_FORCED_CHANGE]);
        forced.extend_from_slice(&99_u32.to_le_bytes());
        forced.extend_from_slice(&set1_bytes);
        forced.extend_from_slice(&0_u32.to_le_bytes());
        let hf_bytes = encode_header(&[0_u8; 32], 100, &[forced]);
        let hf = Header::decode(&hf_bytes).unwrap();
        let tf = CommitTarget { hash: hf.hash(), number: 100 };
        let jf = encode_justification(1, 0, &tf, &[(&s0, p0, tf)], &[]);
        let mut forced_warp = Vec::new();
        encode_compact(1, &mut forced_warp);
        forced_warp.extend_from_slice(&hf_bytes);
        forced_warp.extend_from_slice(&jf);
        forced_warp.push(1);
        assert_eq!(
            verify_warp_proof(&forced_warp, 0, &set0, &mut ws),
            Err(GrandpaError::UnauthenticatedForcedChange)
        );
    }

    #[test]
    fn classical_justification_accepts_equivocation_and_rejects_height_gaps() {
        let (s0, p0) = make_keypair(21);
        let (s1, p1) = make_keypair(22);
        let (s2, p2) = make_keypair(23);
        let auth_bytes = encode_authorities(&[(p0, 66), (p1, 1), (p2, 33)]);
        let authorities = Authorities::decode(&auth_bytes).unwrap();
        assert_eq!(authorities.threshold(), 67);

        let h1_bytes = encode_header(&[0_u8; 32], 1, &[]);
        let h1 = Header::decode(&h1_bytes).unwrap();
        let h2_bytes = encode_header(&h1.hash(), 2, &[]);
        let h2 = Header::decode(&h2_bytes).unwrap();
        let h3_bytes = encode_header(&h2.hash(), 3, &[]);
        let h3 = Header::decode(&h3_bytes).unwrap();
        let t1 = CommitTarget { hash: h1.hash(), number: 1 };
        let t2 = CommitTarget { hash: h2.hash(), number: 2 };
        let t3 = CommitTarget { hash: h3.hash(), number: 3 };

        let equiv_just = encode_justification(
            4,
            1,
            &t3,
            &[(&s0, p0, t3), (&s1, p1, t1), (&s1, p1, t2)],
            &[h2_bytes.clone(), h3_bytes.clone()],
        );
        let mut ws = alloc::vec![0_u8; workspace_len(3, 3).unwrap()];
        let verified = verify_justification(&equiv_just, 1, &authorities, &mut ws).unwrap();
        assert_eq!(verified, VerifiedJustification { round: 4, target: t3, precommit_count: 3 });

        let third_vote = encode_justification(
            4,
            1,
            &t3,
            &[(&s0, p0, t3), (&s1, p1, t1), (&s1, p1, t2), (&s1, p1, t3)],
            &[h2_bytes, h3_bytes],
        );
        assert_eq!(
            verify_justification(&third_vote, 1, &authorities, &mut ws),
            Err(GrandpaError::DuplicateVoter)
        );

        let h_gap_bytes = encode_header(&h1.hash(), 3, &[]);
        let h_gap = Header::decode(&h_gap_bytes).unwrap();
        let t_gap = CommitTarget { hash: h_gap.hash(), number: 3 };
        let gap_just = encode_justification(
            4,
            1,
            &t_gap,
            &[(&s0, p0, t_gap), (&s1, p1, t1), (&s2, p2, t_gap)],
            &[h_gap_bytes],
        );
        assert_eq!(
            verify_justification(&gap_just, 1, &authorities, &mut ws),
            Err(GrandpaError::InvalidAncestry)
        );
    }
}

//! Subtensor post-quantum GRANDPA (`subtensor_pq_consensus`) finality and warp-sync verification.
//!
//! Composes [`bittensor_runtime::grandpa::engine`] with Ed25519, `SLH-DSA-SHAKE-128s`,
//! `ML-DSA-44`, `ML-DSA-65`, and `ML-DSA-87` verification in a single 9,216-byte caller-owned
//! [`VerifyScratch`]. Supports both canonical post-upgrade SCALE and pre-PQ v498 legacy wire
//! formats, enforces PQ activation and anti-downgrade laws, and refuses unauthenticated
//! `ForcedChange` digests during warp sync.

use core::error::Error;
use core::fmt;

use bittensor_crypto::mldsa::{self, ml44, ml87};
use bittensor_crypto::{ed25519, slhdsa};
use bittensor_runtime::grandpa;
use bittensor_runtime::grandpa::engine::{
    self, CommitError, CommitTarget, JustificationFrame, SchemeAdapter, VerifiedJustification,
};
use bittensor_runtime::header::{DigestItem, Header};
use bittensor_scale::sequence;
use zeroize::Zeroize;

pub mod wire;

#[cfg(test)]
mod tests;

use crate::grandpa::wire::{
    AuthorityFormat, AuthoritySignature, ConsensusSchemeId, PqAuthorities, PqAuthorityId,
};

/// Active cryptographic policy derived from whether the authority set contains any PQ voter.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ActivationMode {
    /// Pre-PQ authority set: only legacy Ed25519 signatures are accepted.
    LegacyOnly,
    /// Post-quantum authority set: PQ voters sign with their tagged PQ scheme while authorized
    /// legacy voters in a mixed transition set continue signing with Ed25519.
    PostQuantum,
}

/// FIPS 204 / FIPS 205 pure-mode context string for Subtensor PQ GRANDPA signatures.
pub const GRANDPA_CONTEXT: &[u8] = b"bittensor/consensus/grandpa/v1";

/// Required alignment (in bytes) of the ancestry/voter verification workspace (`1`).
pub const WORKSPACE_ALIGNMENT: usize = engine::WORKSPACE_ALIGNMENT;

/// Bytes of caller-owned cryptographic scratch for Subtensor PQ GRANDPA verification (`9,216`).
pub const SCRATCH_BYTES: usize = size_of::<VerifyScratch>();

/// Required alignment (in bytes) of [`VerifyScratch`] (`4`).
pub const SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch>();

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

/// Caller-owned cryptographic working memory (`9,216` bytes, 4-byte aligned) shared across
/// `ML-DSA-44`, `ML-DSA-65`, and `ML-DSA-87` GRANDPA verification.
#[repr(C)]
pub struct VerifyScratch {
    /// Unified 9-polynomial ML-DSA verification workspace.
    mldsa: ml87::VerifyScratch,
}

const _: () = assert!(
    size_of::<VerifyScratch>() == 9_216 && align_of::<VerifyScratch>() == align_of::<i32>(),
    "Subtensor GRANDPA VerifyScratch is 9,216 bytes with 4-byte alignment"
);

impl VerifyScratch {
    /// An empty zeroed cryptographic scratch buffer.
    pub const EMPTY: Self = Self { mldsa: ml87::VerifyScratch::EMPTY };
}

impl Zeroize for VerifyScratch {
    // laws: unverified -- iterates or splits byte slices via core::slice
    fn zeroize(&mut self) {
        self.mldsa.zeroize();
    }
}

impl fmt::Debug for VerifyScratch {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SubtensorGrandpaVerifyScratch(..)")
    }
}

/// Scheduled Subtensor GRANDPA authority set change decoded from a `FRNK` digest item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PqScheduledChange<'bytes> {
    /// Next authority set taking effect after `delay` blocks.
    pub next_authorities: PqAuthorities<'bytes>,
    /// Delay in finalized blocks (`0` for warp-sync handoff blocks).
    pub delay: u32,
}

/// Decoded Subtensor `FRNK` `ConsensusLog<u32>` digest item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqConsensusLog<'bytes> {
    /// Standard scheduled authority set change (tag `1`).
    ScheduledChange(PqScheduledChange<'bytes>),
    /// Forced authority set change with median finalized block number (tag `2`).
    ForcedChange {
        /// Median last finalized block number.
        median_last_finalized: u32,
        /// Replacement authority set and delay.
        change: PqScheduledChange<'bytes>,
    },
    /// Authority at the given index is disabled until the next set change (tag `3`).
    OnDisabled(u64),
    /// Pause the current authority set after `delay` blocks (tag `4`).
    Pause(u32),
    /// Resume the current authority set after `delay` blocks (tag `5`).
    Resume(u32),
}

/// Why Subtensor PQ GRANDPA justification or warp-proof verification fails.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PqGrandpaError {
    /// Authority set transition violated Subtensor's post-quantum anti-downgrade law.
    AuthoritySetDowngrade,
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
    /// Authority set is empty, contains a zero weight, or overflows `u64` total weight.
    InvalidAuthoritySet,
    /// A precommit signature failed verification or mismatched the active PQ/legacy policy.
    InvalidSignature,
    /// Encoded justification, warp proof, header, signature, or authority list is malformed.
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
    /// A precommit voter is not present in the active authority set.
    UnknownVoter,
    /// `votes_ancestries` includes a header not visited by any precommit.
    UnusedAncestryHeader,
}

impl PqGrandpaError {
    /// Maps a shared commit-engine failure to its [`PqGrandpaError`] counterpart.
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

impl fmt::Display for PqGrandpaError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::Malformed => "Subtensor GRANDPA proof or authority list is malformed",
            Self::InvalidAuthoritySet => {
                "Subtensor GRANDPA authority set is empty, zero-weight, or overflows"
            }
            Self::InsufficientWorkspace { required: _ } => {
                "Subtensor GRANDPA verification workspace is too small"
            }
            Self::EmptyCommit => "Subtensor GRANDPA commit contains no precommits",
            Self::UnknownVoter => "Subtensor GRANDPA precommit voter is not in the authority set",
            Self::DuplicateVoter => "Subtensor GRANDPA commit contains duplicate voter precommits",
            Self::InvalidSignature => {
                "Subtensor GRANDPA precommit signature failed verification or scheme policy"
            }
            Self::InvalidAncestry => "Subtensor GRANDPA precommit ancestry proof is invalid",
            Self::UnusedAncestryHeader => {
                "Subtensor GRANDPA justification contains unused ancestry headers"
            }
            Self::InsufficientWeight => {
                "Subtensor GRANDPA commit weight is below > 2/3 supermajority"
            }
            Self::TargetMismatch => {
                "Subtensor GRANDPA commit target does not match precommit GHOST"
            }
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
            Self::AuthoritySetDowngrade => {
                "post-quantum authority set transition attempted an illegal downgrade"
            }
            Self::SetIdOverflow => "Subtensor GRANDPA authority set_id overflowed u64",
        })
    }
}

impl Error for PqGrandpaError {}

/// Verified outcome of a Subtensor PQ GRANDPA [`verify_warp_proof`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VerifiedPqWarpProof<'bytes> {
    /// Final verified authority set identifier.
    pub set_id: u64,
    /// Final verified authority set (borrows either `initial_authorities` or the proof bytes).
    pub authorities: PqAuthorities<'bytes>,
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
/// Decodes one Subtensor `FRNK` `ConsensusLog<u32>` digest payload under `format`.
pub fn decode_consensus_log(
    encoded: &[u8],
    format: AuthorityFormat,
) -> Result<PqConsensusLog<'_>, PqGrandpaError> {
    let (&tag, rest) = encoded.split_first().ok_or(PqGrandpaError::Malformed)?;
    match tag {
        LOG_SCHEDULED_CHANGE => {
            let (next_authorities, rest) = PqAuthorities::decode_prefix(rest, format)?;
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(PqGrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(PqGrandpaError::Malformed);
            }
            Ok(PqConsensusLog::ScheduledChange(PqScheduledChange {
                next_authorities,
                delay: u32::from_le_bytes(delay_bytes),
            }))
        }
        LOG_FORCED_CHANGE => {
            let (&median_bytes, rest) =
                rest.split_first_chunk::<4>().ok_or(PqGrandpaError::Malformed)?;
            let (next_authorities, rest) = PqAuthorities::decode_prefix(rest, format)?;
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(PqGrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(PqGrandpaError::Malformed);
            }
            Ok(PqConsensusLog::ForcedChange {
                median_last_finalized: u32::from_le_bytes(median_bytes),
                change: PqScheduledChange {
                    next_authorities,
                    delay: u32::from_le_bytes(delay_bytes),
                },
            })
        }
        LOG_ON_DISABLED => {
            let (&index_bytes, tail) =
                rest.split_first_chunk::<8>().ok_or(PqGrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(PqGrandpaError::Malformed);
            }
            Ok(PqConsensusLog::OnDisabled(u64::from_le_bytes(index_bytes)))
        }
        LOG_PAUSE => {
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(PqGrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(PqGrandpaError::Malformed);
            }
            Ok(PqConsensusLog::Pause(u32::from_le_bytes(delay_bytes)))
        }
        LOG_RESUME => {
            let (&delay_bytes, tail) =
                rest.split_first_chunk::<4>().ok_or(PqGrandpaError::Malformed)?;
            if !tail.is_empty() {
                return Err(PqGrandpaError::Malformed);
            }
            Ok(PqConsensusLog::Resume(u32::from_le_bytes(delay_bytes)))
        }
        _ => Err(PqGrandpaError::Malformed),
    }
}

/// Applies one decoded `FRNK` log entry to `scheduled`, failing closed on `ForcedChange`.
const fn record_consensus_log<'bytes>(
    log: &PqConsensusLog<'bytes>,
    scheduled: &mut Option<PqScheduledChange<'bytes>>,
) -> Result<(), PqGrandpaError> {
    match *log {
        PqConsensusLog::ForcedChange { median_last_finalized: _, change: _ } => {
            Err(PqGrandpaError::UnauthenticatedForcedChange)
        }
        PqConsensusLog::ScheduledChange(change) => {
            if scheduled.is_none() {
                *scheduled = Some(change);
            }
            Ok(())
        }
        PqConsensusLog::OnDisabled(_) | PqConsensusLog::Pause(_) | PqConsensusLog::Resume(_) => {
            Ok(())
        }
    }
}

/// Decodes one `FRNK` digest payload as canonical, or falls back to legacy when `fallback` allows.
fn decode_consensus_log_with_fallback(
    data: &[u8],
    fallback: AuthorityFormat,
) -> Result<(AuthorityFormat, PqConsensusLog<'_>), PqGrandpaError> {
    match decode_consensus_log(data, AuthorityFormat::Canonical) {
        Ok(log) => Ok((AuthorityFormat::Canonical, log)),
        Err(canonical_err) => {
            if fallback != AuthorityFormat::Legacy {
                return Err(canonical_err);
            }
            match decode_consensus_log(data, AuthorityFormat::Legacy) {
                Ok(log) => Ok((AuthorityFormat::Legacy, log)),
                Err(legacy_err) => {
                    if matches!(canonical_err, PqGrandpaError::InvalidAuthoritySet)
                        || matches!(legacy_err, PqGrandpaError::InvalidAuthoritySet)
                    {
                        return Err(PqGrandpaError::InvalidAuthoritySet);
                    }
                    Err(canonical_err)
                }
            }
        }
    }
}

/// Scans `header`'s `FRNK` digests for an authority set change using `fallback` (`Canonical` only
/// when PQ is active, or `Legacy` fallback when pre-PQ), refusing any `ForcedChange` or invalid
/// `FRNK` log.
pub fn find_scheduled_change<'bytes>(
    header: &Header<'bytes>,
    fallback: AuthorityFormat,
) -> Result<Option<PqScheduledChange<'bytes>>, PqGrandpaError> {
    let mut canonical_scheduled: Option<PqScheduledChange<'bytes>> = None;
    let mut legacy_scheduled: Option<PqScheduledChange<'bytes>> = None;
    for item in header.digests() {
        let DigestItem::Consensus { engine_id, data } = item else { continue };
        if engine_id != grandpa::GRANDPA_ENGINE_ID {
            continue;
        }
        let (format, log) = decode_consensus_log_with_fallback(data, fallback)?;
        let slot = match format {
            AuthorityFormat::Canonical => &mut canonical_scheduled,
            AuthorityFormat::Legacy => &mut legacy_scheduled,
        };
        record_consensus_log(&log, slot)?;
    }
    Ok(match canonical_scheduled {
        Some(change) => Some(change),
        None => legacy_scheduled,
    })
}

/// Subtensor classical + PQ signature adapter over [`PqAuthorities`].
struct PqAdapter<'bytes, 'scratch> {
    /// Active authority set.
    authorities: PqAuthorities<'bytes>,
    /// Wire format of the justification being verified.
    wire_format: AuthorityFormat,
    /// Shared ML-DSA verification scratch.
    scratch: &'scratch mut VerifyScratch,
}

impl<'bytes> SchemeAdapter<'bytes> for PqAdapter<'bytes, '_> {
    type Id = PqAuthorityId<'bytes>;
    type Sig = AuthoritySignature<'bytes>;

    fn authority_summary(&self) -> Result<(usize, u64), CommitError> {
        Ok((self.authorities.len(), self.authorities.total_weight()))
    }

    fn lookup_voter(&self, id: &Self::Id) -> Option<(usize, u64)> {
        self.authorities.lookup(id)
    }

    fn decode_precommit(
        &self,
        input: &'bytes [u8],
    ) -> Result<wire::PqPrecommitStep<'bytes>, CommitError> {
        wire::decode_precommit(input, self.wire_format)
    }

    // laws: unverified -- verifies Ed25519/SLH-DSA/ML-DSA via foreign bittensor_crypto functions
    fn verify_signature(
        &mut self,
        payload: &[u8; engine::PRECOMMIT_PAYLOAD_BYTES],
        id: &Self::Id,
        signature: &Self::Sig,
    ) -> bool {
        let mode = if self.authorities.is_pq_activated() {
            ActivationMode::PostQuantum
        } else {
            ActivationMode::LegacyOnly
        };
        verify_authority_signature(payload, id, signature, mode, self.scratch)
    }
}

/// Verifies one Subtensor GRANDPA signature under the active legacy/PQ policy.
fn verify_authority_signature(
    payload: &[u8; engine::PRECOMMIT_PAYLOAD_BYTES],
    id: &PqAuthorityId<'_>,
    signature: &AuthoritySignature<'_>,
    mode: ActivationMode,
    scratch: &mut VerifyScratch,
) -> bool {
    match (*signature, *id, mode) {
        (
            AuthoritySignature::Legacy(sig_bytes),
            PqAuthorityId::Legacy(pk_bytes),
            ActivationMode::LegacyOnly | ActivationMode::PostQuantum,
        ) => {
            let pk = ed25519::PublicKey { bytes: *pk_bytes };
            let sig = ed25519::Signature { bytes: *sig_bytes };
            ed25519::verify(&sig, &pk, payload).unwrap_or(false)
        }
        (
            AuthoritySignature::Slh(sig_bytes),
            PqAuthorityId::Pq { scheme: ConsensusSchemeId::SlhDsaShake128s, public },
            ActivationMode::PostQuantum,
        ) => {
            let Ok(pk_arr) = <&[u8; slhdsa::PUBLIC_KEY_BYTES]>::try_from(public) else {
                return false;
            };
            slhdsa::verify(pk_arr, GRANDPA_CONTEXT, payload, sig_bytes)
        }
        (
            AuthoritySignature::Ml { scheme: sig_scheme, signature: sig_bytes },
            PqAuthorityId::Pq { scheme: id_scheme, public },
            ActivationMode::PostQuantum,
        ) if sig_scheme == id_scheme => {
            verify_ml_signature(sig_scheme, public, payload, sig_bytes, scratch)
        }
        _ => false,
    }
}

/// Dispatches an ML-DSA-44/65/87 GRANDPA signature using one shared [`VerifyScratch`].
fn verify_ml_signature(
    scheme: ConsensusSchemeId,
    public: &[u8],
    payload: &[u8; engine::PRECOMMIT_PAYLOAD_BYTES],
    signature: &[u8],
    scratch: &mut VerifyScratch,
) -> bool {
    match scheme {
        ConsensusSchemeId::MlDsa44 => {
            let (Ok(pk), Ok(sig)) = (
                <&[u8; ml44::PUBLIC_KEY_BYTES]>::try_from(public),
                <&[u8; ml44::SIGNATURE_BYTES]>::try_from(signature),
            ) else {
                return false;
            };
            scratch.mldsa.verify_ml44(pk, GRANDPA_CONTEXT, payload, sig)
        }
        ConsensusSchemeId::MlDsa65 => {
            let (Ok(pk), Ok(sig)) = (
                <&[u8; mldsa::PUBLIC_KEY_BYTES]>::try_from(public),
                <&[u8; mldsa::SIGNATURE_BYTES]>::try_from(signature),
            ) else {
                return false;
            };
            scratch.mldsa.verify_ml65(pk, GRANDPA_CONTEXT, payload, sig)
        }
        ConsensusSchemeId::MlDsa87 => {
            let (Ok(pk), Ok(sig)) = (
                <&[u8; ml87::PUBLIC_KEY_BYTES]>::try_from(public),
                <&[u8; ml87::SIGNATURE_BYTES]>::try_from(signature),
            ) else {
                return false;
            };
            scratch.mldsa.verify_ml87(pk, GRANDPA_CONTEXT, payload, sig)
        }
        ConsensusSchemeId::SlhDsaShake128s => false,
    }
}

/// Parses a complete justification under `format`.
fn parse_complete_justification(
    encoded: &[u8],
    format: AuthorityFormat,
) -> Result<JustificationFrame<'_>, PqGrandpaError> {
    let (frame, rest) =
        engine::parse_justification_prefix(encoded, |input| wire::decode_precommit(input, format))
            .map_err(PqGrandpaError::from_commit)?;
    if !rest.is_empty() {
        return Err(PqGrandpaError::Malformed);
    }
    Ok(frame)
}

// laws: unverified -- verifies Ed25519/SLH-DSA/ML-DSA via foreign bittensor_crypto functions
/// Verifies one already-framed justification under `wire_format`.
fn verify_justification_with_format(
    frame: &JustificationFrame<'_>,
    wire_format: AuthorityFormat,
    set_id: u64,
    authorities: &PqAuthorities<'_>,
    scratch_crypto: &mut VerifyScratch,
    scratch_workspace: &mut [u8],
) -> Result<VerifiedJustification, PqGrandpaError> {
    let mut adapter = PqAdapter { authorities: *authorities, wire_format, scratch: scratch_crypto };
    engine::verify_frame(frame, set_id, &mut adapter, scratch_workspace)
        .map_err(PqGrandpaError::from_commit)
}

// laws: unverified -- verifies Ed25519/SLH-DSA/ML-DSA via foreign bittensor_crypto functions
/// Verifies a Subtensor GRANDPA justification (canonical or pre-PQ legacy wire format) against
/// `set_id` and `authorities`.
pub fn verify_justification(
    encoded: &[u8],
    set_id: u64,
    authorities: &PqAuthorities<'_>,
    scratch_crypto: &mut VerifyScratch,
    scratch_workspace: &mut [u8],
) -> Result<VerifiedJustification, PqGrandpaError> {
    let canonical = parse_complete_justification(encoded, AuthorityFormat::Canonical);
    if authorities.is_all_pq() {
        let frame = canonical?;
        return verify_justification_with_format(
            &frame,
            AuthorityFormat::Canonical,
            set_id,
            authorities,
            scratch_crypto,
            scratch_workspace,
        );
    }
    let Ok(frame) = canonical else {
        let legacy_frame = parse_complete_justification(encoded, AuthorityFormat::Legacy)?;
        return verify_justification_with_format(
            &legacy_frame,
            AuthorityFormat::Legacy,
            set_id,
            authorities,
            scratch_crypto,
            scratch_workspace,
        );
    };
    let canonical_failure = match verify_justification_with_format(
        &frame,
        AuthorityFormat::Canonical,
        set_id,
        authorities,
        scratch_crypto,
        scratch_workspace,
    ) {
        Ok(verified) => return Ok(verified),
        Err(failure) => failure,
    };
    let Ok(legacy_frame) = parse_complete_justification(encoded, AuthorityFormat::Legacy) else {
        return Err(canonical_failure);
    };
    match verify_justification_with_format(
        &legacy_frame,
        AuthorityFormat::Legacy,
        set_id,
        authorities,
        scratch_crypto,
        scratch_workspace,
    ) {
        Ok(verified) => Ok(verified),
        Err(_) => Err(canonical_failure),
    }
}

/// Validates a `WarpSyncProof` outer envelope under `format`, returning `is_finished`.
fn validate_warp_envelope(
    fragment_count: usize,
    mut cursor: &[u8],
    format: AuthorityFormat,
) -> Result<bool, PqGrandpaError> {
    for _ in 0..fragment_count {
        let (_, after_header) =
            Header::decode_prefix(cursor).map_err(|_err| PqGrandpaError::Malformed)?;
        let (_, next) = engine::parse_justification_prefix(after_header, |input| {
            wire::decode_precommit(input, format)
        })
        .map_err(PqGrandpaError::from_commit)?;
        cursor = next;
    }
    let (&flag, tail) = cursor.split_first().ok_or(PqGrandpaError::Malformed)?;
    if !tail.is_empty() || flag > 1 {
        return Err(PqGrandpaError::Malformed);
    }
    Ok(flag == 1)
}

// laws: unverified -- verifies Ed25519/SLH-DSA/ML-DSA via foreign bittensor_crypto functions
/// Verifies a Subtensor checkpoint-based `WarpSyncProof` (canonical or pre-PQ legacy wire format)
/// starting at `(initial_set_id, initial_authorities)`.
///
/// Advances authorities zero-copy across `FRNK` `ScheduledChange` digests, enforces PQ activation
/// and anti-downgrade laws, refuses `ForcedChange`, enforces `delay == 0`, and permits an absent
/// authority change only on the final fragment when `is_finished` is `true`.
pub fn verify_warp_proof<'bytes>(
    encoded: &'bytes [u8],
    initial_set_id: u64,
    initial_authorities: &PqAuthorities<'bytes>,
    scratch_crypto: &mut VerifyScratch,
    scratch_workspace: &mut [u8],
) -> Result<VerifiedPqWarpProof<'bytes>, PqGrandpaError> {
    let (fragment_count, mut cursor) =
        sequence::decode_length(encoded).map_err(|_err| PqGrandpaError::Malformed)?;
    if fragment_count == 0 {
        return Err(PqGrandpaError::Malformed);
    }
    let (wire_format, is_finished) = if let Ok(done) =
        validate_warp_envelope(fragment_count, cursor, AuthorityFormat::Canonical)
    {
        (AuthorityFormat::Canonical, done)
    } else if !initial_authorities.is_all_pq() {
        let done = validate_warp_envelope(fragment_count, cursor, AuthorityFormat::Legacy)?;
        (AuthorityFormat::Legacy, done)
    } else {
        return Err(PqGrandpaError::Malformed);
    };

    let mut current_set_id = initial_set_id;
    let mut current_authorities = *initial_authorities;
    let mut last_header: Option<Header<'bytes>> = None;

    for fragment_index in 0..fragment_count {
        let (header, after_header) =
            Header::decode_prefix(cursor).map_err(|_err| PqGrandpaError::Malformed)?;
        let (frame, next_cursor) = engine::parse_justification_prefix(after_header, |input| {
            wire::decode_precommit(input, wire_format)
        })
        .map_err(PqGrandpaError::from_commit)?;
        cursor = next_cursor;

        let mut adapter =
            PqAdapter { authorities: current_authorities, wire_format, scratch: scratch_crypto };
        let verified =
            engine::verify_frame(&frame, current_set_id, &mut adapter, scratch_workspace)
                .map_err(PqGrandpaError::from_commit)?;
        let expected_target = CommitTarget { hash: header.hash(), number: header.number() };
        if verified.target != expected_target {
            return Err(PqGrandpaError::HeaderJustificationMismatch);
        }

        let fallback = if current_authorities.is_pq_activated() {
            AuthorityFormat::Canonical
        } else {
            AuthorityFormat::Legacy
        };
        if let Some(change) = find_scheduled_change(&header, fallback)? {
            if change.delay != 0 {
                return Err(PqGrandpaError::NonZeroDelay);
            }
            if current_authorities.downgrades_to(&change.next_authorities) {
                return Err(PqGrandpaError::AuthoritySetDowngrade);
            }
            current_set_id = current_set_id.checked_add(1).ok_or(PqGrandpaError::SetIdOverflow)?;
            current_authorities = change.next_authorities;
        } else if fragment_index.saturating_add(1) != fragment_count || !is_finished {
            return Err(PqGrandpaError::MissingAuthoritySetChange);
        }
        last_header = Some(header);
    }

    let last_header = last_header.ok_or(PqGrandpaError::Malformed)?;
    Ok(VerifiedPqWarpProof {
        set_id: current_set_id,
        authorities: current_authorities,
        last_header,
        fragment_count,
        is_finished,
    })
}

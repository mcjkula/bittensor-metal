//! Shared zero-allocation GRANDPA commit, ancestry, and GHOST verification engine.
//!
//! Used by both classical Substrate GRANDPA (`bittensor-runtime::grandpa`) and Subtensor
//! post-quantum GRANDPA (`bittensor-subtensor::grandpa`) so authority-weight threshold,
//! equivocation accounting, ancestry linkage, and GHOST target validation have one owner.

use bittensor_scale::sequence;

use crate::header::{HASH_BYTES, Header};

/// Bytes of a localized GRANDPA precommit signing payload for 32-byte hashes and `u32` block
/// numbers: `[0x01] || target_hash (32) || target_number (4) || round (8) || set_id (8)`.
pub const PRECOMMIT_PAYLOAD_BYTES: usize = 53;

/// `finality_grandpa::Message::Precommit` SCALE enum discriminant.
const MESSAGE_PRECOMMIT_TAG: u8 = 1;

/// Bytes of one ancestry slot inside the caller workspace:
/// `hash (32) || parent_hash (32) || weight (8) || number (4) || visited (1)`.
pub const ANCESTRY_SLOT_BYTES: usize = 77;

/// Offset of `parent_hash` inside an ancestry slot.
const SLOT_PARENT_OFFSET: usize = 32;

/// Offset of accumulated `weight` (`u64` LE) inside an ancestry slot.
const SLOT_WEIGHT_OFFSET: usize = 64;

/// Offset of block `number` (`u32` LE) inside an ancestry slot.
const SLOT_NUMBER_OFFSET: usize = 72;

/// Offset of `visited` (`0` or `1`) inside an ancestry slot.
const SLOT_VISITED_OFFSET: usize = 76;

/// Bytes of an encoded `u64` authority weight or round/set identifier.
const U64_BYTES: usize = size_of::<u64>();

/// Bytes of an encoded `u32` block number.
const U32_BYTES: usize = size_of::<u32>();

/// Voter state: no precommit observed yet.
const VOTER_UNSEEN: u8 = 0;

/// Voter state: one valid precommit observed.
const VOTER_ONCE: u8 = 1;

/// Voter state: two distinct valid precommits observed (equivocation).
const VOTER_EQUIVOCATED: u8 = 2;

/// Required alignment (in bytes) of a GRANDPA verification workspace.
pub const WORKSPACE_ALIGNMENT: usize = 1;

/// A finalized block target proved by a GRANDPA justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct CommitTarget {
    /// BLAKE2b-256 hash of the finalized block header.
    pub hash: [u8; HASH_BYTES],
    /// Block number of the finalized block.
    pub number: u32,
}

/// Verified outcome of a GRANDPA justification.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct VerifiedJustification {
    /// GRANDPA round number in which the commit occurred.
    pub round: u64,
    /// Block hash and number proved final by the commit.
    pub target: CommitTarget,
    /// Number of verified precommit votes included in the commit.
    pub precommit_count: usize,
}

/// Why a GRANDPA justification fails verification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CommitError {
    /// The same authority voted more than once in the commit.
    DuplicateVoter,
    /// Commit contains no precommits.
    EmptyCommit,
    /// Precommit weight on the target chain did not reach strict `> 2/3` supermajority.
    InsufficientWeight,
    /// Caller workspace is smaller than `required` bytes.
    InsufficientWorkspace {
        /// Exact minimum workspace bytes required for this justification.
        required: usize,
    },
    /// A precommit target cannot be linked to the commit base through `votes_ancestries`, or
    /// `votes_ancestries` contains duplicate or non-descendant headers.
    InvalidAncestry,
    /// Authority set is empty, contains a zero-weight voter, or overflows `u64` total weight.
    InvalidAuthoritySet,
    /// A precommit signature failed cryptographic verification.
    InvalidSignature,
    /// Encoded justification, authority list, or embedded ancestry header is malformed.
    Malformed,
    /// The unique GHOST block with `> 2/3` precommit weight does not match `commit.target`.
    TargetMismatch,
    /// A precommit voter is not present in the active authority set.
    UnknownVoter,
    /// `votes_ancestries` contains a header not visited by any precommit ancestry chain.
    UnusedAncestryHeader,
}

/// One decoded precommit entry produced by a codec adapter.
#[derive(Debug, Clone, Copy)]
pub struct DecodedPrecommit<Id, Sig> {
    /// Voted block hash.
    pub target_hash: [u8; HASH_BYTES],
    /// Voted block number.
    pub target_number: u32,
    /// Voter signature.
    pub signature: Sig,
    /// Voter authority identifier.
    pub id: Id,
}

/// One decoded precommit paired with the unconsumed trailing input slice.
#[derive(Debug, Clone, Copy)]
pub struct PrecommitStep<'bytes, Id, Sig> {
    /// Decoded precommit vote.
    pub precommit: DecodedPrecommit<Id, Sig>,
    /// Remaining unread bytes after this precommit.
    pub rest: &'bytes [u8],
}

/// Decoded framing of a `GrandpaJustification` ready for commit verification.
#[derive(Debug, Clone, Copy)]
pub struct JustificationFrame<'bytes> {
    /// GRANDPA round number.
    pub round: u64,
    /// Claimed commit target hash and number.
    pub target: CommitTarget,
    /// Number of signed precommits in `precommits_bytes`.
    pub precommit_count: usize,
    /// Validated encoded precommit entries (without length prefix).
    pub precommits_bytes: &'bytes [u8],
    /// Number of headers in `ancestries_bytes`.
    pub ancestry_count: usize,
    /// Validated encoded ancestry headers (without length prefix).
    pub ancestries_bytes: &'bytes [u8],
}

/// Computes the strict `> 2/3` GRANDPA supermajority threshold for non-zero `total_weight`:
/// `total_weight - (total_weight - 1) / 3`.
#[must_use]
pub const fn supermajority_threshold(total_weight: u64) -> Option<u64> {
    let Some(minus_one) = total_weight.checked_sub(1) else { return None };
    Some(total_weight - minus_one / 3)
}

/// Returns the caller workspace bytes needed to verify a justification with `authority_count`
/// authorities and `ancestry_count` headers in `votes_ancestries`, or `None` on overflow.
#[must_use]
pub const fn workspace_len(authority_count: usize, ancestry_count: usize) -> Option<usize> {
    let Some(ancestry_bytes) = ancestry_count.checked_mul(ANCESTRY_SLOT_BYTES) else {
        return None;
    };
    let voter_bytes = authority_count.div_ceil(4);
    ancestry_bytes.checked_add(voter_bytes)
}

/// Builds the exact 53-byte localized GRANDPA precommit signing payload.
#[must_use]
pub fn localized_precommit_payload(
    target_hash: &[u8; HASH_BYTES],
    target_number: u32,
    round: u64,
    set_id: u64,
) -> [u8; PRECOMMIT_PAYLOAD_BYTES] {
    let mut payload = [0_u8; PRECOMMIT_PAYLOAD_BYTES];
    let Some((tag_slot, rest)) = payload.split_first_chunk_mut::<1>() else { return payload };
    *tag_slot = [MESSAGE_PRECOMMIT_TAG];
    let Some((hash_slot, rest)) = rest.split_first_chunk_mut::<HASH_BYTES>() else {
        return payload;
    };
    *hash_slot = *target_hash;
    let Some((num_slot, rest)) = rest.split_first_chunk_mut::<U32_BYTES>() else {
        return payload;
    };
    *num_slot = target_number.to_le_bytes();
    let Some((round_slot, rest)) = rest.split_first_chunk_mut::<U64_BYTES>() else {
        return payload;
    };
    *round_slot = round.to_le_bytes();
    if let Some((set_slot, _)) = rest.split_first_chunk_mut::<U64_BYTES>() {
        *set_slot = set_id.to_le_bytes();
    }
    payload
}

/// Parses a `GrandpaJustification` prefix (`round`, `commit`, `votes_ancestries`) using
/// `decode_precommit` for each precommit entry, returning the validated frame and trailing bytes.
pub fn parse_justification_prefix<
    'input,
    Id,
    Sig,
    F: FnMut(&'input [u8]) -> Result<PrecommitStep<'input, Id, Sig>, CommitError>,
>(
    input: &'input [u8],
    mut decode_precommit: F,
) -> Result<(JustificationFrame<'input>, &'input [u8]), CommitError> {
    let (&round_bytes, rest) = input.split_first_chunk::<8>().ok_or(CommitError::Malformed)?;
    let round = u64::from_le_bytes(round_bytes);
    let (&target_hash, rest) =
        rest.split_first_chunk::<HASH_BYTES>().ok_or(CommitError::Malformed)?;
    let (&target_num_bytes, rest) = rest.split_first_chunk::<4>().ok_or(CommitError::Malformed)?;
    let target_number = u32::from_le_bytes(target_num_bytes);
    let (precommit_count, precommits_start) =
        sequence::decode_length(rest).map_err(|_err| CommitError::Malformed)?;
    let mut cursor = precommits_start;
    for _ in 0..precommit_count {
        cursor = decode_precommit(cursor)?.rest;
    }
    let precommits_len = precommits_start.len().saturating_sub(cursor.len());
    let precommits_bytes = precommits_start.get(..precommits_len).ok_or(CommitError::Malformed)?;
    let (ancestry_count, ancestries_start) =
        sequence::decode_length(cursor).map_err(|_err| CommitError::Malformed)?;
    let mut ancestry_cursor = ancestries_start;
    for _ in 0..ancestry_count {
        let (_, next) =
            Header::decode_prefix(ancestry_cursor).map_err(|_err| CommitError::Malformed)?;
        ancestry_cursor = next;
    }
    let ancestries_len = ancestries_start.len().saturating_sub(ancestry_cursor.len());
    let ancestries_bytes = ancestries_start.get(..ancestries_len).ok_or(CommitError::Malformed)?;
    Ok((
        JustificationFrame {
            round,
            target: CommitTarget { hash: target_hash, number: target_number },
            precommit_count,
            precommits_bytes,
            ancestry_count,
            ancestries_bytes,
        },
        ancestry_cursor,
    ))
}

/// Authority-set and signature adapter passed to [`verify_frame`].
pub trait SchemeAdapter<'bytes> {
    /// Decoded voter authority identifier.
    type Id;
    /// Decoded voter signature.
    type Sig: PartialEq;

    /// Returns `(authority_count, total_weight)` for the validated authority set.
    fn authority_summary(&self) -> Result<(usize, u64), CommitError>;

    /// Looks up `id` in the authority set, returning `(first_voter_index, combined_weight)`.
    fn lookup_voter(&self, id: &Self::Id) -> Option<(usize, u64)>;

    /// Decodes one signed precommit from the front of `input`.
    fn decode_precommit(
        &self,
        input: &'bytes [u8],
    ) -> Result<PrecommitStep<'bytes, Self::Id, Self::Sig>, CommitError>;

    /// Verifies `signature` by `id` over the 53-byte localized precommit `payload`.
    fn verify_signature(
        &mut self,
        payload: &[u8; PRECOMMIT_PAYLOAD_BYTES],
        id: &Self::Id,
        signature: &Self::Sig,
    ) -> bool;
}

/// Verifies a parsed [`JustificationFrame`] against `set_id` and `adapter` using `workspace`.
pub fn verify_frame<'bytes, A: SchemeAdapter<'bytes>>(
    frame: &JustificationFrame<'bytes>,
    set_id: u64,
    adapter: &mut A,
    workspace: &mut [u8],
) -> Result<VerifiedJustification, CommitError> {
    let (authority_count, total_weight) = adapter.authority_summary()?;
    let threshold =
        supermajority_threshold(total_weight).ok_or(CommitError::InvalidAuthoritySet)?;
    if frame.precommit_count == 0 {
        return Err(CommitError::EmptyCommit);
    }
    let required =
        workspace_len(authority_count, frame.ancestry_count).ok_or(CommitError::Malformed)?;
    if workspace.len() < required {
        return Err(CommitError::InsufficientWorkspace { required });
    }
    let base = find_base(frame, adapter)?;
    let ancestry_bytes_len =
        frame.ancestry_count.checked_mul(ANCESTRY_SLOT_BYTES).ok_or(CommitError::Malformed)?;
    let (ancestry_buf, rest_ws) =
        workspace.split_at_mut_checked(ancestry_bytes_len).ok_or(CommitError::Malformed)?;
    let voter_len = authority_count.div_ceil(4);
    let voter_states = rest_ws.get_mut(..voter_len).ok_or(CommitError::Malformed)?;
    voter_states.fill(0);
    let (slots, _) = ancestry_buf.as_chunks_mut::<ANCESTRY_SLOT_BYTES>();
    index_ancestries(frame.ancestries_bytes, &base, slots)?;
    let tally = tally_precommits(frame, set_id, &base, adapter, slots, voter_states)?;
    verify_ghost(frame, &base, tally, threshold, slots)
}

/// Finds the round base: the precommit target with the lowest block number.
fn find_base<'bytes, A: SchemeAdapter<'bytes>>(
    frame: &JustificationFrame<'bytes>,
    adapter: &A,
) -> Result<CommitTarget, CommitError> {
    let mut cursor = frame.precommits_bytes;
    let mut base: Option<CommitTarget> = None;
    for _ in 0..frame.precommit_count {
        let step = adapter.decode_precommit(cursor)?;
        cursor = step.rest;
        let vote = step.precommit;
        let replace = match base {
            None => true,
            Some(current) => vote.target_number < current.number,
        };
        if replace {
            base = Some(CommitTarget { hash: vote.target_hash, number: vote.target_number });
        }
    }
    base.ok_or(CommitError::EmptyCommit)
}

/// Indexes every header in `ancestries_bytes` into `slots`, rejecting duplicates and non-descendants.
fn index_ancestries(
    ancestries_bytes: &[u8],
    base: &CommitTarget,
    slots: &mut [[u8; ANCESTRY_SLOT_BYTES]],
) -> Result<(), CommitError> {
    let mut cursor = ancestries_bytes;
    let count = slots.len();
    for index in 0..count {
        let (header, next) =
            Header::decode_prefix(cursor).map_err(|_err| CommitError::Malformed)?;
        cursor = next;
        let number = header.number();
        let hash = header.hash();
        if number <= base.number || hash == base.hash {
            return Err(CommitError::InvalidAncestry);
        }
        let prior = slots.get(..index).ok_or(CommitError::Malformed)?;
        for existing in prior {
            if slot_hash(existing) == &hash {
                return Err(CommitError::InvalidAncestry);
            }
        }
        let slot = slots.get_mut(index).ok_or(CommitError::Malformed)?;
        write_slot(slot, &hash, header.parent_hash(), number);
    }
    Ok(())
}

/// Accumulated vote weights returned by [`tally_precommits`].
#[derive(Clone, Copy)]
struct Tally {
    /// Weight of non-equivocating voters credited to `base`.
    base_weight: u64,
    /// Total weight of equivocating voters (counted once on every block in the vote graph).
    equivocation_weight: u64,
}

/// How [`apply_vote_chain`] updates weights while walking an ancestry chain.
#[derive(Clone, Copy)]
enum ChainUpdate {
    /// Add `weight` to `base_weight` and every slot on the chain.
    Credit(u64),
    /// Subtract `weight` from `base_weight` and every slot on a previously credited chain.
    Undo(u64),
    /// Verify consecutive ancestry and mark slots visited without altering weights.
    MarkVisited,
}

/// Verifies every precommit voter, signature, equivocation, and ancestry path.
fn tally_precommits<'bytes, A: SchemeAdapter<'bytes>>(
    frame: &JustificationFrame<'bytes>,
    set_id: u64,
    base: &CommitTarget,
    adapter: &mut A,
    slots: &mut [[u8; ANCESTRY_SLOT_BYTES]],
    voter_states: &mut [u8],
) -> Result<Tally, CommitError> {
    let mut cursor = frame.precommits_bytes;
    let mut tally = Tally { base_weight: 0, equivocation_weight: 0 };
    for precommit_index in 0..frame.precommit_count {
        let step = adapter.decode_precommit(cursor)?;
        cursor = step.rest;
        let vote = step.precommit;
        let (voter_index, weight) =
            adapter.lookup_voter(&vote.id).ok_or(CommitError::UnknownVoter)?;
        let state = voter_state(voter_states, voter_index)?;
        let prior_target = match state {
            VOTER_UNSEEN => None,
            VOTER_ONCE => {
                let first = find_first_vote(frame, adapter, precommit_index, voter_index)?;
                if first.target_hash == vote.target_hash
                    && first.target_number == vote.target_number
                    && first.signature == vote.signature
                {
                    return Err(CommitError::DuplicateVoter);
                }
                Some(CommitTarget { hash: first.target_hash, number: first.target_number })
            }
            _ => return Err(CommitError::DuplicateVoter),
        };
        let payload =
            localized_precommit_payload(&vote.target_hash, vote.target_number, frame.round, set_id);
        if !adapter.verify_signature(&payload, &vote.id, &vote.signature) {
            return Err(CommitError::InvalidSignature);
        }
        let target = CommitTarget { hash: vote.target_hash, number: vote.target_number };
        match prior_target {
            None => {
                apply_vote_chain(
                    &target,
                    base,
                    ChainUpdate::Credit(weight),
                    slots,
                    &mut tally.base_weight,
                )?;
                record_voter_state(voter_states, voter_index, VOTER_ONCE)?;
            }
            Some(first_target) => {
                apply_vote_chain(
                    &target,
                    base,
                    ChainUpdate::MarkVisited,
                    slots,
                    &mut tally.base_weight,
                )?;
                apply_vote_chain(
                    &first_target,
                    base,
                    ChainUpdate::Undo(weight),
                    slots,
                    &mut tally.base_weight,
                )?;
                tally.equivocation_weight =
                    tally.equivocation_weight.checked_add(weight).ok_or(CommitError::Malformed)?;
                record_voter_state(voter_states, voter_index, VOTER_EQUIVOCATED)?;
            }
        }
    }
    Ok(tally)
}

/// Scans `0..limit` in `frame.precommits_bytes` to locate the first precommit by `voter_index`.
fn find_first_vote<'bytes, A: SchemeAdapter<'bytes>>(
    frame: &JustificationFrame<'bytes>,
    adapter: &A,
    limit: usize,
    target_voter: usize,
) -> Result<DecodedPrecommit<A::Id, A::Sig>, CommitError> {
    let mut cursor = frame.precommits_bytes;
    for _ in 0..limit {
        let step = adapter.decode_precommit(cursor)?;
        cursor = step.rest;
        if let Some((index, _)) = adapter.lookup_voter(&step.precommit.id)
            && index == target_voter
        {
            return Ok(step.precommit);
        }
    }
    Err(CommitError::Malformed)
}

/// Applies `update` to one weight accumulator.
const fn update_weight(total: &mut u64, update: ChainUpdate) -> Result<(), CommitError> {
    match update {
        ChainUpdate::Credit(weight) => match total.checked_add(weight) {
            Some(next) => {
                *total = next;
                Ok(())
            }
            None => Err(CommitError::Malformed),
        },
        ChainUpdate::Undo(weight) => match total.checked_sub(weight) {
            Some(next) => {
                *total = next;
                Ok(())
            }
            None => Err(CommitError::Malformed),
        },
        ChainUpdate::MarkVisited => Ok(()),
    }
}

/// Walks the consecutive ancestry chain from `target` down to `base`, marking visited headers and
/// applying `update` to weights along the unique path.
fn apply_vote_chain(
    target: &CommitTarget,
    base: &CommitTarget,
    update: ChainUpdate,
    slots: &mut [[u8; ANCESTRY_SLOT_BYTES]],
    base_weight: &mut u64,
) -> Result<(), CommitError> {
    if target.hash == base.hash {
        if target.number != base.number {
            return Err(CommitError::InvalidAncestry);
        }
        return update_weight(base_weight, update);
    }
    let mut current_idx =
        find_slot_index(slots, &target.hash).ok_or(CommitError::InvalidAncestry)?;
    let first_num = slot_number(slots.get(current_idx).ok_or(CommitError::Malformed)?);
    if first_num != target.number {
        return Err(CommitError::InvalidAncestry);
    }
    let max_steps = slots.len();
    for _ in 0..max_steps {
        let (prev_number, parent_hash) = {
            let slot = slots.get_mut(current_idx).ok_or(CommitError::Malformed)?;
            let mut weight = slot_weight(slot);
            update_weight(&mut weight, update)?;
            record_slot_visit(slot, weight);
            (slot_number(slot), *slot_parent(slot))
        };
        if parent_hash == base.hash {
            if base.number.checked_add(1) != Some(prev_number) {
                return Err(CommitError::InvalidAncestry);
            }
            return update_weight(base_weight, update);
        }
        let next_idx = find_slot_index(slots, &parent_hash).ok_or(CommitError::InvalidAncestry)?;
        let next_number = slot_number(slots.get(next_idx).ok_or(CommitError::Malformed)?);
        if next_number.checked_add(1) != Some(prev_number) {
            return Err(CommitError::InvalidAncestry);
        }
        current_idx = next_idx;
    }
    Err(CommitError::InvalidAncestry)
}

/// Verifies every ancestry header was visited and returns the verified outcome when the unique
/// `> 2/3` GHOST matches `frame.target`.
fn verify_ghost(
    frame: &JustificationFrame<'_>,
    base: &CommitTarget,
    tally: Tally,
    threshold: u64,
    slots: &[[u8; ANCESTRY_SLOT_BYTES]],
) -> Result<VerifiedJustification, CommitError> {
    let effective_base =
        tally.base_weight.checked_add(tally.equivocation_weight).ok_or(CommitError::Malformed)?;
    let mut best = if effective_base >= threshold { Some(*base) } else { None };
    let mut supermajority_slots: u64 = 0;
    for slot in slots {
        if !slot_visited(slot) {
            return Err(CommitError::UnusedAncestryHeader);
        }
        let effective = slot_weight(slot)
            .checked_add(tally.equivocation_weight)
            .ok_or(CommitError::Malformed)?;
        if effective >= threshold {
            supermajority_slots =
                supermajority_slots.checked_add(1).ok_or(CommitError::Malformed)?;
            let number = slot_number(slot);
            let replace = match best {
                None => true,
                Some(current) => number > current.number,
            };
            if replace {
                best = Some(CommitTarget { hash: *slot_hash(slot), number });
            }
        }
    }
    let ghost = best.ok_or(CommitError::InsufficientWeight)?;
    let expected_chain_slots = u64::from(ghost.number.saturating_sub(base.number));
    if supermajority_slots != expected_chain_slots || ghost != frame.target {
        return Err(CommitError::TargetMismatch);
    }
    Ok(VerifiedJustification {
        round: frame.round,
        target: ghost,
        precommit_count: frame.precommit_count,
    })
}

/// Reads the 2-bit state of `voter_index` from `voter_states`.
fn voter_state(voter_states: &[u8], voter_index: usize) -> Result<u8, CommitError> {
    let byte = *voter_states.get(voter_index / 4).ok_or(CommitError::Malformed)?;
    let shift = u32::try_from((voter_index % 4).saturating_mul(2)).unwrap_or(0);
    Ok(byte.wrapping_shr(shift) & 0b11)
}

/// Writes the 2-bit `state` of `voter_index` into `voter_states`.
fn record_voter_state(
    voter_states: &mut [u8],
    voter_index: usize,
    state: u8,
) -> Result<(), CommitError> {
    let byte = voter_states.get_mut(voter_index / 4).ok_or(CommitError::Malformed)?;
    let shift = u32::try_from((voter_index % 4).saturating_mul(2)).unwrap_or(0);
    let clear_mask = !(0b11_u8.wrapping_shl(shift));
    *byte = (*byte & clear_mask) | ((state & 0b11).wrapping_shl(shift));
    Ok(())
}

/// Finds the slot index matching `hash`.
fn find_slot_index(slots: &[[u8; ANCESTRY_SLOT_BYTES]], hash: &[u8; HASH_BYTES]) -> Option<usize> {
    slots.iter().position(|slot| slot_hash(slot) == hash)
}

/// Initializes an ancestry slot with `hash`, `parent_hash`, `number`, zero weight, and unvisited.
fn write_slot(
    slot: &mut [u8; ANCESTRY_SLOT_BYTES],
    hash: &[u8; HASH_BYTES],
    parent_hash: &[u8; HASH_BYTES],
    number: u32,
) {
    let Some((hash_dst, rest)) = slot.split_first_chunk_mut::<HASH_BYTES>() else { return };
    *hash_dst = *hash;
    let Some((parent_dst, rest)) = rest.split_first_chunk_mut::<HASH_BYTES>() else { return };
    *parent_dst = *parent_hash;
    let Some((weight_dst, rest)) = rest.split_first_chunk_mut::<U64_BYTES>() else { return };
    *weight_dst = 0_u64.to_le_bytes();
    let Some((num_dst, rest)) = rest.split_first_chunk_mut::<U32_BYTES>() else { return };
    *num_dst = number.to_le_bytes();
    if let Some((visited_dst, _)) = rest.split_first_mut() {
        *visited_dst = 0;
    }
}

/// Borrows the block hash stored in `slot`.
fn slot_hash(slot: &[u8; ANCESTRY_SLOT_BYTES]) -> &[u8; HASH_BYTES] {
    slot.first_chunk::<HASH_BYTES>().unwrap_or(&[0_u8; HASH_BYTES])
}

/// Borrows the parent hash stored in `slot`.
fn slot_parent(slot: &[u8; ANCESTRY_SLOT_BYTES]) -> &[u8; HASH_BYTES] {
    slot.get(SLOT_PARENT_OFFSET..SLOT_WEIGHT_OFFSET)
        .and_then(|bytes| <&[u8; HASH_BYTES]>::try_from(bytes).ok())
        .unwrap_or(&[0_u8; HASH_BYTES])
}

/// Reads accumulated precommit weight stored in `slot`.
fn slot_weight(slot: &[u8; ANCESTRY_SLOT_BYTES]) -> u64 {
    let bytes = slot
        .get(SLOT_WEIGHT_OFFSET..SLOT_NUMBER_OFFSET)
        .and_then(|bytes| <[u8; U64_BYTES]>::try_from(bytes).ok())
        .unwrap_or([0_u8; U64_BYTES]);
    u64::from_le_bytes(bytes)
}

/// Reads block number stored in `slot`.
fn slot_number(slot: &[u8; ANCESTRY_SLOT_BYTES]) -> u32 {
    let bytes = slot
        .get(SLOT_NUMBER_OFFSET..SLOT_VISITED_OFFSET)
        .and_then(|bytes| <[u8; U32_BYTES]>::try_from(bytes).ok())
        .unwrap_or([0_u8; U32_BYTES]);
    u32::from_le_bytes(bytes)
}

/// Returns whether `slot` was visited by at least one precommit ancestry path.
const fn slot_visited(slot: &[u8; ANCESTRY_SLOT_BYTES]) -> bool {
    slot[SLOT_VISITED_OFFSET] != 0
}

/// Records `slot`'s accumulated weight and marks it visited.
fn record_slot_visit(slot: &mut [u8; ANCESTRY_SLOT_BYTES], weight: u64) {
    if let Some(weight_slice) = slot.get_mut(SLOT_WEIGHT_OFFSET..SLOT_NUMBER_OFFSET)
        && let Some((weight_dst, _)) = weight_slice.split_first_chunk_mut::<U64_BYTES>()
    {
        *weight_dst = weight.to_le_bytes();
    }
    slot[SLOT_VISITED_OFFSET] = 1;
}

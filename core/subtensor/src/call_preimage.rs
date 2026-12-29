//! The call preimages a transaction's call refers to: each multisig or proxy call that names
//! another call by its hash, and the preimage that hashes to it.
//!
//! A relation records where its containing call and its `call_hash` lie in the transaction's
//! call. A preimage is a proof value of the same runtime's `RuntimeCall` whose BLAKE2b-256 is the
//! hash of at least one relation.

use core::error::Error;
use core::fmt;

use bittensor_crypto::hash;
use bittensor_metadata::cursor::{CursorError, Node, Shape};
use bittensor_metadata::decode::QueryError;
use bittensor_metadata::depth;
use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::value::ProofValueCursor;
use bittensor_metadata::proof::verify::VerifiedView;
use bittensor_metadata::registry::wire::ViewError;
use bittensor_metadata::registry::{Primitive, TypeDef, TypeId};
use bittensor_metadata::schema::{self, SchemaError};
use bittensor_metadata::value::Resolver as _;

use crate::{cast, versioned_order};

/// Bytes of a BLAKE2b-256 call hash.
pub const CALL_HASH_BYTES: usize = hash::BLAKE2_256_BYTES;

/// Bytes of a relation's record in a workspace: three `u32` fields and an optional `u32`.
pub const RELATION_BYTES: usize = 20;

/// The path of Subtensor's `RuntimeCall`.
const RUNTIME_CALL_PATH: [&[u8]; 2] = [b"node_subtensor_runtime", b"RuntimeCall"];

/// The field that holds the hash of the call a relation names.
const CALL_HASH: &[u8] = b"call_hash";

/// Fields of `Multisig::approve_as_multi` and `Multisig::approve_as_multi_safe`.
const APPROVE_AS_MULTI_FIELDS: &[&[u8]] =
    &[b"threshold", b"other_signatories", b"maybe_timepoint", CALL_HASH, b"max_weight"];

/// Fields of `Multisig::cancel_as_multi` and `Multisig::cancel_as_multi_safe`.
const CANCEL_AS_MULTI_FIELDS: &[&[u8]] =
    &[b"threshold", b"other_signatories", b"timepoint", CALL_HASH];

/// Fields of `Multisig::poke_deposit` and `Multisig::poke_deposit_safe`.
const POKE_DEPOSIT_FIELDS: &[&[u8]] = &[b"threshold", b"other_signatories", CALL_HASH];

/// Frames of the walk: one per depth a value reaches.
const FRAMES: usize = cast::widen_u8_to_usize(depth::MAX_TYPE_NESTING).saturating_add(1);

/// The `RuntimeCall` variants whose calls refer to another call by its hash, with the path of
/// the pallet call type and each relating call's fields.
const PALLETS: [Pallet; 2] = [
    Pallet {
        runtime_call: b"Multisig",
        path: &[b"pallet_multisig", b"pallet", b"Call"],
        calls: &[
            PalletCall { name: b"approve_as_multi", fields: APPROVE_AS_MULTI_FIELDS },
            PalletCall { name: b"cancel_as_multi", fields: CANCEL_AS_MULTI_FIELDS },
            PalletCall { name: b"poke_deposit", fields: POKE_DEPOSIT_FIELDS },
            PalletCall { name: b"approve_as_multi_safe", fields: APPROVE_AS_MULTI_FIELDS },
            PalletCall { name: b"cancel_as_multi_safe", fields: CANCEL_AS_MULTI_FIELDS },
            PalletCall { name: b"poke_deposit_safe", fields: POKE_DEPOSIT_FIELDS },
        ],
    },
    Pallet {
        runtime_call: b"Proxy",
        path: &[b"pallet_subtensor_proxy", b"pallet", b"Call"],
        calls: &[
            PalletCall { name: b"announce", fields: &[b"real", CALL_HASH] },
            PalletCall { name: b"remove_announcement", fields: &[b"real", CALL_HASH] },
            PalletCall { name: b"reject_announcement", fields: &[b"delegate", CALL_HASH] },
        ],
    },
];

/// A pallet whose calls relate to preimages.
#[derive(Debug, Clone, Copy)]
struct Pallet {
    /// The `RuntimeCall` variant of the pallet.
    runtime_call: &'static [u8],
    /// The path of the pallet's call type.
    path: &'static [&'static [u8]],
    /// The relating calls.
    calls: &'static [PalletCall],
}

/// A call that names another by its hash, with its fields in order.
#[derive(Debug, Clone, Copy)]
struct PalletCall {
    /// The variant name.
    name: &'static [u8],
    /// The field names.
    fields: &'static [&'static [u8]],
}

/// One relation: where the containing call and its call hash lie in the transaction's call, and
/// the preimage that hashes to it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Relation {
    /// The offset of the containing call.
    pub call_start: u32,
    /// The length of the containing call.
    pub call_len: u32,
    /// The offset of the call hash.
    pub call_hash_start: u32,
    /// The index of the preimage that hashes to the call hash.
    pub preimage_index: Option<u32>,
}

/// Why the relations of a call are not found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RelationError {
    /// The walk's state is not one a walk reaches.
    InvalidCursor,
    /// A compact wraps no compact-encodable integer.
    InvalidField,
    /// The records do not fit the relations.
    InvalidInput,
    /// The call or the metadata is malformed.
    Malformed,
    /// A relating pallet's types are not the ones Subtensor declares.
    MetadataMismatch,
    /// The value nests deeper than the nesting limit.
    NestingTooDeep,
    /// An offset or a count exceeds a `u32`.
    Overflow,
    /// A type id names no type of the proof.
    UnknownType,
}

impl fmt::Display for RelationError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidCursor => "call preimage cursor state is invalid",
            Self::InvalidField => "compact field does not wrap a compact integer",
            Self::InvalidInput => "relation records buffer cannot hold the relations",
            Self::Malformed => "call encoding or metadata proof is malformed",
            Self::MetadataMismatch => "relating pallet metadata does not match Subtensor",
            Self::NestingTooDeep => "call value exceeds the type nesting limit",
            Self::Overflow => "call preimage offset or count overflows u32",
            Self::UnknownType => "type identifier is missing from the metadata proof",
        })
    }
}

impl Error for RelationError {}

/// A preimage call with its BLAKE2b-256.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Preimage<'bytes> {
    /// The call.
    pub call: &'bytes [u8],
    /// The hash of the call.
    pub hash: [u8; CALL_HASH_BYTES],
}

/// Why a preimage does not belong to a transaction.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreimageError {
    /// The preimage's proof is of another metadata.
    ForeignMetadata,
    /// The preimage is not a `RuntimeCall`.
    NotRuntimeCall,
    /// The transaction's call type is a synthetic type of the proof.
    SyntheticCallType,
}

impl fmt::Display for PreimageError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::ForeignMetadata => "preimage proof belongs to different runtime metadata",
            Self::NotRuntimeCall => "preimage root type is not the runtime call type",
            Self::SyntheticCallType => "transaction call type is a synthetic proof type",
        })
    }
}

impl Error for PreimageError {}

/// Why two preimages are not distinct.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistinctError {
    /// The two calls are equal.
    PreimageDuplicate,
    /// Two different calls have one hash.
    PreimageHashCollision,
}

impl fmt::Display for DistinctError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::PreimageDuplicate => "preimage duplicates an earlier call",
            Self::PreimageHashCollision => "distinct preimage calls share the same hash",
        })
    }
}

impl Error for DistinctError {}

/// Why a relation's call hash is not read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HashError {
    /// The call hash lies outside the call.
    InvalidInput,
}

impl fmt::Display for HashError {
    // laws: unverified -- writes text through a trait object
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match *self {
            Self::InvalidInput => "call hash offset lies outside the encoded call",
        })
    }
}

impl Error for HashError {}

/// Packed tag bits in [`CallFrame::state`] (top 3 bits of `u32`).
const STAGE_SHIFT: u32 = 29;

/// Mask of the 29-bit payload in [`CallFrame::state`].
const STAGE_PAYLOAD_MASK: u32 = (1_u32 << STAGE_SHIFT) - 1;

/// Tag value for [`Stage::Closed`].
const STAGE_CLOSED: u32 = 0;

/// Tag value for [`Stage::Pending`].
const STAGE_PENDING: u32 = 1;

/// Tag value for [`Stage::Unrelated`].
const STAGE_UNRELATED: u32 = 2;

/// Tag value for [`Stage::CallHash`].
const STAGE_CALL_HASH: u32 = 3;

/// Tag value for [`Stage::Entry`].
const STAGE_ENTRY: u32 = 4;

/// Payload sentinel for `canonical: None` in [`Stage::Pending`].
const NO_PALLET: u32 = 3;

/// Whether a pending `RuntimeCall` variant carries exactly one child.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ChildCardinality {
    /// One child (the expected pallet call).
    Single,
    /// Zero or more than one child.
    ZeroOrMany,
}

/// What a frame of the walk knows of the value it opened.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    /// No `RuntimeCall` is open at this depth.
    Closed,
    /// A `RuntimeCall` is open and its pallet call not yet seen.
    Pending {
        /// The relating pallet the variant names.
        canonical: Option<usize>,
        /// Whether the variant carries exactly one child.
        cardinality: ChildCardinality,
    },
    /// A `RuntimeCall` of no relating call.
    Unrelated,
    /// A relating call whose `call_hash` is not yet seen.
    CallHash,
    /// A relating call, recorded at this index.
    Entry(usize),
}

/// A compact 8-byte `RuntimeCall` frame open at one depth of the walk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct CallFrame {
    /// The offset of the value.
    start: u32,
    /// Tag in bits 29..32 and compact stage payload in bits 0..29.
    packed_state: u32,
}

const _: () = assert!(
    size_of::<CallFrame>() == 8,
    "CallFrame is 8 bytes so [CallFrame; 65] stays 520 bytes on Cortex-M33"
);

impl CallFrame {
    /// A closed frame.
    const CLOSED: Self = Self { start: 0, packed_state: STAGE_CLOSED << STAGE_SHIFT };

    /// Returns whether this frame is closed.
    const fn is_closed(self) -> bool {
        (self.packed_state >> STAGE_SHIFT) == STAGE_CLOSED
    }

    /// Encodes `stage` into the compact `u32` representation.
    fn pack_stage(stage: &Stage) -> Result<u32, RelationError> {
        let (tag, payload) = match *stage {
            Stage::Closed => (STAGE_CLOSED, 0),
            Stage::Pending { canonical, cardinality } => {
                let pallet_bits = match canonical {
                    None => NO_PALLET,
                    Some(index) => {
                        let Ok(narrow) = u32::try_from(index) else {
                            return Err(RelationError::Overflow);
                        };
                        narrow
                    }
                };
                let single_bit = u32::from(cardinality == ChildCardinality::Single);
                (STAGE_PENDING, (pallet_bits << 1_u32) | single_bit)
            }
            Stage::Unrelated => (STAGE_UNRELATED, 0),
            Stage::CallHash => (STAGE_CALL_HASH, 0),
            Stage::Entry(index) => {
                let Ok(narrow) = u32::try_from(index) else { return Err(RelationError::Overflow) };
                if narrow > STAGE_PAYLOAD_MASK {
                    return Err(RelationError::Overflow);
                }
                (STAGE_ENTRY, narrow)
            }
        };
        Ok((tag << STAGE_SHIFT) | (payload & STAGE_PAYLOAD_MASK))
    }

    /// Decodes the compact `u32` representation back into a [`Stage`].
    fn stage(self) -> Stage {
        let tag = self.packed_state >> STAGE_SHIFT;
        let payload = self.packed_state & STAGE_PAYLOAD_MASK;
        match tag {
            STAGE_PENDING => {
                let pallet_bits = payload >> 1_u32;
                let canonical = if pallet_bits == NO_PALLET {
                    None
                } else {
                    Some(versioned_order::u32_to_usize(pallet_bits))
                };
                let cardinality = if (payload & 1) != 0 {
                    ChildCardinality::Single
                } else {
                    ChildCardinality::ZeroOrMany
                };
                Stage::Pending { canonical, cardinality }
            }
            STAGE_UNRELATED => Stage::Unrelated,
            STAGE_CALL_HASH => Stage::CallHash,
            STAGE_ENTRY => Stage::Entry(versioned_order::u32_to_usize(payload)),
            _ => Stage::Closed,
        }
    }
}

// laws: unverified -- derived Debug formats foreign bittensor_metadata Transaction reference
/// The walk over a transaction's call.
#[derive(Debug)]
struct Walk<'walk, 'bytes> {
    /// The transaction.
    transaction: &'walk Transaction<'bytes>,
    /// One frame per depth.
    frames: [CallFrame; FRAMES],
    /// The relations found.
    count: usize,
    /// The records the relations are written to.
    records: Option<&'walk mut [[u8; RELATION_BYTES]]>,
}

impl Relation {
    /// Returns the relation of `record`, or `None` when its presence word is neither zero nor
    /// one.
    #[must_use]
    pub const fn try_from_record(record: &[u8; RELATION_BYTES]) -> Option<Self> {
        let &[a0, a1, a2, a3, b0, b1, b2, b3, c0, c1, c2, c3, d0, d1, d2, d3, e0, e1, e2, e3] =
            record;
        let preimage_index =
            match (u32::from_le_bytes([d0, d1, d2, d3]), u32::from_le_bytes([e0, e1, e2, e3])) {
                (0, 0) => None,
                (1, index_value) => Some(index_value),
                _ => return None,
            };
        Some(Self {
            call_start: u32::from_le_bytes([a0, a1, a2, a3]),
            call_len: u32::from_le_bytes([b0, b1, b2, b3]),
            call_hash_start: u32::from_le_bytes([c0, c1, c2, c3]),
            preimage_index,
        })
    }

    // laws: unverified -- slices encoded call via core::slice::get range
    /// Returns the containing call in `call`.
    pub fn containing_call<'bytes>(
        &self,
        call: &'bytes [u8],
    ) -> Result<&'bytes [u8], RelationError> {
        let start = versioned_order::u32_to_usize(self.call_start);
        let end = start
            .checked_add(versioned_order::u32_to_usize(self.call_len))
            .ok_or(RelationError::Overflow)?;
        call.get(start..end).ok_or(RelationError::InvalidCursor)
    }

    // laws: unverified -- slices encoded call via core::slice::get and first_chunk
    /// Returns the call hash in `call`.
    pub fn call_hash<'bytes>(
        &self,
        call: &'bytes [u8],
    ) -> Result<&'bytes [u8; CALL_HASH_BYTES], HashError> {
        call.get(versioned_order::u32_to_usize(self.call_hash_start)..)
            .and_then(|rest| rest.first_chunk::<CALL_HASH_BYTES>())
            .ok_or(HashError::InvalidInput)
    }

    /// Returns the record a workspace holds.
    #[must_use]
    pub const fn to_record(self) -> [u8; RELATION_BYTES] {
        let (present, index) = match self.preimage_index {
            Some(index) => (1_u32, index),
            None => (0, 0),
        };
        let [a0, a1, a2, a3] = self.call_start.to_le_bytes();
        let [b0, b1, b2, b3] = self.call_len.to_le_bytes();
        let [c0, c1, c2, c3] = self.call_hash_start.to_le_bytes();
        let [d0, d1, d2, d3] = present.to_le_bytes();
        let [e0, e1, e2, e3] = index.to_le_bytes();
        [a0, a1, a2, a3, b0, b1, b2, b3, c0, c1, c2, c3, d0, d1, d2, d3, e0, e1, e2, e3]
    }
}

impl Preimage<'_> {
    // laws: unverified -- compares variable-length byte slices via slice equality
    /// Returns the preimage once it differs from `previous`.
    pub fn distinct_from(self, previous: &Preimage<'_>) -> Result<Self, DistinctError> {
        if previous.call == self.call {
            return Err(DistinctError::PreimageDuplicate);
        }
        if previous.hash == self.hash {
            return Err(DistinctError::PreimageHashCollision);
        }
        Ok(self)
    }
}

impl<'walk, 'bytes> Walk<'walk, 'bytes> {
    /// A walk over the call of `transaction` that writes to `records`, when given, once the call
    /// type is Subtensor's `RuntimeCall`.
    fn try_new(
        transaction: &'walk Transaction<'bytes>,
        records: Option<&'walk mut [[u8; RELATION_BYTES]]>,
    ) -> Result<Self, RelationError> {
        let view = transaction.parts().view();
        let call_type = view.resolve(view.call_ty()).map_err(query_error)?;
        if !schema::path_equals(&call_type.path, &RUNTIME_CALL_PATH).map_err(schema_error)? {
            return Err(RelationError::MetadataMismatch);
        }
        Ok(Self { transaction, frames: [CallFrame::CLOSED; FRAMES], count: 0, records })
    }

    /// Visits every node of the call.
    fn run(&mut self) -> Result<usize, RelationError> {
        let transaction = self.transaction;
        let call = transaction.call();
        let mut cursor = transaction.call_value_cursor();
        let mut frame_end: usize = 0;
        // Bound: each pass consumes one value node from `cursor` until the call ends.
        while let Some(node) = cursor.next_node().map_err(cursor_error)? {
            let start = relative_offset(call, node.encoded)?;
            let depth = usize::from(node.depth);
            self.close(depth, depth.max(frame_end), start)?;
            frame_end = depth.saturating_add(1);
            if let Some(open) = self.nearest(depth) {
                self.visit(open, &node, start)?;
            }
            if node.type_id == transaction.parts().view().call_ty() {
                self.open(&node, start)?;
            }
            cursor.skip_repeated_children(&node).map_err(cursor_error)?;
        }
        let Ok(end) = u32::try_from(call.len()) else { return Err(RelationError::Overflow) };
        self.close(0, frame_end, end)?;
        Ok(self.count)
    }

    /// Steps the frame at `open`, the nearest open `RuntimeCall` above `node`.
    fn visit(&mut self, open: usize, node: &Node<'_>, start: u32) -> Result<(), RelationError> {
        let view = self.transaction.parts().view();
        let frame = *self.frames.get(open).ok_or(RelationError::InvalidInput)?;
        let current_stage = frame.stage();
        let state = match current_stage {
            Stage::Pending { canonical, cardinality } => {
                pending(view, node, open, canonical, cardinality)?
            }
            Stage::CallHash if is_call_hash_field(node, open) => {
                let end = versioned_order::u32_to_usize(start)
                    .checked_add(CALL_HASH_BYTES)
                    .ok_or(RelationError::Overflow)?;
                if end > self.transaction.call().len() {
                    return Err(RelationError::MetadataMismatch);
                }
                let index = self.count;
                self.count = index.checked_add(1).ok_or(RelationError::Overflow)?;
                if let Some(records) = self.records.as_deref_mut() {
                    let relation = Relation {
                        call_start: frame.start,
                        call_len: 0,
                        call_hash_start: start,
                        preimage_index: None,
                    };
                    *records.get_mut(index).ok_or(RelationError::InvalidInput)? =
                        relation.to_record();
                }
                Stage::Entry(index)
            }
            Stage::Closed | Stage::Unrelated | Stage::CallHash | Stage::Entry(_) => current_stage,
        };
        let packed = CallFrame::pack_stage(&state)?;
        if let Some(slot) = self.frames.get_mut(open) {
            slot.packed_state = packed;
        }
        Ok(())
    }

    /// Opens a frame at the depth of `node`, a `RuntimeCall` value.
    fn open(&mut self, node: &Node<'_>, start: u32) -> Result<(), RelationError> {
        let variant = node.variant_name.ok_or(RelationError::MetadataMismatch)?;
        let mut canonical = None;
        for (index, pallet) in PALLETS.iter().enumerate() {
            if variant == pallet.runtime_call {
                canonical = Some(index);
            }
        }
        let cardinality = if node.child_count == 1 {
            ChildCardinality::Single
        } else {
            ChildCardinality::ZeroOrMany
        };
        let packed_state = CallFrame::pack_stage(&Stage::Pending { canonical, cardinality })?;
        let frame =
            self.frames.get_mut(usize::from(node.depth)).ok_or(RelationError::InvalidInput)?;
        *frame = CallFrame { start, packed_state };
        Ok(())
    }

    /// Returns the deepest frame above `depth` that is not closed.
    fn nearest(&self, depth: usize) -> Option<usize> {
        let above = self.frames.get(..depth)?;
        above.iter().rposition(|frame| !frame.is_closed())
    }

    /// Closes the frames from `first` up to `end` at offset `close`, recording the length of
    /// each relation they hold.
    fn close(&mut self, first: usize, end: usize, close: u32) -> Result<(), RelationError> {
        let frames = self.frames.get_mut(first..end).ok_or(RelationError::InvalidInput)?;
        for frame in frames {
            match frame.stage() {
                Stage::Pending { canonical: Some(_), cardinality: _ } | Stage::CallHash => {
                    return Err(RelationError::MetadataMismatch);
                }
                Stage::Entry(index) => {
                    if let Some(records) = self.records.as_deref_mut() {
                        let len = close.checked_sub(frame.start).ok_or(RelationError::Overflow)?;
                        let record = records.get_mut(index).ok_or(RelationError::InvalidInput)?;
                        let mut relation =
                            Relation::try_from_record(record).ok_or(RelationError::InvalidInput)?;
                        relation.call_len = len;
                        *record = relation.to_record();
                    }
                }
                Stage::Closed
                | Stage::Pending { canonical: None, cardinality: _ }
                | Stage::Unrelated => {}
            }
            *frame = CallFrame::CLOSED;
        }
        Ok(())
    }
}

// laws: unverified -- walks foreign bittensor_metadata Transaction value cursor
/// Counts the relations of the call of `transaction`, once its call type is Subtensor's
/// `RuntimeCall`.
pub fn count(transaction: &Transaction<'_>) -> Result<usize, RelationError> {
    Walk::try_new(transaction, None)?.run()
}

// laws: unverified -- walks foreign bittensor_metadata Transaction value cursor
/// Writes the relations of the call of `transaction` to `records`, each without a preimage, and
/// returns how many there are.
// reason: keeps `Walk`'s 520-byte frame array and `ValueCursor` out of `signing_transaction_init`'s
// stack frame, saving ~4.3 KB peak stack on Cortex-M33.
#[inline(never)]
pub fn relate(
    transaction: &Transaction<'_>,
    records: &mut [[u8; RELATION_BYTES]],
) -> Result<usize, RelationError> {
    Walk::try_new(transaction, Some(records))?.run()
}

// laws: unverified -- inspects foreign bittensor_metadata Transaction and ProofValueCursor
/// Returns the preimage `value` holds once its proof belongs to the metadata of `transaction` and
/// is a `RuntimeCall`.
pub fn admit<'bytes>(
    transaction: &Transaction<'_>,
    value: &ProofValueCursor<'bytes>,
) -> Result<Preimage<'bytes>, PreimageError> {
    admit_verified(transaction, value.view().digest(), value.root_type_id(), value.encoded())
}

// laws: unverified -- inspects foreign bittensor_metadata Transaction and hashes via bittensor_crypto
/// Checks a verified preimage's digest and root type against `transaction` and returns its
/// preimage record without needing a [`ProofValueCursor`].
pub fn admit_verified<'bytes>(
    transaction: &Transaction<'_>,
    value_digest: &[u8; CALL_HASH_BYTES],
    root_type_id: TypeId,
    call: &'bytes [u8],
) -> Result<Preimage<'bytes>, PreimageError> {
    let view = transaction.parts().view();
    if value_digest != view.digest() {
        return Err(PreimageError::ForeignMetadata);
    }
    let call_type = view.call_ty();
    if view.synthetic_start().is_some_and(|start| call_type.get() >= start) {
        return Err(PreimageError::SyntheticCallType);
    }
    if root_type_id != call_type {
        return Err(PreimageError::NotRuntimeCall);
    }
    let mut hash = [0_u8; CALL_HASH_BYTES];
    hash::blake2_256_public(call, &mut hash);
    Ok(Preimage { call, hash })
}

/// Returns whether a node is the `call_hash` field of the relating call opened at `open`.
fn is_call_hash_field(node: &Node<'_>, open: usize) -> bool {
    usize::from(node.depth) == open.saturating_add(2) && node.field_name == Some(CALL_HASH)
}

/// The state of a pending frame at `open` after its first child `node`.
fn pending(
    view: &VerifiedView<'_>,
    node: &Node<'_>,
    open: usize,
    canonical: Option<usize>,
    cardinality: ChildCardinality,
) -> Result<Stage, RelationError> {
    let path = view.resolve(node.type_id).map_err(query_error)?.path;
    let mut selected = None;
    for (index, pallet) in PALLETS.iter().enumerate() {
        if schema::path_equals(&path, pallet.path).map_err(schema_error)? {
            selected = Some(index);
        }
    }
    if let Some(index) = canonical
        && selected != Some(index)
    {
        return Err(RelationError::MetadataMismatch);
    }
    let Some(index) = selected else { return Ok(Stage::Unrelated) };
    if cardinality != ChildCardinality::Single || usize::from(node.depth) != open.saturating_add(1)
    {
        return Err(RelationError::MetadataMismatch);
    }
    let Shape::Variant(variant_index) = node.value else {
        return Err(RelationError::MetadataMismatch);
    };
    let variant = node.variant_name.ok_or(RelationError::MetadataMismatch)?;
    let calls = PALLETS.get(index).map(|pallet| pallet.calls).unwrap_or(&[]);
    for call in calls {
        if call.name == variant {
            validate_call_variant(view, node.type_id, variant_index, call)?;
            return Ok(Stage::CallHash);
        }
    }
    Ok(Stage::Unrelated)
}

/// Requires the variant at `variant_index` of `call_type` to match `call` and have exactly its
/// fields, with `call_hash` a hash.
fn validate_call_variant(
    view: &VerifiedView<'_>,
    call_type: TypeId,
    variant_index: u8,
    call: &PalletCall,
) -> Result<(), RelationError> {
    let TypeDef::Variant(variants) = view.type_def(call_type).map_err(query_error)? else {
        return Err(RelationError::MetadataMismatch);
    };
    let variant = variants
        .by_index(variant_index)
        .map_err(view_error)?
        .ok_or(RelationError::MetadataMismatch)?;
    if variant.name != call.name {
        return Err(RelationError::MetadataMismatch);
    }
    if usize::try_from(variant.fields.len()).ok() != Some(call.fields.len()) {
        return Err(RelationError::MetadataMismatch);
    }
    let mut fields = variant.fields.iter();
    for &expected in call.fields {
        let field = fields.next().ok_or(RelationError::MetadataMismatch)?.map_err(view_error)?;
        if field.name != Some(expected) {
            return Err(RelationError::MetadataMismatch);
        }
        if expected == CALL_HASH && !is_call_hash_type(view, field.ty)? {
            return Err(RelationError::MetadataMismatch);
        }
    }
    match fields.next() {
        None => Ok(()),
        Some(Ok(_)) => Err(RelationError::MetadataMismatch),
        Some(Err(failure)) => Err(view_error(failure)),
    }
}

/// Returns whether `type_id` is 32 bytes, through newtypes named `H256` or unnamed.
fn is_call_hash_type(view: &VerifiedView<'_>, type_id: TypeId) -> Result<bool, RelationError> {
    let mut current = type_id;
    for _ in 0..=depth::MAX_TYPE_NESTING {
        let resolved = view.resolve(current).map_err(query_error)?;
        if !resolved.path.is_empty()
            && !schema::path_equals(&resolved.path, &[schema::PRIMITIVE_TYPES, schema::H256])
                .map_err(schema_error)?
        {
            return Ok(false);
        }
        match resolved.type_def {
            TypeDef::Composite(fields) => {
                if fields.len() != 1 {
                    return Ok(false);
                }
                let mut iterator = fields.iter();
                let Some(field) = iterator.next().transpose().map_err(view_error)? else {
                    return Ok(false);
                };
                if iterator.next().transpose().map_err(view_error)?.is_some() {
                    return Ok(false);
                }
                current = field.ty;
            }
            TypeDef::Array { len, ty } => {
                if usize::try_from(len).ok() != Some(CALL_HASH_BYTES) {
                    return Ok(false);
                }
                let element = view.type_def(ty).map_err(query_error)?;
                return Ok(matches!(element, TypeDef::Primitive(Primitive::U8)));
            }
            TypeDef::Variant(_)
            | TypeDef::Sequence(_)
            | TypeDef::Tuple(_)
            | TypeDef::Primitive(_)
            | TypeDef::Compact(_)
            | TypeDef::BitSequence(_) => return Ok(false),
        }
    }
    Ok(false)
}

/// The offset of `child` in `base`.
fn relative_offset(base: &[u8], child: &[u8]) -> Result<u32, RelationError> {
    let offset = child
        .as_ptr()
        .addr()
        .checked_sub(base.as_ptr().addr())
        .ok_or(RelationError::InvalidInput)?;
    if offset > base.len() {
        return Err(RelationError::InvalidInput);
    }
    let Ok(offset) = u32::try_from(offset) else { return Err(RelationError::Overflow) };
    Ok(offset)
}

/// The relation error of a cursor step.
const fn cursor_error(failure: CursorError) -> RelationError {
    match failure {
        CursorError::Malformed => RelationError::Malformed,
        CursorError::UnknownType => RelationError::UnknownType,
        CursorError::InvalidField => RelationError::InvalidField,
        CursorError::InvalidCursor => RelationError::InvalidCursor,
        CursorError::NestingTooDeep => RelationError::NestingTooDeep,
    }
}

/// The relation error of a type lookup.
const fn query_error(failure: QueryError) -> RelationError {
    match failure {
        QueryError::Malformed => RelationError::Malformed,
        QueryError::UnknownType => RelationError::UnknownType,
    }
}

/// The relation error of a path comparison.
const fn schema_error(failure: SchemaError) -> RelationError {
    match failure {
        SchemaError::Malformed => RelationError::Malformed,
        SchemaError::UnknownType => RelationError::UnknownType,
        SchemaError::MetadataMismatch => RelationError::MetadataMismatch,
    }
}

/// The relation error of an unreadable registry record.
const fn view_error(failure: ViewError) -> RelationError {
    match failure {
        ViewError::Malformed => RelationError::Malformed,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;

    use bittensor_metadata::decode::census;
    use bittensor_metadata::decode::open::Metadata;
    use bittensor_metadata::proof::generate::{Generator, TransactionParts};
    use bittensor_metadata::proof::verify;
    use bittensor_metadata::proof::wire::DigestFields;
    use bittensor_scale::compact;
    use vectors::table::Row;
    use vectors::{call_preimage, signing};

    use super::*;

    /// Leaf count of the synthetic nesting-limit proof tree.
    const NESTING_PROOF_LEAVES: usize = 128;

    /// A relation whose call hash starts at `start`.
    const fn hash_at(start: u32) -> Relation {
        Relation { call_start: 0, call_len: 0, call_hash_start: start, preimage_index: None }
    }

    /// A relation whose containing call is `len` bytes from `start`.
    const fn call_at(start: u32, len: u32) -> Relation {
        Relation { call_start: start, call_len: len, call_hash_start: 0, preimage_index: None }
    }

    /// Parses the hex bytes of column `name` from `row`.
    fn cell_bytes(row: &Row, name: &str) -> Vec<u8> {
        let cell = row.get(name).unwrap();
        let mut bytes = alloc::vec![0_u8; cell.byte_len()];
        cell.parse_bytes_into(&mut bytes).unwrap();
        bytes
    }

    /// Appends the SCALE compact encoding of `value` to `output`.
    fn push_compact(value: usize, output: &mut Vec<u8>) {
        let mut buffer = [0_u8; compact::MAX_ENCODED_BYTES];
        let len = compact::encode_into(u128::try_from(value).unwrap(), &mut buffer).unwrap();
        output.extend_from_slice(&buffer[..len]);
    }

    #[test]
    fn distinct_preimages_reject_equal_hashes_without_conflating_duplicate_calls() {
        let first = [0_u8, 0, 4, 1];
        let second = [0_u8, 0, 4, 2];
        let mut first_hash = [0_u8; CALL_HASH_BYTES];
        hash::blake2_256(&first, &mut first_hash);
        let mut second_hash = [0_u8; CALL_HASH_BYTES];
        hash::blake2_256(&second, &mut second_hash);
        let earlier = Preimage { call: &first, hash: first_hash };
        let later = Preimage { call: &second, hash: second_hash };
        assert_eq!(later.distinct_from(&earlier), Ok(later));
        assert_eq!(earlier.distinct_from(&earlier), Err(DistinctError::PreimageDuplicate));
        let colliding = Preimage { call: &second, hash: first_hash };
        assert_eq!(colliding.distinct_from(&earlier), Err(DistinctError::PreimageHashCollision));
    }

    #[test]
    fn a_record_round_trips_every_relation() {
        for preimage_index in [None, Some(0), Some(7), Some(u32::MAX)] {
            let relation = Relation {
                call_start: 1,
                call_len: u32::MAX,
                call_hash_start: 0x0102_0304,
                preimage_index,
            };
            assert_eq!(Relation::try_from_record(&relation.to_record()), Some(relation));
        }
    }

    #[test]
    fn a_record_with_another_presence_word_is_refused() {
        let mut record =
            Relation { call_start: 0, call_len: 0, call_hash_start: 0, preimage_index: None }
                .to_record();
        record[12] = 2;
        assert_eq!(Relation::try_from_record(&record), None);
    }

    #[test]
    fn a_call_hash_must_lie_whole_inside_the_call() {
        let call = [0xAB_u8; 40];
        assert_eq!(hash_at(8).call_hash(&call), Ok(&[0xAB; CALL_HASH_BYTES]));
        assert_eq!(hash_at(9).call_hash(&call), Err(HashError::InvalidInput));
        assert_eq!(hash_at(41).call_hash(&call), Err(HashError::InvalidInput));
    }

    #[test]
    fn a_containing_call_must_end_inside_the_call() {
        let call = [1_u8, 2, 3, 4];
        assert_eq!(call_at(1, 2).containing_call(&call), Ok(&call[1..3]));
        assert_eq!(call_at(1, 4).containing_call(&call), Err(RelationError::InvalidCursor));
        assert_eq!(
            call_at(u32::MAX, u32::MAX).containing_call(&call),
            Err(RelationError::InvalidCursor)
        );
    }

    #[test]
    fn a_child_offset_must_lie_inside_its_base() {
        let base = [0_u8; 8];
        assert_eq!(relative_offset(&base, &base[3..]), Ok(3));
        assert_eq!(relative_offset(&base, &base[8..]), Ok(8));
        assert_eq!(relative_offset(&base[2..], &base), Err(RelationError::InvalidInput));
    }

    /// Builds a transaction proof, patched implicit bytes, and value envelope from `meta_bytes`.
    fn build_proof_and_envelope(
        meta_bytes: &[u8],
        preimage: &[u8],
        extension: &[u8],
        base_implicit: &[u8],
    ) -> (Vec<u8>, Vec<u8>, Vec<u8>) {
        let hash_offset = base_implicit.len() - CALL_HASH_BYTES;
        let mut work = alloc::vec![0_u8; census::workspace_len(meta_bytes).unwrap()];
        let metadata = Metadata::init(meta_bytes, &mut work).unwrap();
        let info = DigestFields {
            spec_version: metadata.spec_version(),
            spec_name: metadata.spec_name(),
            base58_prefix: metadata.ss58_prefix(),
            decimals: 9,
            token_symbol: b"TAO",
        };
        let mut implicit = Vec::from(base_implicit);
        let (spec_slot, rest) = implicit.split_first_chunk_mut::<4>().unwrap();
        *spec_slot = metadata.spec_version().to_le_bytes();
        let (tx_slot, _) = rest.split_first_chunk_mut::<4>().unwrap();
        *tx_slot = metadata.transaction_version().to_le_bytes();
        let parts = TransactionParts { call: preimage, extension, implicit: &implicit };
        let generator = Generator::transaction(&metadata, &parts, None, &info).unwrap();
        let mut scratch = alloc::vec![0_u8; generator.scratch_len()];
        let mut proof = alloc::vec![0_u8; generator.output_len().unwrap()];
        let written = generator.write(&mut scratch, &mut proof).unwrap();
        proof.truncate(written.len);
        for (slot, &byte) in implicit[hash_offset..].iter_mut().zip(&written.digest) {
            *slot = byte;
        }
        let call_ty = metadata.extrinsic().unwrap().header.call_ty;
        let preimage_gen = Generator::value(&metadata, call_ty, preimage, &info).unwrap();
        let mut vscratch = alloc::vec![0_u8; preimage_gen.scratch_len()];
        let mut envelope = alloc::vec![0_u8; preimage_gen.output_len().unwrap()];
        let written_val = preimage_gen.write(&mut vscratch, &mut envelope).unwrap();
        envelope.truncate(written_val.len);
        (proof, implicit, envelope)
    }

    #[test]
    fn admit_hashes_value_encoded_and_relate_enforces_runtime_call_path() {
        let preimage_row = call_preimage::PREIMAGE.rows().next().unwrap();
        let preimage = cell_bytes(&preimage_row, "preimage");
        let expected_hash = cell_bytes(&preimage_row, "call_hash");
        let tx_row = signing::TRANSACTION.rows().next().unwrap();
        let extension = cell_bytes(&tx_row, "extension");
        let base_implicit = cell_bytes(&tx_row, "implicit");

        // Valid metadata: admit binds directly to value.encoded().
        let (proof, implicit, envelope) = build_proof_and_envelope(
            subtensor_metadata::METADATA,
            &preimage,
            &extension,
            &base_implicit,
        );
        let mut tx_work = alloc::vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
        let transaction =
            Transaction::open(&proof, &preimage, &extension, &implicit, &mut tx_work).unwrap();
        let mut val_work = alloc::vec![0_u8; ProofValueCursor::scratch_len(&envelope).unwrap()];
        let value = ProofValueCursor::open(&envelope, &preimage, &mut val_work).unwrap();
        let admitted = admit(&transaction, &value).unwrap();
        assert_eq!(admitted.call, preimage.as_slice());
        assert_eq!(admitted.hash.as_slice(), expected_hash.as_slice());

        // Mutated RuntimeCall path: both count and relate reject with MetadataMismatch.
        let mut work =
            alloc::vec![0_u8; census::workspace_len(subtensor_metadata::METADATA).unwrap()];
        let metadata = Metadata::init(subtensor_metadata::METADATA, &mut work).unwrap();
        let call_portable = metadata.resolve(metadata.call_ty()).unwrap();
        let terminal = call_portable.path.iter().last().unwrap().unwrap();
        let offset = terminal.as_ptr().addr() - subtensor_metadata::METADATA.as_ptr().addr();
        let mut mutated = Vec::from(subtensor_metadata::METADATA);
        mutated[offset] ^= 1;

        let (mut_proof, mut_implicit, _) =
            build_proof_and_envelope(&mutated, &preimage, &extension, &base_implicit);
        let mut mut_work = alloc::vec![0_u8; Transaction::workspace_len(&mut_proof).unwrap()];
        let mut_tx =
            Transaction::open(&mut_proof, &preimage, &extension, &mut_implicit, &mut mut_work)
                .unwrap();
        assert_eq!(count(&mut_tx), Err(RelationError::MetadataMismatch));
        let mut records = [[0_u8; RELATION_BYTES]; 1];
        assert_eq!(relate(&mut_tx, &mut records), Err(RelationError::MetadataMismatch));
    }

    #[test]
    fn is_call_hash_type_accepts_nesting_at_exact_limit_and_rejects_beyond() {
        // Complete 128-leaf proof: leaf 0 = `[u8; 32]`, leaves 1..=65 = single-field unnamed
        // composites chaining down to leaf 0, leaves 66..128 = empty composites.
        let mut proof = Vec::new();
        push_compact(NESTING_PROOF_LEAVES, &mut proof);
        // Leaf 0: empty path (0), Array (3), len 32u32_le, TypeRef::U8 (3), id 0 (0).
        proof.extend_from_slice(&[0, 3]);
        proof.extend_from_slice(&32_u32.to_le_bytes());
        proof.extend_from_slice(&[3, 0]);
        // Leaves 1..=65: Composite wrapping leaf `id - 1` via TypeRef::PerId (22), then id.
        for id in 1..=(usize::from(depth::MAX_TYPE_NESTING) + 1) {
            proof.extend_from_slice(&[0, 0, 4, 0, 22]); // path [], Composite, 1 field, name None, PerId
            push_compact(id - 1, &mut proof);
            proof.push(0); // type_name None
            push_compact(id, &mut proof);
        }
        // Remaining padding leaves to complete a 128-leaf power-of-two tree with 0 sibling nodes.
        for id in (usize::from(depth::MAX_TYPE_NESTING) + 2)..NESTING_PROOF_LEAVES {
            proof.extend_from_slice(&[0, 0, 0]); // path [], Composite, 0 fields
            push_compact(id, &mut proof);
        }
        // Leaf tree indexes: 127..255.
        push_compact(NESTING_PROOF_LEAVES, &mut proof);
        for index in (NESTING_PROOF_LEAVES - 1)..(2 * NESTING_PROOF_LEAVES - 1) {
            proof.extend_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        }
        // 0 sibling nodes.
        proof.push(0);
        // ExtrinsicMetadata: version 4, address_ty = PerId(64), call_ty = PerId(65),
        // signature_ty = PerId(0), 0 extensions.
        proof.extend_from_slice(&[4, 22]);
        push_compact(usize::from(depth::MAX_TYPE_NESTING), &mut proof);
        proof.push(22);
        push_compact(usize::from(depth::MAX_TYPE_NESTING) + 1, &mut proof);
        proof.extend_from_slice(&[22, 0, 0]);
        // DigestFields: spec_version 1, spec_name "test", base58_prefix 42, decimals 9, "TAO".
        proof.extend_from_slice(&1_u32.to_le_bytes());
        proof.push(16);
        proof.extend_from_slice(b"test");
        proof.extend_from_slice(&42_u16.to_le_bytes());
        proof.push(9);
        proof.push(12);
        proof.extend_from_slice(b"TAO");

        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();

        // Exact MAX_TYPE_NESTING (64 wrappers around `[u8; 32]`) must be accepted.
        assert_eq!(
            is_call_hash_type(&view, TypeId::new(u32::from(depth::MAX_TYPE_NESTING))),
            Ok(true)
        );
        // One past MAX_TYPE_NESTING (65 wrappers) must be rejected.
        assert_eq!(
            is_call_hash_type(&view, TypeId::new(u32::from(depth::MAX_TYPE_NESTING) + 1)),
            Ok(false)
        );
    }

    /// Appends a SCALE-encoded string slice to `output`.
    fn push_text(text: &[u8], output: &mut Vec<u8>) {
        push_compact(text.len(), output);
        output.extend_from_slice(text);
    }

    /// Appends a type path to `output`.
    fn push_path(path: &[&[u8]], output: &mut Vec<u8>) {
        push_compact(path.len(), output);
        for segment in path {
            push_text(segment, output);
        }
    }

    /// Appends a named field with type reference bytes `type_ref` to `output`.
    fn push_named_field(name: &[u8], type_ref: &[u8], output: &mut Vec<u8>) {
        output.push(1);
        push_text(name, output);
        output.extend_from_slice(type_ref);
        output.push(0);
    }

    /// Appends one enum variant leaf to `output`.
    fn push_variant_leaf(
        path: &[&[u8]],
        name: &[u8],
        fields: &[(&[u8], &[u8])],
        index: usize,
        type_id: usize,
        output: &mut Vec<u8>,
    ) {
        push_path(path, output);
        output.push(1);
        push_text(name, output);
        push_compact(fields.len(), output);
        for &(field_name, type_ref) in fields {
            if field_name.is_empty() {
                output.push(0);
                output.extend_from_slice(type_ref);
                output.push(0);
            } else {
                push_named_field(field_name, type_ref, output);
            }
        }
        push_compact(index, output);
        push_compact(type_id, output);
    }

    /// Leaf count of the synthetic safe-multisig proof tree.
    const SAFE_PROOF_LEAVES: usize = 16;

    /// RFC-0078 `TypeRef` encoding for primitive `u8`.
    const U8_REF: &[u8] = &[3];

    /// RFC-0078 `TypeRef` encoding for primitive `u16`.
    const U16_REF: &[u8] = &[4];

    /// Type IDs in the synthetic safe-multisig proof.
    const HASH_ID: usize = 0;
    /// Type ID for the synthetic `other_signatories` sequence.
    const SIGNATORIES_ID: usize = 1;
    /// Type ID for `Vec<RuntimeCall>`.
    const CALLS_SEQ_ID: usize = 2;
    /// Type ID for `RuntimeCall`.
    const RUNTIME_CALL_ID: usize = 3;
    /// Type ID for `pallet_multisig::pallet::Call`.
    const MULTISIG_CALL_ID: usize = 4;
    /// Type ID for `pallet_utility::pallet::Call`.
    const UTILITY_CALL_ID: usize = 5;
    /// Type ID for `CheckMetadataHash` mode enum.
    const MODE_ID: usize = 6;
    /// Type ID for `Option<[u8; 32]>`.
    const OPTION_HASH_ID: usize = 7;
    /// Type ID for `CheckMetadataHash` explicit composite.
    const CHECK_META_ID: usize = 8;

    /// Builds a minimal complete RFC-0078 proof covering `RuntimeCall::{Multisig, Utility}` with
    /// legacy and `*_safe` multisig calls, together with its `CheckMetadataHash` implicit bytes.
    #[expect(
        clippy::too_many_lines,
        reason = "test helper builds one 16-leaf synthetic proof tree"
    )]
    fn build_safe_multisig_proof(call_hash_ref: &[u8]) -> (Vec<u8>, Vec<u8>) {
        let mut proof = Vec::new();
        push_compact(SAFE_PROOF_LEAVES, &mut proof);

        // Leaf 0: [u8; 32]
        proof.extend_from_slice(&[0, 3]);
        proof.extend_from_slice(&32_u32.to_le_bytes());
        proof.push(3);
        push_compact(HASH_ID, &mut proof);

        // Leaf 1: Sequence<u8>
        proof.extend_from_slice(&[0, 2, 3]);
        push_compact(SIGNATORIES_ID, &mut proof);

        // Leaf 2: Sequence<RuntimeCall>
        proof.extend_from_slice(&[0, 2, 22]);
        push_compact(RUNTIME_CALL_ID, &mut proof);
        push_compact(CALLS_SEQ_ID, &mut proof);

        // Leaves 3..=4: RuntimeCall variants (Multisig = 13, Utility = 24)
        let multisig_ref = [22_u8, 4_u8 << 2_u32];
        let utility_ref = [22_u8, 5_u8 << 2_u32];
        push_variant_leaf(
            &RUNTIME_CALL_PATH,
            b"Multisig",
            &[(b"", &multisig_ref)],
            13,
            RUNTIME_CALL_ID,
            &mut proof,
        );
        push_variant_leaf(
            &RUNTIME_CALL_PATH,
            b"Utility",
            &[(b"", &utility_ref)],
            24,
            RUNTIME_CALL_ID,
            &mut proof,
        );

        // Leaves 5..=11: pallet_multisig::pallet::Call variants
        let multisig_path: &[&[u8]] = &[b"pallet_multisig", b"pallet", b"Call"];
        let sigs_ref = [22_u8, 1_u8 << 2_u32];
        let approve_fields: &[(&[u8], &[u8])] = &[
            (b"threshold", U16_REF),
            (b"other_signatories", &sigs_ref),
            (b"maybe_timepoint", U8_REF),
            (CALL_HASH, call_hash_ref),
            (b"max_weight", U8_REF),
        ];
        let cancel_fields: &[(&[u8], &[u8])] = &[
            (b"threshold", U16_REF),
            (b"other_signatories", &sigs_ref),
            (b"timepoint", U8_REF),
            (CALL_HASH, call_hash_ref),
        ];
        let poke_fields: &[(&[u8], &[u8])] = &[
            (b"threshold", U16_REF),
            (b"other_signatories", &sigs_ref),
            (CALL_HASH, call_hash_ref),
        ];
        let runtime_call_ref = [22_u8, 3_u8 << 2_u32];
        for (name, fields, index) in [
            (b"approve_as_multi".as_slice(), approve_fields, 2_usize),
            (b"cancel_as_multi".as_slice(), cancel_fields, 3_usize),
            (b"poke_deposit".as_slice(), poke_fields, 4_usize),
            (
                b"as_multi_safe".as_slice(),
                &[(b"call".as_slice(), runtime_call_ref.as_slice())][..],
                6_usize,
            ),
            (b"approve_as_multi_safe".as_slice(), approve_fields, 7_usize),
            (b"cancel_as_multi_safe".as_slice(), cancel_fields, 8_usize),
            (b"poke_deposit_safe".as_slice(), poke_fields, 9_usize),
        ] {
            push_variant_leaf(multisig_path, name, fields, index, MULTISIG_CALL_ID, &mut proof);
        }

        // Leaf 12: pallet_utility::pallet::Call::batch
        let calls_seq_ref = [22_u8, 2_u8 << 2_u32];
        push_variant_leaf(
            &[b"pallet_utility", b"pallet", b"Call"],
            b"batch",
            &[(b"calls", &calls_seq_ref)],
            0,
            UTILITY_CALL_ID,
            &mut proof,
        );

        // Leaf 13: Mode::Enabled
        push_variant_leaf(&[], b"Enabled", &[], 1, MODE_ID, &mut proof);

        // Leaf 14: Option<[u8; 32]>::Some([u8; 32])
        let hash_ref = [22_u8, 0];
        push_variant_leaf(&[], b"Some", &[(b"", &hash_ref)], 1, OPTION_HASH_ID, &mut proof);

        // Leaf 15: CheckMetadataHash { mode: Mode }
        proof.extend_from_slice(&[0, 0, 4]); // path [], Composite, 1 field
        push_named_field(b"mode", &[22_u8, 6_u8 << 2_u32], &mut proof);
        push_compact(CHECK_META_ID, &mut proof);

        // Leaf tree indexes: 15..31
        push_compact(SAFE_PROOF_LEAVES, &mut proof);
        for index in (SAFE_PROOF_LEAVES - 1)..(2 * SAFE_PROOF_LEAVES - 1) {
            proof.extend_from_slice(&u32::try_from(index).unwrap().to_le_bytes());
        }
        // 0 sibling hashes.
        proof.push(0);
        // ExtrinsicMetadata: version 4, address = u8, call = RuntimeCall, signature = u8, 1 ext.
        proof.extend_from_slice(&[4, 3, 22]);
        push_compact(RUNTIME_CALL_ID, &mut proof);
        proof.push(3);
        push_compact(1, &mut proof);
        push_text(b"CheckMetadataHash", &mut proof);
        proof.push(22);
        push_compact(CHECK_META_ID, &mut proof);
        proof.push(22);
        push_compact(OPTION_HASH_ID, &mut proof);
        // DigestFields: spec_version 499, spec_name "node-subtensor", ss58 42, decimals 9, "TAO".
        proof.extend_from_slice(&499_u32.to_le_bytes());
        push_text(b"node-subtensor", &mut proof);
        proof.extend_from_slice(&42_u16.to_le_bytes());
        proof.push(9);
        push_text(b"TAO", &mut proof);

        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();
        let mut implicit = Vec::with_capacity(1 + CALL_HASH_BYTES);
        implicit.push(1);
        implicit.extend_from_slice(view.digest());
        (proof, implicit)
    }

    #[test]
    fn safe_multisig_calls_are_counted_and_related_alongside_legacy_calls() {
        let (proof, implicit) = build_safe_multisig_proof(&[22, 0]);
        let extension = [1_u8];
        let approve_hash = [0x11_u8; CALL_HASH_BYTES];
        let cancel_hash = [0x22_u8; CALL_HASH_BYTES];
        let poke_hash = [0x33_u8; CALL_HASH_BYTES];
        let legacy_hash = [0x44_u8; CALL_HASH_BYTES];

        // Encoded individual RuntimeCall::Multisig calls:
        let mut approve_safe = Vec::from([13_u8, 7, 2, 0, 0, 0]);
        approve_safe.extend_from_slice(&approve_hash);
        approve_safe.push(0);

        let mut cancel_safe = Vec::from([13_u8, 8, 2, 0, 0, 0]);
        cancel_safe.extend_from_slice(&cancel_hash);

        let mut poke_safe = Vec::from([13_u8, 9, 2, 0, 0]);
        poke_safe.extend_from_slice(&poke_hash);

        let mut legacy_poke = Vec::from([13_u8, 4, 2, 0, 0]);
        legacy_poke.extend_from_slice(&legacy_hash);

        // Check each *_safe call directly at root.
        for (call, expected_hash) in
            [(&approve_safe, &approve_hash), (&cancel_safe, &cancel_hash), (&poke_safe, &poke_hash)]
        {
            let mut work = alloc::vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
            let tx = Transaction::open(&proof, call, &extension, &implicit, &mut work).unwrap();
            assert_eq!(count(&tx), Ok(1));
            let mut records = [[0_u8; RELATION_BYTES]; 1];
            assert_eq!(relate(&tx, &mut records), Ok(1));
            let relation = Relation::try_from_record(&records[0]).unwrap();
            assert_eq!(relation.call_hash(tx.call()), Ok(expected_hash));
            assert_eq!(relation.containing_call(tx.call()), Ok(call.as_slice()));
            assert_eq!(relation.preimage_index, None);
        }

        // Check all 3 *_safe calls + 1 legacy call nested inside Utility::batch and as_multi_safe.
        let mut wrapped_poke = Vec::from([13_u8, 6]);
        wrapped_poke.extend_from_slice(&poke_safe);
        let mut batch = Vec::from([24_u8, 0]);
        push_compact(4, &mut batch);
        batch.extend_from_slice(&approve_safe);
        batch.extend_from_slice(&cancel_safe);
        batch.extend_from_slice(&wrapped_poke);
        batch.extend_from_slice(&legacy_poke);

        let mut work = alloc::vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
        let tx = Transaction::open(&proof, &batch, &extension, &implicit, &mut work).unwrap();
        assert_eq!(count(&tx), Ok(4));
        let mut records = [[0_u8; RELATION_BYTES]; 4];
        assert_eq!(relate(&tx, &mut records), Ok(4));
        let expected_calls: [(&[u8], &[u8; CALL_HASH_BYTES]); 4] = [
            (&approve_safe, &approve_hash),
            (&cancel_safe, &cancel_hash),
            (&poke_safe, &poke_hash),
            (&legacy_poke, &legacy_hash),
        ];
        for (record, (expected_call, expected_hash)) in records.iter().zip(expected_calls) {
            let relation = Relation::try_from_record(record).unwrap();
            assert_eq!(relation.call_hash(tx.call()), Ok(expected_hash));
            assert_eq!(relation.containing_call(tx.call()), Ok(expected_call));
        }
    }

    #[test]
    fn safe_multisig_call_with_wrong_call_hash_type_is_rejected() {
        // TypeRef 3 = u8 instead of [u8; 32].
        let (bad_proof, implicit) = build_safe_multisig_proof(&[3]);
        let call = [13_u8, 9, 2, 0, 0, 0xAB];
        let mut work = alloc::vec![0_u8; Transaction::workspace_len(&bad_proof).unwrap()];
        let tx = Transaction::open(&bad_proof, &call, &[1_u8], &implicit, &mut work).unwrap();
        assert_eq!(count(&tx), Err(RelationError::MetadataMismatch));
        let mut records = [[0_u8; RELATION_BYTES]; 1];
        assert_eq!(relate(&tx, &mut records), Err(RelationError::MetadataMismatch));
    }

    /// Builds an 8-leaf synthetic proof where `RuntimeCall::Multisig` has zero fields and
    /// `RuntimeCall::Proxy` has `announce` (index 0) and `remove_announcement` (index 1).
    fn build_zero_field_and_proxy_proof() -> (Vec<u8>, Vec<u8>) {
        let mut proof = Vec::new();
        push_compact(8, &mut proof);

        // Leaf 0: [u8; 32]
        proof.extend_from_slice(&[0, 3]);
        proof.extend_from_slice(&32_u32.to_le_bytes());
        proof.push(3);
        push_compact(0, &mut proof);

        // Leaf 1: RuntimeCall::Multisig (zero fields)
        push_variant_leaf(&RUNTIME_CALL_PATH, b"Multisig", &[], 13, 1, &mut proof);

        // Leaf 2: RuntimeCall::Proxy(pallet_subtensor_proxy::pallet::Call)
        let proxy_ref = [22_u8, 2_u8 << 2_u32];
        push_variant_leaf(&RUNTIME_CALL_PATH, b"Proxy", &[(b"", &proxy_ref)], 29, 1, &mut proof);

        // Leaves 3..=4: distinct variants on `pallet_subtensor_proxy::pallet::Call`
        let proxy_path: &[&[u8]] = &[b"pallet_subtensor_proxy", b"pallet", b"Call"];
        let hash_ref = [22_u8, 0];
        let fields = [(b"real".as_slice(), U8_REF), (CALL_HASH, &hash_ref)];
        push_variant_leaf(proxy_path, b"announce", &fields, 0, 2, &mut proof);
        push_variant_leaf(proxy_path, b"remove_announcement", &fields, 1, 2, &mut proof);

        // Leaves 5..=7: Mode::Enabled, Option<[u8; 32]>::Some, CheckMetadataHash { mode }.
        push_variant_leaf(&[], b"Enabled", &[], 1, 3, &mut proof);
        push_variant_leaf(&[], b"Some", &[(b"", &hash_ref)], 1, 4, &mut proof);
        proof.extend_from_slice(&[0, 0, 4]);
        push_named_field(b"mode", &[22_u8, 3_u8 << 2_u32], &mut proof);
        push_compact(5, &mut proof);

        // Leaf tree indexes: 7..15, 0 sibling hashes.
        push_compact(8, &mut proof);
        for index in 7_u32..15 {
            proof.extend_from_slice(&index.to_le_bytes());
        }
        proof.push(0);

        // ExtrinsicMetadata: v4, address=u8, call=RuntimeCall(1), sig=u8, 1 CheckMetadataHash ext.
        proof.extend_from_slice(&[4, 3, 22]);
        push_compact(1, &mut proof);
        proof.push(3);
        push_compact(1, &mut proof);
        push_text(b"CheckMetadataHash", &mut proof);
        proof.push(22);
        push_compact(5, &mut proof);
        proof.push(22);
        push_compact(4, &mut proof);
        proof.extend_from_slice(&499_u32.to_le_bytes());
        push_text(b"node-subtensor", &mut proof);
        proof.extend_from_slice(&42_u16.to_le_bytes());
        proof.push(9);
        push_text(b"TAO", &mut proof);

        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();
        let mut implicit = Vec::with_capacity(1 + CALL_HASH_BYTES);
        implicit.push(1);
        implicit.extend_from_slice(view.digest());
        (proof, implicit)
    }

    #[test]
    fn zero_field_relating_pallet_and_variant_index_binding_are_enforced() {
        let (proof, implicit) = build_zero_field_and_proxy_proof();
        let measurement = verify::measure(&proof).unwrap();
        let mut scratch = alloc::vec![0_u8; measurement.scratch_size];
        let view = verify::verified_view(&measurement, &mut scratch).unwrap();

        // Variant-index validation binds both index and variant name instead of scanning by name.
        assert_eq!(validate_call_variant(&view, TypeId::new(2), 0, &PALLETS[1].calls[0]), Ok(()));
        assert_eq!(
            validate_call_variant(&view, TypeId::new(2), 1, &PALLETS[1].calls[0]),
            Err(RelationError::MetadataMismatch)
        );
        assert_eq!(
            validate_call_variant(&view, TypeId::new(2), 9, &PALLETS[1].calls[0]),
            Err(RelationError::MetadataMismatch)
        );

        // Zero-field RuntimeCall::Multisig must fail on frame close instead of returning 0.
        let mut work = alloc::vec![0_u8; Transaction::workspace_len(&proof).unwrap()];
        let zero_field_tx =
            Transaction::open(&proof, &[13_u8], &[1_u8], &implicit, &mut work).unwrap();
        assert_eq!(count(&zero_field_tx), Err(RelationError::MetadataMismatch));
        let mut records = [[0_u8; RELATION_BYTES]; 1];
        assert_eq!(relate(&zero_field_tx, &mut records), Err(RelationError::MetadataMismatch));

        // Valid Proxy::announce (index 0) still counts and relates cleanly.
        let mut valid_call = Vec::from([29_u8, 0, 0x05]);
        valid_call.extend_from_slice(&[0xAB_u8; CALL_HASH_BYTES]);
        let valid_tx =
            Transaction::open(&proof, &valid_call, &[1_u8], &implicit, &mut work).unwrap();
        assert_eq!(count(&valid_tx), Ok(1));
        assert_eq!(relate(&valid_tx, &mut records), Ok(1));
    }
}

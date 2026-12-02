//! Tests of the call preimage exports over the pinned runtime: a signing transaction bound to the
//! preimage of each relation kind, the relation cursor, the views, the value and type path
//! cursors over both calls, and the rejection of forged, moved and raw carriers.

extern crate alloc;

mod admission;

use alloc::vec::Vec;
use core::ops::Range;

use crypto::hash;
use metadata::decode::Scope;
use metadata::decode::header::Version;
use metadata::decode::pallet::Pallet;
use metadata::proof::transaction::Transaction;
use metadata::registry::portable;
use metadata::registry::sequence::Element as _;
use runtime::extrinsic::SigningScheme;
use scale::compact;
use vectors::versioned_order;

use super::*;
use crate::crypto::account_ids::AccountId32;
use crate::metadata::open;
use crate::metadata::tests::{self, Carrier, Opened};
use crate::slice::{MutSlice, Scratch};
use crate::subtensor::signing_transaction::tests::{Era, Signing, TestSignature, TestSigner};
use crate::subtensor::signing_transaction::{self, CallPreimageInput};

/// The `RuntimeCall` type of the pinned metadata and of the metadata the tests change from it.
const RUNTIME_CALL: TypeId = TypeId::new(140);

/// The zero account.
const ZERO_ACCOUNT: AccountId32 = AccountId32 { bytes: [0; 32] };

/// A word of marker bytes.
const MARKER_WORD: *const () = ptr::without_provenance(usize::from_le_bytes(
    [signing_transaction::tests::MARKER; size_of::<usize>()],
));

/// The preimage vector: the preimage, its call hash and its envelope.
struct Preimage {
    /// The preimage call.
    call: Vec<u8>,
    /// Its BLAKE2b-256.
    hash: [u8; 32],
    /// Its proof value envelope.
    envelope: Vec<u8>,
}

impl Preimage {
    /// The vector's.
    fn vector() -> Self {
        let row = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
        let call = signing_transaction::tests::field(&row, "preimage");
        let hash =
            <[u8; 32]>::try_from(signing_transaction::tests::field(&row, "call_hash").as_slice())
                .unwrap();
        let envelope = envelope_of(&call);
        Self { call, hash, envelope }
    }

    /// The input lending the preimage.
    fn input(&self) -> CallPreimageInput {
        CallPreimageInput {
            envelope: signing_transaction::tests::lent(&self.envelope),
            call: signing_transaction::tests::lent(&self.call),
        }
    }
}

/// The type of a `VersionedOrder` in the pinned metadata.
const VERSIONED_ORDER_TYPE: u32 = 379;

/// The offset of the preimage index in a relation record.
const PREIMAGE_INDEX_AT: usize = 16;

/// A call that is not the vector's preimage and hashes to another call hash.
const SECOND_PREIMAGE: [u8; 5] = [0x00, 0x00, 0x08, 0xAA, 0xBB];

/// `System::authorize_upgrade` of a zero code hash: a call hash no relation names.
const AUTHORIZE_UPGRADE: [u8; 34] = {
    let mut call = [0_u8; 34];
    call[1] = 9;
    call
};

/// No scratch.
const NO_SCRATCH: Scratch = Scratch { ptr: ptr::null_mut(), len: 0 };

/// No workspace.
const NO_WORKSPACE: MutSlice = MutSlice { ptr: ptr::null_mut(), len: 0 };

/// The call each relation kind's root call makes, by kind.
const ROOT_CALLS: [&[u8]; 6] = [
    b"approve_as_multi",
    b"cancel_as_multi",
    b"poke_deposit",
    b"announce",
    b"remove_announcement",
    b"reject_announcement",
];

/// The pinned registry's type count, 802, as a compact; also the id of a type appended to it.
const TYPE_802: [u8; 2] = [0x89, 0x0C];

/// The type count 803, as a compact.
const TYPE_803: [u8; 2] = [0x8D, 0x0C];

/// The offset of the registry's type count, after the magic and the version.
const TYPE_COUNT_AT: usize = 5;

/// `Utility::batch` of two calls: its pallet and call indices and the compact count.
const BATCH_OF_TWO: [u8; 3] = [11, 0, 8];

/// The pinned registry: where each type's entry lies and where the pallets start.
struct Registry {
    /// The span of each type's entry, by type id.
    entries: Vec<Range<usize>>,
    /// The offset of the pallets, after the last entry.
    end: usize,
}

impl Registry {
    /// The pinned metadata's.
    fn pinned() -> Self {
        let (type_count, mut rest) =
            compact::decode::<u32>(&vectors::metadata::SUBTENSOR_SPEC452_V16[TYPE_COUNT_AT..])
                .unwrap();
        let mut entries = Vec::new();
        for type_id in 0..type_count {
            let start = offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, rest);
            let (portable_type, after) = portable::decode_portable_type(rest, type_count).unwrap();
            assert_eq!(portable_type.type_id, TypeId::new(type_id));
            rest = after;
            entries.push(start..offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, rest));
        }
        Self { entries, end: offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, rest) }
    }

    /// The offset of the calls of the pallet at `index`, after its storage entries.
    fn calls_offset(&self, index: u8) -> usize {
        let type_count = u32::try_from(self.entries.len()).unwrap();
        let scope = Scope { version: Version::V16, type_count };
        let (count, mut rest) =
            compact::decode::<u32>(&vectors::metadata::SUBTENSOR_SPEC452_V16[self.end..]).unwrap();
        for _ in 0..count {
            let (pallet, after) = Pallet::decode(rest, scope).unwrap();
            if pallet.index == index {
                let entries = pallet.storage.unwrap().entries.bytes();
                return offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, entries)
                    .checked_add(entries.len())
                    .unwrap();
            }
            rest = after;
        }
        panic!("no pallet has the index {index}")
    }
}

/// The envelope of `call` as one `RuntimeCall` of the pinned metadata.
fn envelope_of(call: &[u8]) -> Vec<u8> {
    envelope_in(vectors::metadata::SUBTENSOR_SPEC452_V16, None, call)
}

/// The proof value envelope of `encoded` as one value of `type_id` of `metadata_bytes`, or of
/// its `RuntimeCall` when `type_id` is `None`.
fn envelope_in(metadata_bytes: &[u8], type_id: Option<TypeId>, encoded: &[u8]) -> Vec<u8> {
    let root = type_id.unwrap_or(RUNTIME_CALL);
    let (envelope, _) = tests::recorded_proof(&tests::value_input(metadata_bytes, root, encoded));
    envelope
}

/// A cursor carrier of marker words.
const fn marker_cursor() -> CallPreimageCursor {
    CallPreimageCursor { storage: [MARKER_WORD; CURSOR_WORDS] }
}

/// A relation carrier of marker words.
const fn marker_relation() -> CallPreimageRelation {
    CallPreimageRelation { storage: [MARKER_WORD; CURSOR_WORDS] }
}

/// A value cursor carrier of marker words.
const fn marker_value_cursor() -> CallPreimageValueCursor {
    CallPreimageValueCursor { storage: [MARKER_WORD; VALUE_CURSOR_WORDS] }
}

/// A type path cursor carrier of marker words.
const fn marker_path_cursor() -> CallPreimageTypePathCursor {
    CallPreimageTypePathCursor { storage: [MARKER_WORD; TYPE_PATH_CURSOR_WORDS] }
}

/// A view of marker bytes.
const fn marker_view() -> CallPreimageView {
    CallPreimageView {
        containing_call: Slice {
            ptr: ptr::without_provenance(usize::from_le_bytes(
                [signing_transaction::tests::MARKER; size_of::<usize>()],
            )),
            len: 0xA5,
        },
        call_hash: [signing_transaction::tests::MARKER; 32],
        has_preimage: signing_transaction::tests::MARKER,
        tail: [signing_transaction::tests::MARKER; VIEW_TAIL],
    }
}

/// The relations of `signing`, through the cursor.
fn relations_of(signing: &Signing) -> Vec<CallPreimageRelation> {
    let mut cursor = marker_cursor();
    assert_eq!(cursor_init(signing, &mut cursor), Status::Ok);
    let mut relations = Vec::new();
    loop {
        let mut relation = marker_relation();
        let mut present = signing_transaction::tests::MARKER;
        let status = next_relation(&mut cursor, &mut relation, &mut present);
        assert_eq!(status, Status::Ok);
        if present == crate::runtime::FALSE {
            assert_eq!(relation, marker_relation());
            return relations;
        }
        assert_eq!(present, crate::runtime::TRUE);
        relations.push(relation);
    }
}

/// Starts `cursor` over the relations of `signing`.
fn cursor_init(signing: &Signing, cursor: &mut CallPreimageCursor) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        bittensor_metal_subtensor_signing_transaction_call_preimage_cursor_init(
            signing.handle(),
            Some(NonNull::from(cursor)),
        )
    }
}

/// Steps `cursor`.
fn next_relation(
    cursor: &mut CallPreimageCursor,
    relation: &mut CallPreimageRelation,
    present: &mut u8,
) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        bittensor_metal_subtensor_call_preimage_cursor_next(
            Some(NonNull::from(cursor)),
            Some(NonNull::from(relation)),
            Some(NonNull::from(present)),
        )
    }
}

/// The view of `relation`.
fn view_of(relation: CallPreimageRelation) -> (Status, CallPreimageView) {
    let mut written = marker_view();
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        bittensor_metal_subtensor_call_preimage_relation_view(
            Some(NonNull::from(&relation)),
            Some(NonNull::from(&mut written)),
        )
    };
    (status, written)
}

/// The bytes `borrowed` lends.
fn bytes_in(borrowed: Slice) -> Vec<u8> {
    // SAFETY: the slice lends bytes of a buffer the test owns, which outlives the read.
    let bytes = unsafe { borrowed.bytes() };
    Vec::from(bytes.unwrap())
}

/// Walks a value cursor to its end and returns the address of the root node's encoding, the
/// number of nodes and the root's type.
fn walk(cursor: &mut CallPreimageValueCursor) -> (usize, usize, u32) {
    let mut root = 0_usize;
    let mut root_type = 0_u32;
    let mut count = 0_usize;
    loop {
        let mut node = CursorNode::ZERO;
        let mut present = signing_transaction::tests::MARKER;
        assert_eq!(value_next(cursor, &mut node, &mut present), Status::Ok);
        if present == crate::runtime::FALSE {
            return (root, count, root_type);
        }
        if count == 0 {
            root = node.encoded.ptr.addr();
            root_type = node.type_id;
        }
        count = count.checked_add(1).unwrap();
    }
}

/// Steps the value cursor `cursor`.
fn value_next(
    cursor: &mut CallPreimageValueCursor,
    node: &mut CursorNode,
    present: &mut u8,
) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        bittensor_metal_subtensor_call_preimage_value_cursor_next(
            Some(NonNull::from(cursor)),
            Some(NonNull::from(node)),
            Some(NonNull::from(present)),
        )
    }
}

/// A type path cursor over the path of `type_id` in the proof of `relation`'s call from
/// `source`.
fn path_cursor(
    relation: CallPreimageRelation,
    type_id: u32,
    source: u32,
) -> (Status, CallPreimageTypePathCursor) {
    let mut cursor = marker_path_cursor();
    let lent_relation = Some(NonNull::from(&relation));
    let output = Some(NonNull::from(&mut cursor));
    let status = if source == CONTAINING_CALL {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(lent_relation, type_id, output)
        }
    } else {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(lent_relation, type_id, output)
        }
    };
    (status, cursor)
}

/// Steps the type path cursor `cursor`.
fn segment_next(
    cursor: &mut CallPreimageTypePathCursor,
    segment: &mut Slice,
    present: &mut u8,
) -> Status {
    // SAFETY: every buffer outlives the call.
    unsafe {
        bittensor_metal_subtensor_call_preimage_type_path_cursor_next(
            Some(NonNull::from(cursor)),
            Some(NonNull::from(segment)),
            Some(NonNull::from(present)),
        )
    }
}

/// The segments of the path of `type_id` in the proof of `relation`'s call from `source`.
fn path_of(relation: CallPreimageRelation, type_id: u32, source: u32) -> (Status, Vec<Vec<u8>>) {
    let (status, mut cursor) = path_cursor(relation, type_id, source);
    if status != Status::Ok {
        assert_eq!(cursor, marker_path_cursor());
        return (status, Vec::new());
    }
    let mut segments = Vec::new();
    loop {
        let mut segment = Slice { ptr: ptr::null(), len: 0 };
        let mut present = signing_transaction::tests::MARKER;
        assert_eq!(segment_next(&mut cursor, &mut segment, &mut present), Status::Ok);
        if present == crate::runtime::FALSE {
            return (Status::Ok, segments);
        }
        segments.push(bytes_in(segment));
    }
}

/// A value cursor over `relation`'s call from `source`.
fn value_cursor(relation: CallPreimageRelation, source: u32) -> (Status, CallPreimageValueCursor) {
    let mut cursor = marker_value_cursor();
    let lent_relation = Some(NonNull::from(&relation));
    let output = Some(NonNull::from(&mut cursor));
    let status = if source == CONTAINING_CALL {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(
                lent_relation,
                output,
            )
        }
    } else {
        // SAFETY: every buffer outlives the call.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
                lent_relation,
                output,
            )
        }
    };
    (status, cursor)
}

/// Runs the relation export `operation` names over `raw`.
fn relation_operation(
    operation: u8,
    raw: Option<NonNull<CallPreimageRelation>>,
    written: &mut CallPreimageView,
    value: &mut CallPreimageValueCursor,
    path: &mut CallPreimageTypePathCursor,
) -> Status {
    let written = Some(NonNull::from(written));
    let value = Some(NonNull::from(value));
    let path = Some(NonNull::from(path));
    match operation {
        // SAFETY: the relation is null or a misaligned pointer the export rejects before
        // reading; the output outlives the call.
        0 => unsafe { bittensor_metal_subtensor_call_preimage_relation_view(raw, written) },
        // SAFETY: as above.
        1 => unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(
                raw, value,
            )
        },
        // SAFETY: as above.
        2 => unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
                raw, value,
            )
        },
        // SAFETY: as above.
        3 => unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(raw, 0, path)
        },
        // SAFETY: as above.
        _ => unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(raw, 0, path)
        },
    }
}

/// The relation state a cursor or relation carrier holds.
fn state_of<Carrier>(carrier: &mut Carrier) -> &mut RelationReference {
    // SAFETY: the carrier is a cursor or a relation, which holds a relation state at its
    // alignment.
    unsafe { NonNull::from(carrier).cast::<RelationReference>().as_mut() }
}

/// Changes `state` as forgery `forge` does: its transaction word zeroed, its tag changed, or
/// its index set to `past`.
const fn forge_state(state: &mut RelationReference, forge: u8, past: u32) {
    match forge {
        0 => state.transaction = ptr::null(),
        1 => state.tag ^= 1,
        _ => state.index = past,
    }
}

/// Checks that an empty envelope or call is an invalid argument to an init over `call`, which
/// writes nothing and leaves the proof transaction available.
fn assert_empty_inputs_rejected(signing: &Signing, call: &[u8], input: &CallPreimageInput) {
    let empties = [
        CallPreimageInput { envelope: Slice { ptr: input.envelope.ptr, len: 0 }, call: input.call },
        CallPreimageInput { envelope: input.envelope, call: Slice { ptr: input.call.ptr, len: 0 } },
    ];
    for empty in empties {
        let mut other = Signing::of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &ZERO_ACCOUNT,
            call,
            &[*input],
            Era::Mortal,
        )
        .unwrap();
        other.rebound(alloc::vec![empty]);
        let measurement = other.measurement();
        let transaction_before = Vec::from(other.proven().workspace());
        let mut workspace = alloc::vec![u64::from_le_bytes([signing_transaction::tests::MARKER; 8]); measurement.workspace.div_ceil(8)];
        let workspace_before = workspace.clone();
        let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measurement.workspace };
        let mut scratch = alloc::vec![0_u64; measurement.scratch.div_ceil(8)];
        let scratch_lent = Scratch { ptr: scratch.as_mut_ptr().cast(), len: measurement.scratch };
        let no_room = MutSlice { ptr: ptr::null_mut(), len: 0 };
        let mut measured = signing_transaction::tests::UNTOUCHED;
        let mut returned = signing.handle();
        let constructing =
            other.init(&ZERO_ACCOUNT, scratch_lent, room, &mut measured, Some(&mut returned));
        let measuring = other.init(&ZERO_ACCOUNT, scratch_lent, no_room, &mut measured, None);
        assert_eq!([constructing, measuring], [Status::InvalidArgument; 2]);
        assert_eq!(measured, signing_transaction::tests::UNTOUCHED);
        assert_eq!(returned, signing.handle());
        assert_eq!(other.proven().workspace(), transaction_before.as_slice());
        assert_eq!(workspace, workspace_before);
        assert!(other.proven().available());
    }
}

/// Checks that a cursor whose transaction word is zero, whose tag changed or whose index is
/// past the relations is an invalid argument that writes nothing.
fn assert_forged_cursors_rejected(signing: &Signing) {
    let mut cursor = marker_cursor();
    assert_eq!(cursor_init(signing, &mut cursor), Status::Ok);
    assert_eq!(cursor.storage[0].addr(), signing.handle().unwrap().addr().get());
    for forge in 0..3 {
        let mut forged = cursor;
        forge_state(state_of(&mut forged), forge, 2);
        let before = forged;
        let mut untouched = marker_relation();
        let mut present = signing_transaction::tests::MARKER;
        assert_eq!(
            next_relation(&mut forged, &mut untouched, &mut present),
            Status::InvalidArgument
        );
        assert_eq!(forged, before);
        assert_eq!(untouched, marker_relation());
        assert_eq!(present, signing_transaction::tests::MARKER);
    }
}

/// Checks that a forged `relation` has no view.
fn assert_forged_relations_rejected(relation: CallPreimageRelation) {
    for forge in 0..3 {
        let mut forged = relation;
        forge_state(state_of(&mut forged), forge, 1);
        let (status, written) = view_of(forged);
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!(written.call_hash, [signing_transaction::tests::MARKER; 32]);
        assert_eq!(written.has_preimage, signing_transaction::tests::MARKER);
    }
}

/// Checks the value and type path cursors over `relation`'s call from `source`, whose root
/// encoding starts at `root`: a cursor whose source changed is refused, and the walk ends at a
/// `RuntimeCall`.
fn assert_source_walks(relation: CallPreimageRelation, source: u32, root: *const u8) {
    let (status, mut cursor) = value_cursor(relation, source);
    assert_eq!(status, Status::Ok);
    let mut substituted = cursor;
    // SAFETY: the carrier holds a value walk at its alignment.
    let walk_state =
        unsafe { NonNull::from(&mut substituted).cast::<PreimageValueWalk>().as_mut() };
    walk_state.source ^= 1;
    let before = substituted;
    let mut node = CursorNode::ZERO;
    let mut present = signing_transaction::tests::MARKER;
    assert_eq!(value_next(&mut substituted, &mut node, &mut present), Status::InvalidArgument);
    assert_eq!(substituted, before);
    assert_eq!(present, signing_transaction::tests::MARKER);
    let (root_at, count, root_type) = walk(&mut cursor);
    assert_eq!(root_at, root.addr());
    assert!(count > 1);
    let (path_status, segments) = path_of(relation, root_type, source);
    assert_eq!(path_status, Status::Ok);
    assert_eq!(segments.last().map(Vec::as_slice), Some(b"RuntimeCall".as_slice()));
    assert_eq!(path_of(relation, u32::MAX, source).0, Status::MetadataProofIncomplete);
}

/// Checks that `signing` refuses an empty output, a short one and another message's
/// signature, and leaves `output`, whose length is the signed extrinsic's.
fn assert_final_refusals(
    signing: &Signing,
    signer: &TestSigner,
    message: &[u8],
    signature: &TestSignature,
    output: &mut [u8],
) {
    let required = output.len();
    let mut measured = 0_usize;
    let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
    assert_eq!(
        signing_transaction::tests::encode_final(signing.handle(), signature, empty, &mut measured),
        Status::OutputTooSmall
    );
    assert_eq!(measured, required);
    let mut written = 0xA5_usize;
    let short = MutSlice { ptr: output.as_mut_ptr(), len: required.checked_sub(1).unwrap() };
    assert_eq!(
        signing_transaction::tests::encode_final(signing.handle(), signature, short, &mut written),
        Status::OutputTooSmall
    );
    assert_eq!(written, required);
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    let mut changed = Vec::from(message);
    changed[0] ^= 1;
    let wrong = signer.sign(&changed);
    written = 0xA5;
    let whole = MutSlice { ptr: output.as_mut_ptr(), len: required };
    assert_eq!(
        signing_transaction::tests::encode_final(signing.handle(), &wrong, whole, &mut written),
        Status::CryptoVerificationFailed
    );
    assert_eq!(written, 0xA5);
    assert!(output.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
}

/// Checks that an output inside either workspace of `signing` overlaps it.
fn assert_workspaces_overlap(signing: &Signing, signature: &TestSignature, required: usize) {
    let len = required.min(signing.measurement().workspace);
    let signing_room = MutSlice { ptr: signing.handle().unwrap().as_ptr().cast(), len };
    let proof_room = MutSlice { ptr: signing.proven().handle().unwrap().as_ptr().cast(), len: 1 };
    for room in [signing_room, proof_room] {
        let mut written = 0xA5_usize;
        assert_eq!(
            signing_transaction::tests::encode_final(
                signing.handle(),
                signature,
                room,
                &mut written
            ),
            Status::OverlappingRanges
        );
        assert_eq!(written, 0xA5);
    }
}

#[test]
fn preimage_relation_index_and_source_fit_their_complete_word() {
    for (source, high_bit) in [(CONTAINING_CALL, 0), (PREIMAGE_CALL, 0x8000_0000_u32)] {
        for index in [0_u32, 1, 0x7FFF_FFFF] {
            let word = relation_word(usize::try_from(index).unwrap(), source).unwrap();
            assert_eq!(word, high_bit | index);
        }
        assert_eq!(relation_word(0x8000_0000, source), Err(Status::InvalidArgument));
        let max = usize::try_from(u32::MAX).unwrap();
        assert_eq!(relation_word(max, source), Err(Status::InvalidArgument));
    }
}

#[test]
fn call_preimage_relation_c_boundary_rejects_raw_carriers_atomically() {
    let mut backing = [u64::from_le_bytes([signing_transaction::tests::MARKER; 8]); 3];
    let before = backing;
    let misaligned =
        NonNull::new(backing.as_mut_ptr().cast::<CallPreimageRelation>().wrapping_byte_add(1));
    for raw in [None, misaligned] {
        for operation in 0_u8..5 {
            let mut written = marker_view();
            let mut value = marker_value_cursor();
            let mut path = marker_path_cursor();
            let status = relation_operation(operation, raw, &mut written, &mut value, &mut path);
            assert_eq!(backing, before);
            assert_eq!(written.call_hash, [signing_transaction::tests::MARKER; 32]);
            assert_eq!(written.has_preimage, signing_transaction::tests::MARKER);
            assert_eq!(value, marker_value_cursor());
            assert_eq!(path, marker_path_cursor());
            let expected =
                if raw.is_some() { Status::MisalignedBuffer } else { Status::InvalidArgument };
            assert_eq!(status, expected, "operation {operation}");
        }
    }
}

/// Checks a null argument or overlap against a relation a valid signing cursor wrote.
fn assert_relation_admission<
    T,
    Read: Fn(Option<NonNull<CallPreimageRelation>>, Option<NonNull<T>>) -> Status,
>(
    relation: CallPreimageRelation,
    read: Read,
) {
    let mut output = Carrier::of::<T>(signing_transaction::tests::MARKER);
    assert_eq!(read(None, output.as_ptr()), Status::InvalidArgument);
    assert!(output.bytes().iter().all(|&byte| byte == signing_transaction::tests::MARKER));
    assert_eq!(read(Some(NonNull::from(&relation)), None), Status::InvalidArgument);
    assert_eq!(read(Some(NonNull::from(&relation)), output.as_ptr()), Status::Ok);

    let relation_bytes = size_of::<CallPreimageRelation>();
    let bytes = relation_bytes.max(size_of::<T>());
    let mut shared = Carrier::filled(bytes, signing_transaction::tests::MARKER);
    shared.put(0, relation);
    let carrier = shared.as_ptr::<CallPreimageRelation>();
    assert_eq!(read(carrier, carrier.map(NonNull::cast)), Status::OverlappingRanges);
    assert_eq!(shared.read::<CallPreimageRelation>(0), relation);
    let tail = shared.bytes().get(relation_bytes..).unwrap();
    assert!(tail.iter().all(|&byte| byte == signing_transaction::tests::MARKER));
}

/// Exercises every relation export that takes only a relation and a writable carrier.
fn assert_relation_output_admission(relation: CallPreimageRelation) {
    let (status, mut value) = value_cursor(relation, CONTAINING_CALL);
    assert_eq!(status, Status::Ok);
    let mut root = CursorNode::ZERO;
    let mut present = signing_transaction::tests::MARKER;
    assert_eq!(value_next(&mut value, &mut root, &mut present), Status::Ok);
    assert_eq!(present, crate::runtime::TRUE);
    let type_id = root.type_id;
    assert_relation_admission(relation, |carrier, output| {
        // SAFETY: the relation's owner is live. Each non-null pointer is aligned and
        // has enough memory for its carrier. Overlap is rejected before writing.
        unsafe { bittensor_metal_subtensor_call_preimage_relation_view(carrier, output) }
    });
    assert_relation_admission(relation, |carrier, output| {
        // SAFETY: as above.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_value_cursor_init(
                carrier, output,
            )
        }
    });
    assert_relation_admission(relation, |carrier, output| {
        // SAFETY: as above.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_value_cursor_init(
                carrier, output,
            )
        }
    });
    assert_relation_admission(relation, |carrier, output| {
        // SAFETY: as above.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_containing_call_type_path_cursor_type_init(
                carrier, type_id, output,
            )
        }
    });
    assert_relation_admission(relation, |carrier, output| {
        // SAFETY: as above.
        unsafe {
            bittensor_metal_subtensor_call_preimage_relation_preimage_call_type_path_cursor_type_init(
                carrier, type_id, output,
            )
        }
    });
}

#[test]
fn signing_transaction_binds_every_source_defined_runtime_call_preimage_relation() {
    let preimage = Preimage::vector();
    let input = preimage.input();
    for (kind, root) in vectors::call_preimage::ROOTS.rows().enumerate() {
        let call = signing_transaction::tests::field(&root, "call");
        let signing = Signing::of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &ZERO_ACCOUNT,
            &call,
            &[input],
            Era::Mortal,
        )
        .unwrap();
        if kind == 0 {
            assert_empty_inputs_rejected(&signing, &call, &input);
        }
        let relations = relations_of(&signing);
        assert_eq!(relations.len(), 1, "kind {kind}");
        let relation = relations[0];
        if kind == 0 {
            assert_relation_output_admission(relation);
            admission::check_cursors(&signing, relation);
        }
        assert_forged_cursors_rejected(&signing);
        assert_forged_relations_rejected(relation);

        let (status, written) = view_of(relation);
        assert_eq!(status, Status::Ok);
        assert_eq!(written.has_preimage, crate::runtime::TRUE);
        assert_eq!(written.call_hash, preimage.hash);
        assert_eq!(bytes_in(written.containing_call), call);
        assert_eq!(written.tail, [signing_transaction::tests::MARKER; VIEW_TAIL]);
        assert_source_walks(relation, CONTAINING_CALL, written.containing_call.ptr);
        assert_source_walks(relation, PREIMAGE_CALL, input.call.ptr);
    }
}

#[test]
fn a_preimage_no_relation_names_and_a_repeated_preimage_are_rejected() {
    let preimage = Preimage::vector();
    let input = preimage.input();
    let call = signing_transaction::tests::current_call();
    let unrelated = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &call,
        &[input],
        Era::Mortal,
    );
    assert_eq!(unrelated.err(), Some(Status::SubtensorCallPreimageUnrelated));
    let root = vectors::call_preimage::ROOTS.rows().next().unwrap();
    let related = signing_transaction::tests::field(&root, "call");
    let repeated = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &related,
        &[input, input],
        Era::Mortal,
    );
    assert_eq!(repeated.err(), Some(Status::SubtensorCallPreimageDuplicate));
    let without = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &related,
        &[],
        Era::Mortal,
    )
    .unwrap();
    let relations = relations_of(&without);
    assert_eq!(relations.len(), 1);
    let (status, written) = view_of(relations[0]);
    assert_eq!(status, Status::Ok);
    assert_eq!(written.has_preimage, crate::runtime::FALSE);
    assert_eq!(written.call_hash, preimage.hash);
    assert_eq!(value_cursor(relations[0], PREIMAGE_CALL).0, Status::InvalidArgument);
    assert_eq!(path_of(relations[0], 0, PREIMAGE_CALL).0, Status::InvalidArgument);
}

#[test]
fn a_nested_call_relates_each_hash_it_names() {
    let preimage = Preimage::vector();
    let row = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
    let nested = signing_transaction::tests::field(&row, "nested");
    let kinds = signing_transaction::tests::field(&row, "nested_relations");
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &nested,
        &[preimage.input()],
        Era::Mortal,
    )
    .unwrap();
    let relations = relations_of(&signing);
    assert_eq!(relations.len(), kinds.len());
    for relation in relations {
        let (status, written) = view_of(relation);
        assert_eq!(status, Status::Ok);
        assert_eq!(written.has_preimage, crate::runtime::TRUE);
        assert_eq!(written.call_hash, preimage.hash);
        let containing = bytes_in(written.containing_call);
        let starts = 0..nested.len();
        assert!(starts.into_iter().any(|at| nested[at..].starts_with(&containing)));
    }
}

#[test]
fn signing_transaction_terminal_encoding_is_overlap_safe_and_consumes_retained_signing() {
    let signer = TestSigner::of(SigningScheme::Sr25519, 0x31);
    let account = signer.account();
    let root = vectors::call_preimage::ROOTS.rows().next().unwrap();
    let call = signing_transaction::tests::field(&root, "call");
    let mut signing =
        Signing::of(vectors::metadata::SUBTENSOR_SPEC452_V16, &account, &call, &[], Era::Mortal)
            .unwrap();
    let review =
        Signing::of(vectors::metadata::SUBTENSOR_SPEC452_V16, &account, &call, &[], Era::Mortal)
            .unwrap();
    let (status, message) = signing_transaction::tests::message_of(signing.handle());
    assert_eq!(status, Status::Ok);
    let signature = signer.sign(&message);
    let required = signing.measurement().signed_extrinsic_sr25519;
    let mut output = alloc::vec![signing_transaction::tests::MARKER; required];
    assert_final_refusals(&signing, &signer, &message, &signature, &mut output);
    assert_workspaces_overlap(&signing, &signature, required);

    let relation = relations_of(&signing)[0];
    let mut cursor = marker_cursor();
    assert_eq!(cursor_init(&signing, &mut cursor), Status::Ok);
    let (status_2, mut value) = value_cursor(relation, CONTAINING_CALL);
    assert_eq!(status_2, Status::Ok);
    let (status_3, mut path) = path_cursor(relation, 0, CONTAINING_CALL);
    assert_eq!(status_3, Status::Ok);

    // The signed extrinsic goes into the proof's own bytes, which the transaction no longer
    // reads once it is signed.
    let expected = signing_transaction::tests::expected_extrinsic(
        &review,
        &account,
        &signature,
        signing_transaction::tests::PINNED_TAGS,
    );
    let proof = &mut signing.proven_mut().values_mut()[0];
    assert!(proof.len() >= required);
    let in_proof = MutSlice { ptr: proof.as_mut_ptr(), len: required };
    let mut written = 0_usize;
    assert_eq!(
        signing_transaction::tests::encode_final(
            signing.handle(),
            &signature,
            in_proof,
            &mut written
        ),
        Status::Ok
    );
    assert_eq!(written, required);
    assert_eq!(signing.proven().values()[0].get(..required), Some(expected.as_slice()));

    let cursor_before = cursor;
    let mut untouched = marker_relation();
    let mut present = crate::runtime::TRUE;
    assert_eq!(next_relation(&mut cursor, &mut untouched, &mut present), Status::Consumed);
    assert_eq!(cursor, cursor_before);
    assert_eq!(untouched, marker_relation());
    assert_eq!(present, crate::runtime::TRUE);
    let (status_4, consumed) = view_of(relation);
    assert_eq!(status_4, Status::Consumed);
    assert_eq!(consumed.has_preimage, signing_transaction::tests::MARKER);
    let mut segment = signing_transaction::tests::lent(b"unchanged");
    assert_eq!(segment_next(&mut path, &mut segment, &mut present), Status::Consumed);
    assert_eq!(bytes_in(segment), b"unchanged");
    let value_before = value;
    let mut node = CursorNode::ZERO;
    assert_eq!(value_next(&mut value, &mut node, &mut present), Status::Consumed);
    assert_eq!(value, value_before);
    assert_eq!(signing_transaction::tests::message_of(signing.handle()).0, Status::Consumed);
    let whole = MutSlice { ptr: output.as_mut_ptr(), len: required };
    assert_eq!(
        signing_transaction::tests::encode_final(signing.handle(), &signature, whole, &mut written),
        Status::Consumed
    );
    assert_eq!(signing_transaction::tests::view(signing.handle()).0, Status::Consumed);
}

/// The call of the relation kind `kind`.
fn root_call(kind: usize) -> Vec<u8> {
    signing_transaction::tests::field(
        &vectors::call_preimage::ROOTS.rows().nth(kind).unwrap(),
        "call",
    )
}

/// The signing transaction of the first relation kind's call with `inputs`, or the status it is
/// refused with.
fn first_kind(inputs: &[CallPreimageInput]) -> Result<Signing, Status> {
    Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &root_call(0),
        inputs,
        Era::Mortal,
    )
}

/// Walks `cursor` to its end and returns its nodes' own encodings joined, rebuilding the value.
fn rebuilt(cursor: &mut CallPreimageValueCursor) -> Vec<u8> {
    let mut joined = Vec::new();
    loop {
        let mut node = CursorNode::ZERO;
        let mut present = signing_transaction::tests::MARKER;
        assert_eq!(value_next(cursor, &mut node, &mut present), Status::Ok);
        if present == crate::runtime::FALSE {
            assert_ne!(joined, []);
            return joined;
        }
        assert_eq!(present, crate::runtime::TRUE);
        joined.extend(bytes_in(node.encoded));
    }
}

/// The value walk a value cursor carrier holds.
fn walk_of(carrier: &mut CallPreimageValueCursor) -> &mut PreimageValueWalk {
    // SAFETY: the carrier holds a value walk at its alignment.
    unsafe { NonNull::from(carrier).cast::<PreimageValueWalk>().as_mut() }
}

/// Replaces the preimage index of relation `index`'s record with `value` and returns the old
/// index. The write reaches only the record, leaving the proof values' pointers live.
fn swap_preimage_index(signing: &Signing, index: usize, value: u32) -> u32 {
    let record = index.checked_mul(call_preimage::RELATION_BYTES).unwrap();
    let at = signing_transaction::TRANSACTION_END
        .checked_add(record)
        .unwrap()
        .checked_add(PREIMAGE_INDEX_AT)
        .unwrap();
    let end = at.checked_add(size_of::<u32>()).unwrap();
    assert!(end <= signing.measurement().workspace);
    let address = signing.handle().unwrap().as_ptr().cast::<u8>();
    let field_at = address.wrapping_add(at).cast::<[u8; 4]>();
    // SAFETY: the four bytes lie inside the workspace, and every bit pattern is a byte array.
    let stored = unsafe { field_at.read() };
    // SAFETY: as above; no reference to the workspace is live.
    unsafe { field_at.write(value.to_le_bytes()) };
    u32::from_le_bytes(stored)
}

/// Checks that a value cursor whose walk names an uninitialized transaction is rejected and
/// left.
fn assert_foreign_walk_rejected(cursor: &CallPreimageValueCursor) {
    let foreign = [0_u64; signing_transaction::TRANSACTION_END.div_ceil(size_of::<u64>())];
    let address = foreign.as_ptr().cast::<u8>();
    // reason: the export recovers this aligned, readable workspace through exposed provenance.
    let _: usize = address.expose_provenance();
    let mut substituted = *cursor;
    walk_of(&mut substituted).transaction = address;
    let before = substituted;
    let mut node = CursorNode::ZERO;
    let mut present = signing_transaction::tests::MARKER;
    assert_eq!(value_next(&mut substituted, &mut node, &mut present), Status::InvalidArgument);
    assert_eq!(substituted, before);
    assert_eq!(present, signing_transaction::tests::MARKER);
}

/// Checks that a type path cursor over the preimage of relation `index` is rejected and left
/// once the relation's record names a preimage past the retained ones.
fn assert_forged_preimage_index_rejected(signing: &Signing, index: usize, type_id: u32) {
    let relation = relations_of(signing)[index];
    let (status, mut path) = path_cursor(relation, type_id, PREIMAGE_CALL);
    assert_eq!(status, Status::Ok);
    let stored = swap_preimage_index(signing, index, 1);
    let path_before = path;
    let mut rejected = signing_transaction::tests::lent(b"unchanged");
    let mut present = signing_transaction::tests::MARKER;
    assert_eq!(segment_next(&mut path, &mut rejected, &mut present), Status::InvalidArgument);
    assert_eq!(path, path_before);
    assert_eq!(bytes_in(rejected), b"unchanged");
    assert_eq!(present, signing_transaction::tests::MARKER);
    assert_eq!(swap_preimage_index(signing, index, stored), 1);
}

/// Checks that the path of `type_id` from `source` names `RuntimeCall`, that a copied cursor
/// yields the same segments, and that the end leaves a null segment.
fn assert_runtime_call_path(relation: CallPreimageRelation, type_id: u32, source: u32) {
    let (status, mut path) = path_cursor(relation, type_id, source);
    assert_eq!(status, Status::Ok);
    let mut copied = path;
    for expected in [b"node_subtensor_runtime".as_slice(), b"RuntimeCall"] {
        let mut segment = Slice { ptr: ptr::null(), len: 0 };
        let mut present = crate::runtime::FALSE;
        assert_eq!(segment_next(&mut path, &mut segment, &mut present), Status::Ok);
        assert_eq!(present, crate::runtime::TRUE);
        assert_eq!(bytes_in(segment), expected);
        let mut copied_segment = Slice { ptr: ptr::null(), len: 0 };
        assert_eq!(segment_next(&mut copied, &mut copied_segment, &mut present), Status::Ok);
        assert_eq!(present, crate::runtime::TRUE);
        assert_eq!((copied_segment.ptr, copied_segment.len), (segment.ptr, segment.len));
    }
    let mut segment = signing_transaction::tests::lent(b"unchanged");
    let mut present = crate::runtime::TRUE;
    assert_eq!(segment_next(&mut path, &mut segment, &mut present), Status::Ok);
    assert_eq!(present, crate::runtime::FALSE);
    assert!(segment.ptr.is_null());
    assert_eq!(segment.len, 0);
}

#[test]
fn a_fresh_proof_transaction_of_the_same_values_measures_alike_and_binds() {
    let preimage = Preimage::vector();
    let input = preimage.input();
    let mut signing = first_kind(&[input]).unwrap();
    let expected = signing.measurement();
    signing.rebound(alloc::vec![input]);
    let mut measured = signing_transaction::tests::UNTOUCHED;
    let measuring = signing.init(&ZERO_ACCOUNT, NO_SCRATCH, NO_WORKSPACE, &mut measured, None);
    assert_eq!(measuring, Status::InsufficientWorkspace);
    assert_eq!(measured, expected);
    let mut workspace = alloc::vec![0_u64; measured.workspace.div_ceil(8)];
    let mut scratch = alloc::vec![0_u64; measured.scratch.div_ceil(8)];
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: measured.workspace };
    let scratch_lent = Scratch { ptr: scratch.as_mut_ptr().cast(), len: measured.scratch };
    let mut returned = None;
    let binding =
        signing.init(&ZERO_ACCOUNT, scratch_lent, room, &mut measured, Some(&mut returned));
    assert_eq!(binding, Status::Ok);
    assert!(returned.is_some());
}

#[test]
fn moved_and_zeroed_relation_carriers_are_rejected() {
    let preimage = Preimage::vector();
    let signing = first_kind(&[preimage.input()]).unwrap();
    let relation = relations_of(&signing)[0];
    let mut cursor = marker_cursor();
    assert_eq!(cursor_init(&signing, &mut cursor), Status::Ok);
    let moved = Vec::from(signing.workspace());
    // reason: the carriers hold the copy's address as an integer, as a C caller's would; the
    // export reaches it through exposed provenance.
    let _: usize = moved.as_ptr().expose_provenance();

    let mut moved_cursor = cursor;
    state_of(&mut moved_cursor).transaction = moved.as_ptr().cast();
    let before = moved_cursor;
    let mut untouched = marker_relation();
    let mut present = signing_transaction::tests::MARKER;
    assert_eq!(
        next_relation(&mut moved_cursor, &mut untouched, &mut present),
        Status::InvalidArgument
    );
    assert_eq!(moved_cursor, before);
    assert_eq!(untouched, marker_relation());
    assert_eq!(present, signing_transaction::tests::MARKER);

    let mut moved_relation = relation;
    state_of(&mut moved_relation).transaction = moved.as_ptr().cast();
    let (status, written) = view_of(moved_relation);
    assert_eq!(status, Status::InvalidArgument);
    assert_eq!(written.call_hash, [signing_transaction::tests::MARKER; 32]);
    assert_eq!(written.has_preimage, signing_transaction::tests::MARKER);

    let mut zeroed = CallPreimageCursor { storage: [ptr::null(); CURSOR_WORDS] };
    let mut zeroed_present = crate::runtime::TRUE;
    let zeroed_status = next_relation(&mut zeroed, &mut untouched, &mut zeroed_present);
    assert_eq!(zeroed_status, Status::InvalidArgument);
    assert_eq!(untouched, marker_relation());
    assert_eq!(zeroed_present, crate::runtime::TRUE);
}

#[test]
fn both_calls_walk_to_their_bytes_under_runtime_call_paths() {
    let preimage = Preimage::vector();
    let call = root_call(0);
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &call,
        &[preimage.input()],
        Era::Mortal,
    )
    .unwrap();
    let relation = relations_of(&signing)[0];
    for (source, expected) in [(CONTAINING_CALL, &call), (PREIMAGE_CALL, &preimage.call)] {
        let (status, mut values) = value_cursor(relation, source);
        assert_eq!(status, Status::Ok);
        assert_foreign_walk_rejected(&values);
        let mut first = values;
        let mut root = CursorNode::ZERO;
        let mut present = signing_transaction::tests::MARKER;
        assert_eq!(value_next(&mut first, &mut root, &mut present), Status::Ok);
        assert_eq!(present, crate::runtime::TRUE);
        if source == PREIMAGE_CALL {
            assert_forged_preimage_index_rejected(&signing, 0, root.type_id);
        }
        assert_runtime_call_path(relation, root.type_id, source);
        assert_eq!(&rebuilt(&mut values), expected);
    }
}

#[test]
fn preimage_inputs_are_refused_with_their_boundary_errors() {
    let preimage = Preimage::vector();
    let mut wrong_call = preimage.call.clone();
    *wrong_call.last_mut().unwrap() ^= 1;
    let wrong = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&preimage.envelope),
        call: signing_transaction::tests::lent(&wrong_call),
    };
    assert_eq!(first_kind(&[wrong]).err(), Some(Status::SubtensorCallPreimageUnrelated));

    let order = signing_transaction::tests::field(
        &versioned_order::ORDERS.rows().next().unwrap(),
        "encoded",
    );
    let order_type = Some(TypeId::new(VERSIONED_ORDER_TYPE));
    let order_envelope = envelope_in(vectors::metadata::SUBTENSOR_SPEC452_V16, order_type, &order);
    let order_input = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&order_envelope),
        call: signing_transaction::tests::lent(&order),
    };
    let order_status = first_kind(&[order_input]).err();
    assert_eq!(order_status, Some(Status::SubtensorCallPreimageRootMismatch));

    let mut malformed = preimage.envelope.clone();
    malformed[0] = 2;
    let malformed_input = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&malformed),
        call: signing_transaction::tests::lent(&preimage.call),
    };
    assert_eq!(first_kind(&[malformed_input]).err(), Some(Status::MetadataMalformed));

    let trailing = [preimage.call.as_slice(), &[0]].concat();
    let trailing_input = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&preimage.envelope),
        call: signing_transaction::tests::lent(&trailing),
    };
    assert_eq!(first_kind(&[trailing_input]).err(), Some(Status::RuntimeEncodeMismatch));

    let present_empty = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&preimage.envelope),
        call: Slice { ptr: preimage.call.as_ptr(), len: 0 },
    };
    assert_eq!(first_kind(&[present_empty]).err(), Some(Status::InvalidArgument));
}

#[test]
fn a_nested_call_relates_two_preimages_and_refuses_a_misaligned_relation() {
    let preimage = Preimage::vector();
    let row = vectors::call_preimage::PREIMAGE.rows().next().unwrap();
    let mut nested = signing_transaction::tests::field(&row, "nested");
    let kinds = signing_transaction::tests::field(&row, "nested_relations");
    let repeated = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &nested,
        &[preimage.input()],
        Era::Mortal,
    );
    assert_eq!(repeated.err(), None);
    let mut second_hash = [0_u8; 32];
    hash::blake2_256(&SECOND_PREIMAGE, &mut second_hash);
    let last = (0..nested.len()).rev().find(|&at| nested[at..].starts_with(&preimage.hash));
    signing_transaction::tests::overwrite(&mut nested[last.unwrap()..], &second_hash);
    let second_envelope = envelope_of(&SECOND_PREIMAGE);
    let second = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&second_envelope),
        call: signing_transaction::tests::lent(&SECOND_PREIMAGE),
    };
    let inputs = [second, preimage.input()];
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &nested,
        &inputs,
        Era::Mortal,
    )
    .unwrap();

    let mut cursor = marker_cursor();
    assert_eq!(cursor_init(&signing, &mut cursor), Status::Ok);
    let cursor_before = cursor;
    let mut backing = [u64::from_le_bytes([signing_transaction::tests::MARKER; 8]); 3];
    let backing_before = backing;
    let misaligned =
        NonNull::new(backing.as_mut_ptr().cast::<CallPreimageRelation>().wrapping_byte_add(1));
    let mut present = signing_transaction::tests::MARKER;
    // SAFETY: the export rejects the misaligned relation before writing; the cursor and the
    // flag outlive the call.
    let status = unsafe {
        bittensor_metal_subtensor_call_preimage_cursor_next(
            Some(NonNull::from(&mut cursor)),
            misaligned,
            Some(NonNull::from(&mut present)),
        )
    };
    assert_eq!(status, Status::MisalignedBuffer);
    assert_eq!(backing, backing_before);
    assert_eq!(cursor, cursor_before);
    assert_eq!(present, signing_transaction::tests::MARKER);

    let relations = relations_of(&signing);
    assert_eq!(relations.len(), kinds.len());
    // reason: the assertion above makes the lengths equal.
    for (index, (relation, &kind)) in relations.into_iter().zip(&kinds).enumerate() {
        let (view_status, written) = view_of(relation);
        assert_eq!(view_status, Status::Ok);
        assert_eq!(written.has_preimage, crate::runtime::TRUE);
        let mut expected_call = root_call(usize::from(kind));
        if index == 0 {
            assert_eq!(written.call_hash, preimage.hash);
        } else {
            assert_eq!(written.call_hash, second_hash);
            let first = (0..expected_call.len())
                .find(|&at| expected_call[at..].starts_with(&preimage.hash));
            signing_transaction::tests::overwrite(
                &mut expected_call[first.unwrap()..],
                &second_hash,
            );
        }
        assert_eq!(bytes_in(written.containing_call), expected_call, "relation {index}");
    }
}

#[test]
fn an_absent_preimage_walks_its_containing_call_and_signs() {
    let preimage = Preimage::vector();
    let call = root_call(0);
    let signing = first_kind(&[]).unwrap();
    let relations = relations_of(&signing);
    assert_eq!(relations.len(), 1);
    let (status, written) = view_of(relations[0]);
    assert_eq!(status, Status::Ok);
    assert_eq!(written.has_preimage, crate::runtime::FALSE);
    assert_eq!(written.call_hash, preimage.hash);
    let (preimage_status, untouched) = value_cursor(relations[0], PREIMAGE_CALL);
    assert_eq!(preimage_status, Status::InvalidArgument);
    assert_eq!(untouched, marker_value_cursor());
    let (containing_status, mut containing) = value_cursor(relations[0], CONTAINING_CALL);
    assert_eq!(containing_status, Status::Ok);
    assert_eq!(rebuilt(&mut containing), call);
    assert_eq!(signing_transaction::tests::message_of(signing.handle()).0, Status::Ok);
}

#[test]
fn a_call_hash_no_relation_names_relates_nothing() {
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &AUTHORIZE_UPGRADE,
        &[],
        Era::Mortal,
    )
    .unwrap();
    assert_eq!(relations_of(&signing), []);
}

#[test]
fn proof_transaction_rejects_incomplete_call_hashes_before_retention() {
    let preimage = Preimage::vector();
    let call = root_call(3);
    let signing = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &call,
        &[],
        Era::Mortal,
    )
    .unwrap();
    let (status, written) = view_of(relations_of(&signing)[0]);
    assert_eq!(status, Status::Ok);
    assert_eq!(written.call_hash, preimage.hash);
    assert_eq!(bytes_in(written.containing_call), call);
    let proven = signing.proven();
    let [proof, _, extension, implicit] = proven.values();
    let mut workspace = alloc::vec![0_u64; proven.workspace().len()];
    let room = MutSlice { ptr: workspace.as_mut_ptr().cast(), len: workspace.len() * 8 };
    let mut reported = 0x5A5A_usize;
    let mut output = proven.handle();
    // SAFETY: every buffer outlives the call.
    let init_status = unsafe {
        open::bittensor_metal_metadata_proof_transaction_init(
            signing_transaction::tests::lent(proof),
            signing_transaction::tests::lent(&call[..call.len() - 1]),
            signing_transaction::tests::lent(extension),
            signing_transaction::tests::lent(implicit),
            room,
            Some(NonNull::from(&mut reported)),
            Some(NonNull::from(&mut output)),
        )
    };
    assert_eq!(init_status, Status::RuntimeEncodeMismatch);
    assert_eq!(reported, 0x5A5A);
    assert_eq!(output, proven.handle());
}

#[test]
fn signing_transaction_preimage_walk_accepts_actual_depths_63_and_64() {
    let metadata = Opened::spec452_v16().metadata();
    let sudo = metadata.call_encoding(b"Sudo", b"sudo").unwrap().unwrap();
    let remark = metadata.call_encoding(b"System", b"remark").unwrap().unwrap();
    let cases: [(u8, usize, &[u8]); 2] = [(63, 30, &[4, 7]), (64, 31, &[0])];
    for (expected_depth, nesting, remark_bytes) in cases {
        let mut call = Vec::new();
        for _ in 0..nesting {
            call.extend([sudo.pallet_index, sudo.call_index]);
        }
        call.extend([remark.pallet_index, remark.call_index]);
        call.extend(remark_bytes);
        let signing = Signing::of(
            vectors::metadata::SUBTENSOR_SPEC452_V16,
            &ZERO_ACCOUNT,
            &call,
            &[],
            Era::Mortal,
        )
        .unwrap();
        let [proof, bound_call, extension, implicit] = signing.proven().values();
        let mut proof_work = alloc::vec![0_u8; Transaction::workspace_len(proof).unwrap()];
        let transaction =
            Transaction::open(proof, bound_call, extension, implicit, &mut proof_work).unwrap();
        let mut values = transaction.call_value_cursor();
        let (mut deepest, mut count) = (0_u8, 0_usize);
        while let Some(node) = values.next_node().unwrap() {
            deepest = deepest.max(node.depth);
            count += 1;
        }
        assert_eq!(deepest, expected_depth);
        assert_eq!(count, usize::from(expected_depth) + 1);
        assert_eq!(relations_of(&signing), []);
        let (status, message) = signing_transaction::tests::message_of(signing.handle());
        assert_eq!(status, Status::Ok);
        assert_ne!(message, []);
    }
}

/// The offset of `part` in `whole`.
fn offset_in(whole: &[u8], part: &[u8]) -> usize {
    part.as_ptr().addr().checked_sub(whole.as_ptr().addr()).unwrap()
}

/// The pinned metadata with the `RuntimeCall` variant and the pallet `name` renamed `other`,
/// which is as long.
fn pallet_renamed(name: &[u8], other: &[u8]) -> Vec<u8> {
    let metadata = Opened::spec452_v16().metadata();
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let variant = metadata.variant_by_name(call_ty, name).unwrap().unwrap();
    assert_eq!(variant.name.len(), other.len());
    let mut changed = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
    signing_transaction::tests::overwrite(
        &mut changed[offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, variant.name)..],
        other,
    );
    let pallet = metadata.pallet_name(variant.index).unwrap().unwrap();
    let name_at = offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, pallet);
    let length_at = name_at.checked_sub(1).unwrap();
    assert_eq!(usize::from(changed[length_at]), name.len().checked_mul(4).unwrap());
    signing_transaction::tests::overwrite(&mut changed[name_at..], other);
    changed
}

#[test]
fn a_changed_multisig_pallet_path_refuses_its_calls_and_its_preimages() {
    let changed = signing_transaction::tests::replaced(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        b"pallet_multisig",
        b"pallet_multisit",
    );
    let call = signing_transaction::tests::field(
        &vectors::call_preimage::ROOTS.rows().next().unwrap(),
        "call",
    );
    let refused = Signing::of(&changed, &ZERO_ACCOUNT, &call, &[], Era::Mortal);
    assert_eq!(refused.err(), Some(Status::RuntimeMetadataMismatch));
    let preimage = Preimage::vector();
    let foreign = envelope_in(&changed, None, &preimage.call);
    let input = CallPreimageInput {
        envelope: signing_transaction::tests::lent(&foreign),
        call: signing_transaction::tests::lent(&preimage.call),
    };
    let mismatched = Signing::of(
        vectors::metadata::SUBTENSOR_SPEC452_V16,
        &ZERO_ACCOUNT,
        &call,
        &[input],
        Era::Mortal,
    );
    assert_eq!(mismatched.err(), Some(Status::SubtensorCallPreimageMetadataMismatch));
}

#[test]
fn preimage_relations_follow_authenticated_pallet_paths() {
    let preimage = Preimage::vector();
    let renames: [(&[u8], &[u8], Range<usize>); 2] =
        [(b"Multisig", b"OtherSig", 0..3), (b"Proxy", b"Other", 3..6)];
    for (name, other, kinds) in renames {
        let changed = pallet_renamed(name, other);
        let envelope = envelope_in(&changed, None, &preimage.call);
        let input = CallPreimageInput {
            envelope: signing_transaction::tests::lent(&envelope),
            call: signing_transaction::tests::lent(&preimage.call),
        };
        for root in vectors::call_preimage::ROOTS.rows().skip(kinds.start).take(kinds.len()) {
            let call = signing_transaction::tests::field(&root, "call");
            let signing =
                Signing::of(&changed, &ZERO_ACCOUNT, &call, &[input], Era::Mortal).unwrap();
            let (status, written) = view_of(relations_of(&signing)[0]);
            assert_eq!(status, Status::Ok);
            assert_eq!(bytes_in(written.containing_call), call);
            assert_eq!(written.has_preimage, crate::runtime::TRUE);
        }
    }
}

#[test]
fn preimage_relation_contracts_reject_each_changed_field_list() {
    let metadata = Opened::spec452_v16().metadata();
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    for (kind, root) in vectors::call_preimage::ROOTS.rows().enumerate() {
        let pallet_name: &[u8] = if kind < 3 { b"Multisig" } else { b"Proxy" };
        let pallet = metadata.variant_by_name(call_ty, pallet_name).unwrap().unwrap();
        let pallet_type = pallet.fields.iter().next().unwrap().unwrap().ty;
        let variant = metadata.variant_by_name(pallet_type, ROOT_CALLS[kind]).unwrap().unwrap();
        let name = variant.fields.iter().next().unwrap().unwrap().name.unwrap();
        let mut changed = Vec::from(vectors::metadata::SUBTENSOR_SPEC452_V16);
        changed[offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, name) + name.len() - 1] = b'x';
        let call = signing_transaction::tests::field(&root, "call");
        let refused = Signing::of(&changed, &ZERO_ACCOUNT, &call, &[], Era::Mortal);
        assert_eq!(refused.err(), Some(Status::RuntimeMetadataMismatch), "kind {kind}");
    }
}

#[test]
fn preimage_relation_validation_distinguishes_same_path_type_ids() {
    let metadata = Opened::spec452_v16().metadata();
    let call_ty = metadata.extrinsic().unwrap().header.call_ty;
    let multisig = metadata.variant_by_name(call_ty, b"Multisig").unwrap().unwrap();
    let type_id = multisig.fields.iter().next().unwrap().unwrap().ty;
    let registry = Registry::pinned();
    assert_eq!(registry.entries.len(), 802);
    let span = registry.entries[usize::try_from(type_id.get()).unwrap()].clone();
    let mut entry = Vec::from(&vectors::metadata::SUBTENSOR_SPEC452_V16[span.clone()]);
    signing_transaction::tests::overwrite(&mut entry, &TYPE_802);
    let poke = metadata.variant_by_name(type_id, b"poke_deposit").unwrap().unwrap();
    let field_name = poke.fields.iter().next().unwrap().unwrap().name.unwrap();
    entry[offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, field_name) - span.start
        + field_name.len()
        - 1] = b'x';
    let end = registry.end;
    let mut changed = [
        &vectors::metadata::SUBTENSOR_SPEC452_V16[..end],
        &entry,
        &vectors::metadata::SUBTENSOR_SPEC452_V16[end..],
    ]
    .concat();
    assert_eq!(changed[TYPE_COUNT_AT..TYPE_COUNT_AT + 2], TYPE_802);
    signing_transaction::tests::overwrite(&mut changed[TYPE_COUNT_AT..], &TYPE_803);

    let other = metadata.variant_by_name(call_ty, b"Preimage").unwrap().unwrap();
    signing_transaction::tests::overwrite(
        &mut changed[offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, other.name)..],
        b"OtherSig",
    );
    let other_fields = other.fields.bytes();
    assert_eq!(other_fields[0], 0);
    signing_transaction::tests::overwrite(
        &mut changed[offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, other_fields) + 1..],
        &TYPE_802,
    );
    let pallet_name = metadata.pallet_name(other.index).unwrap().unwrap();
    let name_at = offset_in(vectors::metadata::SUBTENSOR_SPEC452_V16, pallet_name) + entry.len();
    assert_eq!(changed[name_at - 1], 32);
    signing_transaction::tests::overwrite(&mut changed[name_at..], b"OtherSig");
    let calls_at = registry.calls_offset(other.index) + entry.len();
    assert_eq!(changed[calls_at..calls_at + 3], [1, 0xDD, 2]);
    signing_transaction::tests::overwrite(&mut changed[calls_at + 1..], &TYPE_802);

    let first = signing_transaction::tests::field(
        &vectors::call_preimage::ROOTS.rows().nth(2).unwrap(),
        "call",
    );
    let mut nested = [BATCH_OF_TWO.as_slice(), &first, &first].concat();
    nested[BATCH_OF_TWO.len() + first.len()] = other.index;
    let refused = Signing::of(&changed, &ZERO_ACCOUNT, &nested, &[], Era::Mortal);
    assert_eq!(refused.err(), Some(Status::RuntimeMetadataMismatch));
}

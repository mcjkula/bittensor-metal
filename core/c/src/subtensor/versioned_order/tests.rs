//! The versioned order exports over the pinned runtime's orders: each signing form's payload
//! and message, the value cursor, the `MultiSignature` and the consumption that follows it, as
//! `tests/conformance/versioned_order_kat.c` checks them.

extern crate alloc;

use alloc::vec::Vec;
use core::{array, slice};

use crypto::hash;
use metadata::proof::value;
use metadata::registry::TypeId;
use vectors::table::Row;
use vectors::versioned_order;

use super::*;
use crate::metadata::cursor::ValueCursor;
use crate::metadata::{node, open, tests};
use crate::runtime;
use crate::slice::Slice;

/// The byte a test fills an output with, to see that a failed call leaves it.
const MARKER: u8 = 0xA5;

/// A word of [`MARKER`] bytes.
const MARKER_WORD: u64 = u64::from_le_bytes([MARKER; 8]);

/// What a failed call leaves in a length it did not write.
const UNTOUCHED: usize = 0xA5;

/// The type id of `pallet_limit_orders::VersionedOrder` in the pinned metadata.
const VERSIONED_ORDER_TYPE: u32 = 394;

/// Rows of the order vectors.
const ROWS: usize = 3;

/// The signing forms, in header order.
const FORMS: [u8; 3] = [0, 1, 2];

/// The readable form.
const READABLE: u8 = 2;

/// The row whose order an sr25519 keypair signs.
const SR25519_ROW: usize = 2;

/// Words of an order workspace.
const ORDER_WORDS: usize = VERSIONED_ORDER_BYTES / size_of::<u64>();

/// Words of a cursor node.
const NODE_WORDS: usize = size_of::<CursorNode>() / size_of::<u64>();

/// A proof value of an order in a workspace the fixture owns, with the bytes it verified.
struct Proven {
    /// The envelope.
    envelope: Vec<u8>,
    /// The order's encoding.
    encoded: Vec<u8>,
    /// The workspace, in words for the handle's alignment.
    workspace: Vec<u64>,
}

/// An order bound to a proof value, with the order workspace.
struct Bound {
    /// The proof value.
    proven: Proven,
    /// The order workspace.
    room: Vec<u64>,
    /// The order the init export returned.
    order: Option<NonNull<VersionedOrder>>,
}

/// The fields of a node a test compares.
#[derive(Debug, PartialEq, Eq)]
struct Summary {
    /// The value's kind.
    kind: u8,
    /// Its children.
    child_count: u32,
    /// Its encoding.
    encoded: (*const u8, usize),
    /// Its type.
    type_id: u32,
    /// Its depth.
    depth: u8,
}

impl Proven {
    /// The proof value of `encoded`.
    fn of(encoded: &[u8]) -> Self {
        let envelope = envelope(encoded);
        let scratch = value::ProofValueCursor::scratch_len(&envelope).unwrap();
        let len =
            handle::PROOF_VALUE_HANDLE_BYTES.checked_add(scratch.checked_add(1).unwrap()).unwrap();
        let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
        let encoded = Vec::from(encoded);
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            open::bittensor_metal_metadata_proof_value_init(
                lent(&envelope),
                lent(&encoded),
                MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::Ok);
        Self { envelope, encoded, workspace }
    }

    /// The handle.
    fn handle(&mut self) -> Option<NonNull<ProofValueCursor>> {
        NonNull::new(self.workspace.as_mut_ptr().cast())
    }

    /// The first byte of each buffer the value retains: its workspace, the envelope and the
    /// encoding.
    fn backings(&mut self) -> [NonNull<u8>; 3] {
        [
            NonNull::new(self.workspace.as_mut_ptr().cast()).unwrap(),
            NonNull::new(self.envelope.as_mut_ptr()).unwrap(),
            NonNull::new(self.encoded.as_mut_ptr()).unwrap(),
        ]
    }

    /// Calls the digest export, which reports a consumed value.
    fn digest(&mut self) -> Status {
        let mut digest = [0_u8; hash::BLAKE2_256_BYTES];
        // SAFETY: the handle and the output outlive the call.
        unsafe {
            open::bittensor_metal_metadata_proof_value_digest(
                self.handle(),
                Some(NonNull::from(&mut digest)),
            )
        }
    }
}

impl Bound {
    /// Binds the order of `row` in `form`.
    fn of(row: &Row, form: u8) -> Self {
        let mut proven = Proven::of(&field(row, "encoded"));
        let mut room = alloc::vec![MARKER_WORD; ORDER_WORDS];
        let (status, order) = init(&mut proven, &signer(row), form, &mut room);
        assert_eq!(status, Status::Ok);
        Self { proven, room, order }
    }

    /// Calls the signing payload or message export with `out`.
    fn encoded(&self, output: MutSlice, encoded: Encoded) -> (Status, usize) {
        let mut written = UNTOUCHED;
        let written_out = Some(NonNull::from(&mut written));
        let status = match encoded {
            // SAFETY: the order and the outputs outlive the call.
            Encoded::Payload => unsafe {
                bittensor_metal_subtensor_versioned_order_signing_payload_encode(
                    self.order,
                    output,
                    written_out,
                )
            },
            // SAFETY: as above.
            Encoded::Message => unsafe {
                bittensor_metal_subtensor_versioned_order_signing_message_encode(
                    self.order,
                    output,
                    written_out,
                )
            },
        };
        (status, written)
    }

    /// Calls the signing form export with `out`.
    fn form(&self, output: Option<NonNull<u8>>) -> Status {
        // SAFETY: the order and the output outlive the call.
        unsafe { bittensor_metal_subtensor_versioned_order_signing_form(self.order, output) }
    }

    /// A value cursor over the order.
    fn cursor(&self) -> VersionedOrderValueCursor {
        let mut cursor = VersionedOrderValueCursor { storage: [ptr::null(); VALUE_CURSOR_WORDS] };
        // SAFETY: the order and the cursor outlive the call.
        let status = unsafe {
            bittensor_metal_subtensor_versioned_order_value_cursor_init(
                self.order,
                Some(NonNull::from(&mut cursor)),
            )
        };
        assert_eq!(status, Status::Ok);
        cursor
    }

    /// The first byte of the order workspace.
    fn room_start(&mut self) -> NonNull<u8> {
        NonNull::new(self.room.as_mut_ptr().cast()).unwrap()
    }
}

/// Calls the init export on `proven` with `signer`, `form` and `room`.
fn init(
    proven: &mut Proven,
    signer: &AccountId32,
    form: u8,
    room: &mut [u64],
) -> (Status, Option<NonNull<VersionedOrder>>) {
    let workspace = MutSlice { ptr: room.as_mut_ptr().cast(), len: VERSIONED_ORDER_BYTES };
    init_in(proven, signer, form, workspace)
}

/// Calls the init export on `proven` with `signer`, `form` and `workspace`.
fn init_in(
    proven: &mut Proven,
    signer: &AccountId32,
    form: u8,
    workspace: MutSlice,
) -> (Status, Option<NonNull<VersionedOrder>>) {
    let mut order = None;
    // SAFETY: every buffer outlives the call.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_init(
            proven.handle(),
            Some(NonNull::from(signer)),
            form,
            workspace,
            Some(NonNull::from(&mut order)),
        )
    };
    (status, order)
}

/// The envelope the proof value encode export writes for `encoded`, with the token TAO of nine
/// decimals.
fn envelope(encoded: &[u8]) -> Vec<u8> {
    let root = TypeId::new(VERSIONED_ORDER_TYPE);
    let (envelope, _) =
        tests::recorded_proof(&tests::value_input(subtensor_metadata::METADATA, root, encoded));
    envelope
}

/// The bytes of the hex cell `name` of `row`.
fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut output = alloc::vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// The signer of `row`.
fn signer(row: &Row) -> AccountId32 {
    AccountId32 { bytes: <[u8; 32]>::try_from(field(row, "signer")).unwrap() }
}

/// The slice that lends `bytes`.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The payload and message of `row` in `form`.
fn expected(row: &Row, form: u8) -> (Vec<u8>, Vec<u8>) {
    match form {
        0 => (field(row, "encoded"), field(row, "encoded")),
        1 => (field(row, "wrapped"), field(row, "wrapped")),
        _ => (field(row, "readable_payload"), field(row, "readable_message")),
    }
}

/// Writes all of `encoded` of `bound` and returns it, after an empty output reports its length.
fn written(bound: &Bound, encoded: Encoded, len: usize) -> Vec<u8> {
    let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
    assert_eq!(bound.encoded(empty, encoded), (Status::OutputTooSmall, len));
    let mut buffer = alloc::vec![MARKER; len.checked_add(1).unwrap()];
    let output = MutSlice { ptr: buffer.as_mut_ptr(), len: buffer.len() };
    assert_eq!(bound.encoded(output, encoded), (Status::Ok, len));
    assert_eq!(buffer.pop(), Some(MARKER));
    buffer
}

/// A node full of [`MARKER`], in words for its alignment.
fn marked_node() -> [u64; NODE_WORDS] {
    [MARKER_WORD; NODE_WORDS]
}

/// Whether every byte of `words` is [`MARKER`].
fn unmarked<const LEN: usize>(words: &[u64; LEN]) -> bool {
    words.iter().all(|word| *word == MARKER_WORD)
}

/// The fields of `node` a test compares.
const fn summary(node: &CursorNode) -> Summary {
    Summary {
        kind: node.value.kind,
        child_count: node.value.child_count,
        encoded: (node.encoded.ptr, node.encoded.len),
        type_id: node.type_id,
        depth: node.depth,
    }
}

/// Steps `cursor` once.
fn next(cursor: &mut VersionedOrderValueCursor) -> (Status, Option<CursorNode>) {
    let mut node = CursorNode::ZERO;
    let mut present = MARKER;
    // SAFETY: the cursor and the outputs outlive the call.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_value_cursor_next(
            Some(NonNull::from(&mut *cursor)),
            Some(NonNull::from(&mut node)),
            Some(NonNull::from(&mut present)),
        )
    };
    let found = if present == runtime::TRUE { Some(node) } else { None };
    (status, found)
}

/// Steps `cursor` over the nodes `scratch` lends.
fn next_many(
    cursor: &mut VersionedOrderValueCursor,
    scratch: CursorNodeMutSlice,
) -> (Status, usize, u8) {
    let (mut count, mut done) = (UNTOUCHED, MARKER);
    // SAFETY: the cursor, the scratch and the outputs outlive the call.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_value_cursor_next_many(
            Some(NonNull::from(&mut *cursor)),
            scratch,
            Some(NonNull::from(&mut count)),
            Some(NonNull::from(&mut done)),
        )
    };
    (status, count, done)
}

/// Skips the children of the last node of `cursor`.
fn skip(cursor: &mut VersionedOrderValueCursor) -> (Status, u8) {
    let mut skipped = MARKER;
    // SAFETY: the cursor and the output outlive the call.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_value_cursor_skip(
            Some(NonNull::from(&mut *cursor)),
            Some(NonNull::from(&mut skipped)),
        )
    };
    (status, skipped)
}

/// The `MultiSignature` export of `scheme` over `signature`, into an output one byte longer.
fn multi_signature(bound: &Bound, signature: &[u8; 64], scheme: u8) -> (Status, Vec<u8>) {
    let mut output = [MARKER; subtensor::versioned_order::MULTISIGNATURE_BYTES + 1];
    let target =
        NonNull::from(&mut output).cast::<[u8; subtensor::versioned_order::MULTISIGNATURE_BYTES]>();
    let status = if scheme == 0 {
        let signature = Ed25519Signature { bytes: *signature };
        // SAFETY: the order, the signature and the output outlive the call.
        unsafe {
            bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(
                bound.order,
                Some(NonNull::from(&signature)),
                Some(target),
            )
        }
    } else {
        let signature = Sr25519Signature { bytes: *signature };
        // SAFETY: as above.
        unsafe {
            bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode(
                bound.order,
                Some(NonNull::from(&signature)),
                Some(target),
            )
        }
    };
    (status, Vec::from(output))
}

/// The signature `row` signs its order's message with in `form`, and its scheme: the vector's
/// ed25519 signature for the readable form, an sr25519 keypair for the sr25519 row, and an
/// ed25519 seed for the first row; `None` for the other orders.
fn signature_of(index: usize, row: &Row, form: u8, message: &[u8]) -> Option<([u8; 64], u8)> {
    if index == SR25519_ROW {
        let mut keypair = sr25519::Keypair::ZERO;
        keypair.expand(&[1; 32]);
        let mut entropy = [0_u8; 32];
        entropy[0] = 7;
        let mut signature = [0_u8; 64];
        let input = sr25519::SignInput { context: b"substrate", message };
        keypair.sign(&input, &entropy, &mut signature).unwrap();
        return Some((signature, 1));
    }
    if form == READABLE {
        return Some((<[u8; 64]>::try_from(field(row, "readable_ed25519_signature")).unwrap(), 0));
    }
    if index != 0 {
        return None;
    }
    let mut seed = ed25519::Seed::ZERO;
    seed.fill(&array::from_fn(|byte| u8::try_from(byte.checked_add(1).unwrap()).unwrap()));
    Some((seed.sign(message).unwrap().bytes, 0))
}

#[test]
fn every_order_encodes_its_payload_and_message_in_every_form() {
    let mut rows = 0_usize;
    for row in versioned_order::ORDERS.rows() {
        for form in FORMS {
            let bound = Bound::of(&row, form);
            let (payload, message) = expected(&row, form);
            let mut returned = MARKER;
            assert_eq!(bound.form(Some(NonNull::from(&mut returned))), Status::Ok);
            assert_eq!(returned, form);
            assert_eq!(written(&bound, Encoded::Payload, payload.len()), payload);
            assert_eq!(written(&bound, Encoded::Message, message.len()), message);
        }
        rows += 1;
    }
    assert_eq!(rows, ROWS);
}

#[test]
fn a_failed_init_leaves_the_workspace_the_order_and_the_proof_value() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let mut proven = Proven::of(&field(&row, "encoded"));
    let mut room = alloc::vec![MARKER_WORD; ORDER_WORDS.checked_add(1).unwrap()];
    let before = room.clone();
    let mut wrong = signer(&row);
    wrong.bytes[0] ^= 1;
    let rejected = [
        (wrong, 0, Status::SubtensorVersionedOrderSignerMismatch),
        (signer(&row), 3, Status::InvalidArgument),
        (signer(&row), u8::MAX, Status::InvalidArgument),
    ];
    for (rejected_signer, form, status) in rejected {
        assert_eq!(init(&mut proven, &rejected_signer, form, &mut room), (status, None));
        assert_eq!(room, before);
    }
    let short = MutSlice { ptr: room.as_mut_ptr().cast(), len: VERSIONED_ORDER_BYTES - 1 };
    let shifted = MutSlice {
        ptr: room.as_mut_ptr().cast::<u8>().wrapping_add(1),
        len: VERSIONED_ORDER_BYTES,
    };
    assert_eq!(
        init_in(&mut proven, &signer(&row), 0, short),
        (Status::InsufficientWorkspace, None)
    );
    assert_eq!(init_in(&mut proven, &signer(&row), 0, shifted), (Status::MisalignedBuffer, None));
    assert_eq!(room, before);
    assert_eq!(proven.digest(), Status::Ok);
}

#[test]
fn a_proof_value_binds_one_order() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let mut bound = Bound::of(&row, 0);
    let mut room = alloc::vec![MARKER_WORD; ORDER_WORDS];
    let before = room.clone();
    let status = init(&mut bound.proven, &signer(&row), 0, &mut room);
    assert_eq!(status, (Status::InvalidArgument, None));
    assert_eq!(room, before);
}

#[test]
fn an_init_output_inside_a_retained_buffer_overlaps() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let mut proven = Proven::of(&field(&row, "encoded"));
    let before = proven.workspace.clone();
    let workspace_start = proven.workspace.as_mut_ptr().cast::<u8>();
    let inside = MutSlice { ptr: workspace_start, len: VERSIONED_ORDER_BYTES };
    let mut order = None;
    let signer = signer(&row);
    // SAFETY: every buffer outlives the call, which refuses the overlapping workspace.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_init(
            proven.handle(),
            Some(NonNull::from(&signer)),
            0,
            inside,
            Some(NonNull::from(&mut order)),
        )
    };
    assert_eq!((status, order), (Status::OverlappingRanges, None));
    assert_eq!(proven.workspace, before);
}

#[test]
fn every_retained_buffer_overlaps_an_output() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let mut bound = Bound::of(&row, 0);
    let mut targets = Vec::from(bound.proven.backings());
    targets.push(bound.room_start());
    for target in targets {
        // SAFETY: the target is a byte the test owns.
        let before = unsafe { target.read() };
        assert_eq!(bound.form(Some(target)), Status::OverlappingRanges);
        // SAFETY: as above.
        assert_eq!(unsafe { target.read() }, before);
    }
}

#[test]
fn a_moved_or_null_order_is_an_invalid_argument() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let bound = Bound::of(&row, 0);
    let moved = bound.room.clone();
    let mut form = MARKER;
    for order in [None, NonNull::new(moved.as_ptr().cast_mut().cast())] {
        // SAFETY: the order bytes and the output outlive the call.
        let status = unsafe {
            bittensor_metal_subtensor_versioned_order_signing_form(
                order,
                Some(NonNull::from(&mut form)),
            )
        };
        assert_eq!((status, form), (Status::InvalidArgument, MARKER));
    }
}

#[test]
fn a_value_cursor_walks_the_order() {
    for row in versioned_order::ORDERS.rows() {
        let bound = Bound::of(&row, 0);
        let mut grammar = bound.cursor();
        let mut nodes = 0_usize;
        while let (Status::Ok, Some(node)) = next(&mut grammar) {
            assert_ne!(node.value.kind, node::KIND_BIT_SEQUENCE);
            nodes += 1;
        }
        assert_ne!(nodes, 0);
        let mut cursor = bound.cursor();
        let (status, root) = next(&mut cursor);
        let root = root.unwrap();
        assert_eq!(
            (status, root.value.kind, root.encoded.len),
            (Status::Ok, node::KIND_VARIANT, 1)
        );
        // SAFETY: the node lends one byte of the order's encoding.
        assert_eq!(unsafe { root.encoded.ptr.read() }, field(&row, "encoded")[0]);
    }
}

#[test]
fn a_batch_a_single_step_and_a_skip_agree() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let bound = Bound::of(&row, 0);
    let mut cursor = bound.cursor();
    let _: (Status, Option<CursorNode>) = next(&mut cursor);
    let (mut batch, mut single, mut skipped) = (cursor, cursor, cursor);
    let mut slots = [CursorNode::ZERO];
    let scratch = CursorNodeMutSlice { ptr: slots.as_mut_ptr(), len: 1 };
    assert_eq!(next_many(&mut batch, scratch), (Status::Ok, 1, runtime::FALSE));
    let (status, expected_node) = next(&mut single);
    assert_eq!(status, Status::Ok);
    assert_eq!(summary(&slots[0]), summary(&expected_node.unwrap()));
    assert_eq!(skip(&mut skipped), (Status::Ok, runtime::TRUE));
}

#[test]
fn a_cursor_step_refuses_bad_carriers_and_outputs_atomically() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let mut bound = Bound::of(&row, 0);
    let cursor = bound.cursor();
    let mut batch = cursor;
    let empty = CursorNodeMutSlice { ptr: ptr::null_mut(), len: 0 };
    assert_eq!(next_many(&mut batch, empty), (Status::InvalidArgument, UNTOUCHED, MARKER));
    assert_eq!(batch, cursor);
    let mut present = MARKER;
    let mut metadata_node = CursorNode::ZERO;
    // SAFETY: the cursor and the outputs outlive the call, which refuses the order cursor.
    let status = unsafe {
        crate::metadata::value::bittensor_metal_metadata_value_cursor_next(
            Some(NonNull::from(&mut batch).cast::<ValueCursor>()),
            Some(NonNull::from(&mut metadata_node)),
            Some(NonNull::from(&mut present)),
        )
    };
    assert_eq!((status, present), (Status::InvalidArgument, MARKER));
    let outputs = [NonNull::from(&mut batch).cast::<CursorNode>(), bound.room_start().cast()];
    for output in outputs {
        // SAFETY: the cursor and the outputs outlive the call, which refuses the overlap.
        let overlapped = unsafe {
            bittensor_metal_subtensor_versioned_order_value_cursor_next(
                Some(NonNull::from(&mut batch)),
                Some(output),
                Some(NonNull::from(&mut present)),
            )
        };
        assert_eq!((overlapped, present), (Status::OverlappingRanges, MARKER));
        assert_eq!(batch, cursor);
    }
}

#[test]
fn a_cursor_with_only_its_tag_is_an_invalid_argument() {
    let row = versioned_order::ORDERS.rows().next().unwrap();
    let bound = Bound::of(&row, 0);
    let cursor = bound.cursor();
    let mut forged = VersionedOrderValueCursor { storage: [ptr::null(); VALUE_CURSOR_WORDS] };
    // SAFETY: the carrier holds at least the tag's four bytes, aligned for them.
    let tag = unsafe { cursor.storage.as_ptr().cast::<u32>().read() };
    // SAFETY: as above.
    unsafe { forged.storage.as_mut_ptr().cast::<u32>().write(tag) };
    let before = forged;
    let mut staged = marked_node();
    let node = NonNull::from(&mut staged).cast::<CursorNode>();
    let mut present = MARKER;
    // SAFETY: the cursor and the outputs outlive the call.
    let status = unsafe {
        bittensor_metal_subtensor_versioned_order_value_cursor_next(
            Some(NonNull::from(&mut forged)),
            Some(node),
            Some(NonNull::from(&mut present)),
        )
    };
    assert_eq!((status, present), (Status::InvalidArgument, MARKER));
    let scratch = CursorNodeMutSlice { ptr: node.as_ptr(), len: 1 };
    assert_eq!(next_many(&mut forged, scratch), (Status::InvalidArgument, UNTOUCHED, MARKER));
    assert_eq!(skip(&mut forged), (Status::InvalidArgument, MARKER));
    assert!(unmarked(&staged));
    assert_eq!(forged, before);
}

#[test]
fn a_verified_signature_consumes_the_order_and_its_cursors() {
    for (index, row) in versioned_order::ORDERS.rows().enumerate() {
        for form in FORMS {
            let bound = Bound::of(&row, form);
            let (_, message) = expected(&row, form);
            let Some((signature, scheme)) = signature_of(index, &row, form, &message) else {
                continue;
            };
            signs_and_consumes(bound, &signature, scheme);
        }
    }
}

/// Checks that a tampered `signature` leaves the order, that `signature` encodes its
/// `MultiSignature`, and that every later use of the order reports it consumed.
fn signs_and_consumes(mut bound: Bound, signature: &[u8; 64], scheme: u8) {
    let mut cursor = bound.cursor();
    let _: (Status, Option<CursorNode>) = next(&mut cursor);
    let copied = cursor;
    if scheme == 0 {
        let mut tampered = *signature;
        tampered[32] ^= 1;
        let (status, output) = multi_signature(&bound, &tampered, scheme);
        assert_eq!(status, Status::CryptoVerificationFailed);
        assert!(output.iter().all(|byte| *byte == MARKER));
    }
    let (status, output) = multi_signature(&bound, signature, scheme);
    assert_eq!(status, Status::Ok);
    assert_eq!(output.first(), Some(&scheme));
    assert_eq!(
        output.get(1..subtensor::versioned_order::MULTISIGNATURE_BYTES),
        Some(signature.as_slice())
    );
    assert_eq!(output.last(), Some(&MARKER));
    let mut form = MARKER;
    assert_eq!(bound.form(Some(NonNull::from(&mut form))), Status::Consumed);
    assert_eq!(next(&mut cursor).0, Status::Consumed);
    let mut later = copied;
    assert_eq!(next(&mut later).0, Status::Consumed);
    assert_eq!(bound.proven.digest(), Status::Consumed);
    let mut staged = marked_node();
    let scratch = CursorNodeMutSlice {
        ptr: NonNull::from(&mut staged).cast::<CursorNode>().as_ptr(),
        len: 1,
    };
    assert_eq!(next_many(&mut later, scratch), (Status::Consumed, UNTOUCHED, MARKER));
    assert_eq!(skip(&mut later), (Status::Consumed, MARKER));
    assert!(unmarked(&staged));
    assert_eq!(later, copied);
    // SAFETY: the room holds the handle's bytes, which the test reads only as bytes.
    let room = unsafe { slice::from_raw_parts(bound.room_start().as_ptr(), VERSIONED_ORDER_BYTES) };
    assert_ne!(room, [MARKER; VERSIONED_ORDER_BYTES].as_slice());
}

//! The values a valid frame is built from: keys, and the handles that the exports open over the
//! pinned metadata and the recorded vectors.
//!
//! Every handle is opened through the C exports; only proof envelopes come from the core's
//! generator.
//!
//! A handle that a case only reads, and every value derived from the pinned metadata alone, is
//! made once per process. A handle that an export consumes or retains is opened for each frame.

use core::ptr::NonNull;
use core::slice;
use std::sync;

use c::crypto::account_ids::AccountId32;
use c::crypto::ed25519::Ed25519Seed;
use c::crypto::sr25519::Sr25519Keypair;
use c::metadata::handle::{self, Metadata, ProofTransaction, ProofValueCursor};
use c::metadata::{encoder, generate, open, value};
use c::runtime::construction::{self, RuntimeTransactionExtension};
use c::slice::{MutSlice, Slice};
use c::status::Status;
use c::subtensor::versioned_order::{self, VersionedOrder};
use crypto::sr25519::{self, Keypair};
use metadata::decode::{self, census};
use metadata::registry::TypeId;
use metadata::value::walk;
use vectors::metadata_proof::{self, ProofInput};
use vectors::table::Row;

use crate::support::valid::{Frame, Opened};

/// The root seed of Substrate's development phrase, in hex: a URI on it derives what the phrase
/// derives, without the phrase's PBKDF2.
const DEVELOPMENT_ROOT: &[u8] =
    b"0xfac7959dbfe72f052e5a0c3c8d6530f202b02fd8f9f5ca3580ec8deb7797479e";

/// The hard path of Alice.
pub(crate) const ALICE_PATH: &[u8] = b"//Alice";

/// Alice's address under the generic prefix 42.
pub(crate) const ALICE_ADDRESS: &[u8] = b"5GrwvaEF5zXb26Fz9rcQpDWS57CtERHpNehXCPcNoHGKutQY";

/// The byte every byte of a test secret is.
const SECRET_BYTE: u8 = 0x42;

/// The decimals of the native token of the proof vectors.
pub(crate) const DECIMALS: u8 = 9;

/// The symbol of the native token of the proof vectors.
pub(crate) const TOKEN_SYMBOL: &[u8] = b"TAO";

/// The type id of `pallet_limit_orders::VersionedOrder` in the pinned metadata.
const VERSIONED_ORDER_TYPE: u32 = 394;

/// The type id of the outer call in the pinned metadata.
pub(crate) const CALL_TYPE: u32 = 149;

/// The type id of `u32` in the pinned metadata.
pub(crate) const U32_TYPE: u32 = 4;

/// Bytes of the output a value encoder writes to.
const ENCODED_BYTES: usize = 256;

/// The readable signing form of a versioned order.
pub(crate) const READABLE: u8 = 2;

/// The pinned metadata as the core opens it, once per process: the workspace, in words for its
/// alignment, and the record that rebuilds the metadata over it.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static CORE: sync::OnceLock<(Vec<u64>, decode::opened::Opened)> = sync::OnceLock::new();

/// The pinned metadata, opened once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static METADATA_HANDLE: sync::OnceLock<Opened> = sync::OnceLock::new();

/// The proof transaction of the transaction vector, opened once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static TRANSACTION_HANDLE: sync::OnceLock<Opened> = sync::OnceLock::new();

/// The proof, the call, the extension and the implicit values of the transaction vector, which
/// the shared proof transaction retains.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static TRANSACTION_VALUES: sync::OnceLock<[Vec<u8>; 4]> = sync::OnceLock::new();

/// The proof value of the vector's call, opened once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static VALUE_HANDLE: sync::OnceLock<Opened> = sync::OnceLock::new();

/// The proof value of the first versioned order, opened once per process and retained by the
/// shared order.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static ORDER_VALUE_HANDLE: sync::OnceLock<Opened> = sync::OnceLock::new();

/// The first versioned order of the vectors in its readable form, bound once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static ORDER_HANDLE: sync::OnceLock<Opened> = sync::OnceLock::new();

/// The envelope of the proof of the vector's call and the call, generated once per process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static CALL_PROOF: sync::OnceLock<[Vec<u8>; 2]> = sync::OnceLock::new();

/// The envelope of the proof of the first versioned order and the order, generated once per
/// process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static ORDER_PROOF: sync::OnceLock<[Vec<u8>; 2]> = sync::OnceLock::new();

/// The transaction extensions of the pinned metadata with the vector's values, split once per
/// process: each identifier, explicit value and implicit value.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static EXTENSIONS: sync::OnceLock<Vec<[Vec<u8>; 3]>> = sync::OnceLock::new();

/// Bytes of the scratch a digest or a proof of the pinned metadata takes, measured once per
/// process.
#[expect(
    clippy::disallowed_types,
    reason = "made once per test process and only read; its handles stay at its address"
)]
static PROOF_SCRATCH: sync::OnceLock<usize> = sync::OnceLock::new();

/// Where a handle lives in a frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    /// In the region of the next parameter, whose argument it is.
    Parameter,
    /// In memory the frame holds for an argument that points into it.
    Held,
}

/// The secret URI of Alice: the development phrase's root seed with her hard path.
pub(crate) fn alice_uri() -> Vec<u8> {
    [DEVELOPMENT_ROOT, ALICE_PATH].concat()
}

/// An ed25519 seed.
pub(crate) const fn ed25519_seed() -> Ed25519Seed {
    Ed25519Seed { bytes: [SECRET_BYTE; 32] }
}

/// The sr25519 keypair of a mini secret.
pub(crate) fn sr25519_keypair() -> Sr25519Keypair {
    let mut keypair = Sr25519Keypair { bytes: [0; sr25519::KEYPAIR_BYTES] };
    Keypair::expand_into(&[SECRET_BYTE; 32], &mut keypair.bytes);
    keypair
}

/// The bytes of the hex cell `name` of `row`.
pub(crate) fn field(row: &Row, name: &str) -> Vec<u8> {
    let cell = row.get(name).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

/// The call, the extension and the implicit values of the proof vector of the pinned metadata.
pub(crate) fn transaction() -> [Vec<u8>; 3] {
    let row = metadata_proof::CURRENT.rows().next().unwrap();
    ["call", "extension", "implicit"].map(|name| field(&row, name))
}

/// The slice that lends `bytes`.
pub(crate) const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

/// The handle `init` opens in a workspace of the size it reports, placed at `place` of `frame`
/// with `handle` bytes addressed.
fn placed<H, F: Fn(MutSlice, &mut usize) -> Option<NonNull<H>>>(
    frame: &mut Frame,
    place: Place,
    handle: usize,
    init: F,
) -> Option<NonNull<H>> {
    let required = measured(frame, &init);
    let workspace = match place {
        Place::Parameter => frame.bound(handle, required),
        Place::Held => frame.room(required),
    };
    init(workspace, &mut 0)
}

/// The handle `init` opens in a workspace of the size it reports, once per process in `cell`,
/// with `handle` bytes addressed.
#[expect(
    clippy::disallowed_types,
    reason = "the cell is one of the statics above, made once per test process and only read"
)]
fn shared<H, F: Fn(MutSlice, &mut usize) -> Option<NonNull<H>>>(
    cell: &'static sync::OnceLock<Opened>,
    handle: usize,
    init: F,
) -> &'static Opened {
    cell.get_or_init(|| {
        let mut scratch = Frame::EMPTY;
        let required = measured(&mut scratch, &init);
        Opened::new(handle, required, |workspace| init(workspace, &mut 0))
    })
}

/// The shared handle `opened` at `place` of `frame`.
fn at_place<H>(frame: &mut Frame, place: Place, opened: &'static Opened) -> Option<NonNull<H>> {
    if place == Place::Parameter {
        frame.lent(opened);
    }
    opened.handle()
}

/// Bytes of the workspace that `init` reports when it is given none.
fn measured<H, F: Fn(MutSlice, &mut usize) -> Option<NonNull<H>>>(
    frame: &mut Frame,
    init: F,
) -> usize {
    let mut required = 0_usize;
    let _: Option<NonNull<H>> = init(frame.room(0), &mut required);
    required
}

/// Opens the pinned metadata in `workspace`, with its size to `required`.
fn open_metadata(workspace: MutSlice, required: &mut usize) -> Option<NonNull<Metadata>> {
    let mut handle = None;
    // SAFETY: the metadata bytes are static and the workspace and the outputs outlive the call.
    let status = unsafe {
        open::bittensor_metal_metadata_init(
            lent(subtensor_metadata::METADATA),
            workspace,
            Some(NonNull::from(required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    handle.filter(|_| status == Status::Ok)
}

/// The pinned metadata, opened once per process.
fn shared_metadata() -> &'static Opened {
    shared(&METADATA_HANDLE, handle::METADATA_HANDLE_BYTES, open_metadata)
}

/// Bytes of the workspace the pinned metadata takes.
pub(crate) fn metadata_workspace() -> usize {
    shared_metadata().workspace()
}

/// The pinned metadata at `place` of `frame`.
fn opened_metadata(frame: &mut Frame, place: Place) -> Option<NonNull<Metadata>> {
    at_place(frame, place, shared_metadata())
}

/// The proof, the call, the extension and the implicit values of the transaction vector.
pub(crate) fn transaction_values() -> [Vec<u8>; 4] {
    let row = metadata_proof::TRANSACTION.rows().next().unwrap();
    ["proof", "call", "extension", "implicit"].map(|name| field(&row, name))
}

/// Opens the proof transaction of `values` in `workspace`, with its size to `required`.
fn open_transaction(
    values: &[Slice; 4],
    workspace: MutSlice,
    required: &mut usize,
) -> Option<NonNull<ProofTransaction>> {
    let &[proof, call, extension, implicit] = values;
    let mut handle = None;
    // SAFETY: the frame holds the values, and the workspace and the outputs outlive the call.
    let status = unsafe {
        open::bittensor_metal_metadata_proof_transaction_init(
            proof,
            call,
            extension,
            implicit,
            workspace,
            Some(NonNull::from(required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    handle.filter(|_| status == Status::Ok)
}

/// The proof transaction of the transaction vector, opened once per process over values that
/// live as long.
fn shared_transaction() -> &'static Opened {
    shared(&TRANSACTION_HANDLE, handle::PROOF_TRANSACTION_HANDLE_BYTES, |workspace, required| {
        let values = TRANSACTION_VALUES.get_or_init(transaction_values).each_ref();
        open_transaction(&values.map(|value| lent(value)), workspace, required)
    })
}

/// Bytes of the workspace the proof transaction of the transaction vector takes.
pub(crate) fn transaction_workspace() -> usize {
    shared_transaction().workspace()
}

/// The proof transaction of the transaction vector at `place` of `frame`.
fn opened_transaction(frame: &mut Frame, place: Place) -> Option<NonNull<ProofTransaction>> {
    at_place(frame, place, shared_transaction())
}

/// The envelope of the proof of `encoded` as a value of `root`, or of the call type, with the
/// token of the vectors.
fn envelope(root: Option<u32>, encoded: &[u8]) -> Vec<u8> {
    recorded_proof(&ProofInput {
        metadata: subtensor_metadata::METADATA,
        root: Some(root.unwrap_or(CALL_TYPE)),
        value: encoded,
        extension: &[],
        implicit: &[],
        outer: None,
        decimals: DECIMALS,
        token_symbol: TOKEN_SYMBOL,
    })
}

/// The proof or proof value envelope the generator writes for `input`, as the recorded vectors
/// hold it.
pub(crate) fn recorded_proof(input: &ProofInput<'_>) -> Vec<u8> {
    field(&metadata_proof::recorded(input).unwrap(), "proof")
}

/// The pinned metadata as the core opens it, rebuilt from the workspace that [`CORE`] holds.
fn core_metadata() -> decode::open::Metadata<'static> {
    let (workspace, opened) = CORE.get_or_init(|| {
        let bytes = census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut workspace = vec![0_u64; bytes.div_ceil(size_of::<u64>())];
        // SAFETY: the words are initialized, and any u64 is eight bytes.
        let work = unsafe { slice::from_raw_parts_mut(workspace.as_mut_ptr().cast(), bytes) };
        let opened =
            decode::open::Metadata::init(subtensor_metadata::METADATA, work).unwrap().opened();
        (workspace, opened)
    });
    let bytes = workspace.len().checked_mul(size_of::<u64>()).unwrap();
    // SAFETY: as above; the workspace is never written again.
    let tables = unsafe { slice::from_raw_parts(workspace.as_ptr().cast(), bytes) };
    decode::open::Metadata::reopen(subtensor_metadata::METADATA, tables, opened).unwrap()
}

/// Opens the proof value of `values`, an envelope and its value, in `workspace`, with its size
/// to `required`.
fn open_value(
    values: &[Slice; 2],
    workspace: MutSlice,
    required: &mut usize,
) -> Option<NonNull<ProofValueCursor>> {
    let &[envelope, encoded] = values;
    let mut handle = None;
    // SAFETY: the frame holds the envelope and the value, and the workspace and the outputs
    // outlive the call.
    let status = unsafe {
        open::bittensor_metal_metadata_proof_value_init(
            envelope,
            encoded,
            workspace,
            Some(NonNull::from(required)),
            Some(NonNull::from(&mut handle)),
        )
    };
    handle.filter(|_| status == Status::Ok)
}

/// The envelope of the proof of the vector's call and the call, generated once per process.
fn shared_call_proof() -> &'static [Vec<u8>; 2] {
    CALL_PROOF.get_or_init(|| {
        let [call, _, _] = transaction();
        [envelope(None, &call), call]
    })
}

/// The envelope of the proof of the vector's call and the call.
pub(crate) fn call_proof() -> [Vec<u8>; 2] {
    shared_call_proof().clone()
}

/// The proof value of the vector's call, opened once per process over the shared proof.
fn shared_value() -> &'static Opened {
    shared(&VALUE_HANDLE, handle::PROOF_VALUE_HANDLE_BYTES, |workspace, required| {
        open_value(&shared_call_proof().each_ref().map(|value| lent(value)), workspace, required)
    })
}

/// Bytes of the workspace the proof value of the vector's call takes.
pub(crate) fn value_workspace() -> usize {
    shared_value().workspace()
}

/// The first versioned order of the vectors: the envelope of its proof and its encoding,
/// generated once per process, and its signer.
fn order_proof() -> (&'static [Vec<u8>; 2], AccountId32) {
    let row = vectors::versioned_order::ORDERS.rows().next().unwrap();
    let signer = AccountId32 { bytes: <[u8; 32]>::try_from(field(&row, "signer")).unwrap() };
    let proof = ORDER_PROOF.get_or_init(|| {
        let encoded = field(&row, "encoded");
        [envelope(Some(VERSIONED_ORDER_TYPE), &encoded), encoded]
    });
    (proof, signer)
}

/// The proof value of the first versioned order of the vectors, opened at `place` of `frame`
/// in a workspace of its own, for an export that retains it, and its signer.
fn opened_order_value(
    frame: &mut Frame,
    place: Place,
) -> (Option<NonNull<ProofValueCursor>>, AccountId32) {
    let (proof, signer) = order_proof();
    let values = proof.each_ref().map(|value| frame.hold(value));
    let value = placed(frame, place, handle::PROOF_VALUE_HANDLE_BYTES, |workspace, required| {
        open_value(&values, workspace, required)
    });
    (value, signer)
}

/// Binds the order of the proof value `value`, signed by `signer`, in its readable form in
/// `workspace`.
fn bind_order(
    value: Option<NonNull<ProofValueCursor>>,
    signer: &AccountId32,
    workspace: MutSlice,
) -> Option<NonNull<VersionedOrder>> {
    let mut order = None;
    // SAFETY: the proof value and the workspace outlive the call, and the signer and the output
    // are valid for it.
    let status = unsafe {
        versioned_order::bittensor_metal_subtensor_versioned_order_init(
            value,
            Some(NonNull::from(signer)),
            READABLE,
            workspace,
            Some(NonNull::from(&mut order)),
        )
    };
    order.filter(|_| status == Status::Ok)
}

/// The first versioned order of the vectors in its readable form, bound once per process over
/// a proof value of its own that lives as long.
fn shared_order() -> &'static Opened {
    ORDER_HANDLE.get_or_init(|| {
        let (proof, signer) = order_proof();
        let value =
            shared(&ORDER_VALUE_HANDLE, handle::PROOF_VALUE_HANDLE_BYTES, |workspace, required| {
                open_value(&proof.each_ref().map(|value| lent(value)), workspace, required)
            });
        Opened::new(
            versioned_order::VERSIONED_ORDER_BYTES,
            versioned_order::VERSIONED_ORDER_BYTES,
            |workspace| bind_order(value.handle(), &signer, workspace),
        )
    })
}

/// The first versioned order of the vectors in its readable form, bound at `place` of `frame`
/// over a proof value of its own, for an export that consumes it.
fn bound_order(frame: &mut Frame, place: Place) -> Option<NonNull<VersionedOrder>> {
    let (value, signer) = opened_order_value(frame, Place::Held);
    let workspace = match place {
        Place::Parameter => frame
            .bound(versioned_order::VERSIONED_ORDER_BYTES, versioned_order::VERSIONED_ORDER_BYTES),
        Place::Held => frame.room(versioned_order::VERSIONED_ORDER_BYTES),
    };
    bind_order(value, &signer, workspace)
}

/// Adds a parameter whose argument is the pinned metadata's handle.
pub(crate) fn metadata(frame: &mut Frame) {
    let _: Option<NonNull<Metadata>> = opened_metadata(frame, Place::Parameter);
}

/// The handle of the pinned metadata, in memory the frame holds.
pub(crate) fn metadata_handle(frame: &mut Frame) -> Option<NonNull<Metadata>> {
    opened_metadata(frame, Place::Held)
}

/// Adds a parameter whose argument is the handle of the proof transaction of the transaction
/// vector.
pub(crate) fn proof_transaction(frame: &mut Frame) {
    let _: Option<NonNull<ProofTransaction>> = opened_transaction(frame, Place::Parameter);
}

/// The handle of the proof transaction of the transaction vector, in memory the frame holds.
pub(crate) fn proof_transaction_handle(frame: &mut Frame) -> Option<NonNull<ProofTransaction>> {
    opened_transaction(frame, Place::Held)
}

/// Adds a parameter whose argument is the handle of the proof value of the vector's call.
pub(crate) fn proof_value(frame: &mut Frame) {
    let _: Option<NonNull<ProofValueCursor>> = at_place(frame, Place::Parameter, shared_value());
}

/// Adds a parameter whose argument is the handle of the proof value of the first versioned
/// order of the vectors, and returns the order's signer.
pub(crate) fn order_value(frame: &mut Frame) -> AccountId32 {
    opened_order_value(frame, Place::Parameter).1
}

/// Adds a parameter whose argument is the first versioned order of the vectors, bound in its
/// readable form.
pub(crate) fn order(frame: &mut Frame) {
    let _: Option<NonNull<VersionedOrder>> = at_place(frame, Place::Parameter, shared_order());
}

/// Adds a parameter whose argument is the first versioned order of the vectors, bound in its
/// readable form over a proof value of its own, for an export that consumes it.
pub(crate) fn order_to_consume(frame: &mut Frame) {
    let _: Option<NonNull<VersionedOrder>> = bound_order(frame, Place::Parameter);
}

/// The first versioned order of the vectors, bound in its readable form.
pub(crate) fn order_handle() -> Option<NonNull<VersionedOrder>> {
    shared_order().handle()
}

/// Adds a parameter whose argument is a value cursor over the `u32` 1 in the pinned metadata.
pub(crate) fn value_cursor(frame: &mut Frame) {
    let metadata = metadata_handle(frame);
    let encoded = frame.hold(&1_u32.to_le_bytes());
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the metadata and the value, and the cursor is its region.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_type_init(
                metadata, U32_TYPE, encoded, cursor,
            )
        }
    });
}

/// Adds a parameter whose argument is a value encoder cursor started on the type `type_id` of
/// the pinned metadata, over an output the frame holds.
pub(crate) fn encoder_cursor(frame: &mut Frame, type_id: u32) {
    let metadata = metadata_handle(frame);
    let output = frame.room(ENCODED_BYTES);
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the metadata and the output, and the cursor is its region.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                metadata, type_id, output, cursor,
            )
        }
    });
}

/// Bytes of the scratch a digest or a proof of the pinned metadata takes.
pub(crate) fn proof_scratch() -> usize {
    *PROOF_SCRATCH.get_or_init(|| {
        let mut required = 0_usize;
        // SAFETY: the shared metadata lives as long as the process, and the output outlives the
        // call.
        let _: Status = unsafe {
            generate::bittensor_metal_metadata_proof_encode_scratch_size(
                shared_metadata().handle(),
                Some(NonNull::from(&mut required)),
            )
        };
        required
    })
}

/// The bare extrinsic of `call` under the pinned metadata.
pub(crate) fn bare_extrinsic(frame: &mut Frame, call: &[u8]) -> Vec<u8> {
    let metadata = metadata_handle(frame);
    let bytes = call.len().checked_add(ENCODED_BYTES).expect("an extrinsic fits the address space");
    let mut encoded = vec![0_u8; bytes];
    let mut written = 0_usize;
    let output = MutSlice { ptr: encoded.as_mut_ptr(), len: encoded.len() };
    // SAFETY: the frame holds the metadata, the call is lent, and the outputs outlive the call.
    let _: Status = unsafe {
        construction::bittensor_metal_runtime_bare_extrinsic_encode(
            metadata,
            lent(call),
            output,
            Some(NonNull::from(&mut written)),
        )
    };
    encoded.truncate(written);
    encoded
}

/// The value of `ty` at the front of `bytes`, and the bytes after it.
fn split_value<'bytes>(
    metadata: &decode::open::Metadata<'_>,
    ty: TypeId,
    bytes: &'bytes [u8],
) -> (&'bytes [u8], &'bytes [u8]) {
    walk::decode(metadata, ty, bytes).unwrap()
}

/// The transaction extensions of the pinned metadata with the values of the vector's
/// transaction: each identifier, explicit value and implicit value.
fn split_extensions() -> Vec<[Vec<u8>; 3]> {
    let [_, extension, implicit] = transaction();
    let metadata = core_metadata();
    let mut cursor = metadata.transaction_extension_cursor().unwrap();
    let (mut explicit_rest, mut implicit_rest) = (extension.as_slice(), implicit.as_slice());
    let mut values = Vec::new();
    while let Some(item) = cursor.next(&metadata).unwrap() {
        let (explicit_value, explicit_after) = split_value(&metadata, item.ty, explicit_rest);
        let (implicit_value, implicit_after) = split_value(&metadata, item.implicit, implicit_rest);
        values.push([item.identifier, explicit_value, implicit_value].map(Vec::from));
        (explicit_rest, implicit_rest) = (explicit_after, implicit_after);
    }
    values
}

/// The transaction extensions of the pinned metadata with the values of the vector's
/// transaction, each held by `frame`.
pub(crate) fn extensions(frame: &mut Frame) -> Vec<RuntimeTransactionExtension> {
    let split = EXTENSIONS.get_or_init(split_extensions);
    split
        .iter()
        .map(|[identifier, extension, implicit]| RuntimeTransactionExtension {
            identifier: frame.hold(identifier),
            extension: frame.hold(extension),
            implicit: frame.hold(implicit),
        })
        .collect()
}

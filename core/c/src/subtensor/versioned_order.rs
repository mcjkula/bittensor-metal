//! The `VersionedOrder` exports: an order bound to a proof value in caller workspace, its
//! signing payload and message, the `MultiSignature` of a signature over it, and a value cursor
//! over the order.
//!
//! The order handle holds its own address, the proof value handle's address and the integer
//! record of the order; each call rebuilds the proof value and checks the record against it.

use core::ptr::{self, NonNull};

use crypto::{ed25519, sr25519};
use metadata::cursor::CursorError;
use metadata::cursor::progress::Progress;
use metadata::registry;
use metadata::schema::SchemaError;
use subtensor::versioned_order::{
    self, AuthorizedOrder, Order, OrderError, PayloadError, SignatureError, SigningForm,
};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::metadata::handle::{self, ProofValueCursor, ProofValueRetention};
use crate::metadata::node::{CursorNode, CursorNodeMutSlice, UninitCursorNode};
use crate::metadata::proof_value;
use crate::metadata::walk::{self, StepAction};
use crate::range::{Extent, Range, Separated, SingleCheck};
use crate::slice::{self, MutSlice};
use crate::status::Status;

/// Whether addresses are 64 bits wide; the header has a 64-bit and a 32-bit layout.
const WIDE: bool = size_of::<usize>() == size_of::<u64>();

/// Bytes of the order handle stored in a workspace, matching
/// `BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_BYTES`.
pub const VERSIONED_ORDER_BYTES: usize = if WIDE {
    144
} else if align_of::<u64>() == size_of::<u64>() {
    96
} else {
    92
};

/// Alignment of the order handle and of the workspace that holds it, as the header's
/// `BITTENSOR_METAL_SUBTENSOR_VERSIONED_ORDER_ALIGNMENT`.
pub const VERSIONED_ORDER_ALIGNMENT: usize = align_of::<u64>();

/// Bytes of `BittensorMetalSubtensorVersionedOrderValueCursor`.
pub const VERSIONED_ORDER_VALUE_CURSOR_BYTES: usize = 592;

/// Alignment of `BittensorMetalSubtensorVersionedOrderValueCursor`.
const CURSOR_ALIGNMENT: usize = 8;

/// The tag of a value cursor over a versioned order.
const ORDER_VALUE_TAG: u32 = 0x4F56_4354;

/// Bytes after a walk's last field up to its alignment on a 64-bit target, kept zero so a store
/// writes no indeterminate byte to caller memory.
const TAIL: usize = if WIDE { 4 } else { 0 };

/// Words of a value cursor carrier.
const VALUE_CURSOR_WORDS: usize = VERSIONED_ORDER_VALUE_CURSOR_BYTES / size_of::<*const ()>();

/// The header's `BittensorMetalSubtensorVersionedOrder`, which C knows only by its address.
#[derive(Debug)]
#[repr(C)]
pub struct VersionedOrder {
    /// No byte C may read.
    opaque: [u8; 0],
}

/// The header's `BittensorMetalSubtensorVersionedOrderValueCursor`: caller storage for one
/// value cursor over an order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C, align(8))]
pub struct VersionedOrderValueCursor {
    /// The storage, in words that keep the provenance of the addresses they hold.
    storage: [*const (); VALUE_CURSOR_WORDS],
}

/// The order handle stored at the start of a versioned-order workspace.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
struct OrderHandle {
    /// The handle's own address, which a moved or forged handle does not hold.
    address: *const u8,
    /// The proof value handle the order borrows.
    value: *const u8,
    /// The order.
    order: Order,
}

/// A value cursor over the order of an order handle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
struct OrderValueWalk {
    /// Names this state.
    tag: u32,
    /// Zero.
    reserved: u32,
    /// The order handle.
    order: *const u8,
    /// The first byte of the order's encoding.
    source: *const u8,
    /// Bytes of the order's encoding.
    source_len: usize,
    /// Where the walk is.
    progress: Progress,
    /// The bytes up to the alignment, kept zero.
    tail: [u8; TAIL],
}

const _: () = assert!(
    size_of::<VersionedOrder>() == 0
        && size_of::<VersionedOrderValueCursor>() == VERSIONED_ORDER_VALUE_CURSOR_BYTES
        && align_of::<VersionedOrderValueCursor>() == CURSOR_ALIGNMENT,
    "C knows an order by its address, and its value cursor by the header's layout",
);

const _: () = assert!(
    size_of::<OrderHandle>() == 2 * size_of::<usize>() + size_of::<Order>()
        && size_of::<OrderHandle>() <= VERSIONED_ORDER_BYTES
        && align_of::<OrderHandle>() == VERSIONED_ORDER_ALIGNMENT,
    "an order handle fits VERSIONED_ORDER_BYTES with no padding",
);

const _: () = assert!(
    size_of::<OrderValueWalk>()
        == 2 * size_of::<u32>() + 3 * size_of::<usize>() + size_of::<Progress>() + TAIL
        && size_of::<OrderValueWalk>() <= VERSIONED_ORDER_VALUE_CURSOR_BYTES
        && align_of::<OrderValueWalk>() <= align_of::<VersionedOrderValueCursor>(),
    "an order value cursor fits BittensorMetalSubtensorVersionedOrderValueCursor",
);

/// What an encode export writes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Encoded {
    /// The signing payload.
    Payload,
    /// The signing message.
    Message,
}

/// An order handle a call has admitted, with the proof value it borrows.
#[derive(Debug)]
struct AdmittedOrder {
    /// The handle's address.
    address: NonNull<u8>,
    /// The proof value handle, which a cursor holds.
    bound: ProofValueRetention,
}

impl OrderHandle {
    /// The handle at `address` of `order`, which borrows the proof value handle at `value`.
    fn new(address: *const u8, value: *const u8, order: &Order) -> Self {
        let _: usize = value.expose_provenance();
        Self { address, value, order: *order }
    }

    /// Returns the address of the proof value handle. The caller stores it as an address, so it
    /// takes the provenance exposed there: a forged address reaches the handle checks.
    fn value(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.value.addr())
    }
}

impl OrderValueWalk {
    /// Initializes the walk directly in `out` without staging a full walk on the stack.
    ///
    /// # Safety
    ///
    /// `out` is aligned, writable and separated from every other buffer of the call.
    unsafe fn write_start(
        output: NonNull<VersionedOrderValueCursor>,
        order: *const u8,
        source: &[u8],
        type_id: registry::TypeId,
    ) {
        let _: usize = order.expose_provenance();
        // SAFETY: the caller guarantees `out` is aligned and writable for the full carrier.
        unsafe { output.write_bytes(0, 1) };
        let mut walk_ptr = output.cast::<Self>();
        // SAFETY: every byte of `out` is initialized to zero, which is valid for every field,
        // and the walk fits `VersionedOrderValueCursor` at its alignment (asserted).
        let walk = unsafe { walk_ptr.as_mut() };
        walk.tag = ORDER_VALUE_TAG;
        walk.order = order;
        walk.source = source.as_ptr();
        walk.source_len = source.len();
        walk.progress.write_root_zeroed(type_id);
    }

    /// Returns the address of the order handle, as [`OrderHandle::value`].
    fn order(&self) -> *const u8 {
        ptr::with_exposed_provenance(self.order.addr())
    }

    /// Zeros the reserved tail after a successful step.
    const fn clear_tail(&mut self) {
        self.tail = [0; TAIL];
    }
}

impl AdmittedOrder {
    /// The record in the order handle, which the caller lends unchanged.
    fn order(&self) -> &Order {
        // SAFETY: admission checked the address and alignment of the handle, which the
        // caller lends for the call; every field takes every bit pattern.
        &unsafe { self.address.cast::<OrderHandle>().as_ref() }.order
    }

    /// Advances a batch directly on the cursor's progress so only one staged copy sits on the
    /// stack.
    ///
    /// # Safety
    ///
    /// As [`Self::step`].
    unsafe fn next_many(
        &self,
        carrier: NonNull<VersionedOrderValueCursor>,
        slots: &mut [UninitCursorNode],
    ) -> Result<(usize, bool), Status> {
        let value = self.bound.bound();
        // SAFETY: the caller guarantees the proof value stays as its init export left it.
        let source = unsafe { admission::input(value.encoded()) }?;
        let mut carrier = carrier.cast::<OrderValueWalk>();
        // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        if source.as_ptr() != state.source || source.len() != state.source_len {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the envelope and workspace stay as init left them.
        let leaf_view = unsafe { value.leaf_view() }?;
        let batch = state
            .progress
            .next_nodes(
                &leaf_view,
                source,
                |node, slot| {
                    slot.replace(&node);
                },
                slots,
            )
            .map_err(walk::status)?;
        state.clear_tail();
        Ok((batch.written, batch.done))
    }

    /// Takes `step` in place on the cursor in `carrier` once the source its state names is the
    /// order's encoding; a failed step leaves it as it was.
    ///
    /// # Safety
    ///
    /// `carrier` is the carrier [`admit_walk`] read, writable and separated from every buffer of
    /// the call, and the order and its proof value stay as the init exports left them.
    unsafe fn step(
        &self,
        carrier: NonNull<VersionedOrderValueCursor>,
        step: StepAction,
    ) -> Result<bool, Status> {
        let value = self.bound.bound();
        // SAFETY: the caller guarantees the proof value stays as its init export left it.
        let source = unsafe { admission::input(value.encoded()) }?;
        let mut carrier = carrier.cast::<OrderValueWalk>();
        // SAFETY: the carrier is admitted aligned, writable and exclusively lent for this call.
        let state = unsafe { carrier.as_mut() };
        if source.as_ptr() != state.source || source.len() != state.source_len {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the envelope and workspace stay as init left them.
        let leaf_view = unsafe { value.leaf_view() }?;
        let output = step.take(&mut state.progress, &leaf_view, source).map_err(walk::status)?;
        state.clear_tail();
        Ok(output)
    }

    /// The bytes of the handle, which no writable buffer of a call may overlap.
    fn extent(&self) -> Extent {
        Extent::elements(self.address.as_ptr().cast_const(), VERSIONED_ORDER_BYTES)
    }
}

/// Binds the proof value `value` to the `VersionedOrder` it holds, signed by `expected_signer`
/// in `form`, in `workspace`, and writes the order's address to `out_order`.
///
/// # Safety
///
/// `value`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_value_init` filled; `expected_signer`, when not null, is
/// readable; `workspace` describes writable bytes; `out_order`, when not null, is valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_init(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    form: u8,
    workspace: MutSlice,
    out_order: Option<NonNull<Option<NonNull<VersionedOrder>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { init(value, expected_signer, form, workspace, out_order) })
}

/// Writes the signing payload of `order` to `out`, and its length to `out_written`, also when
/// `out` is too small.
///
/// # Safety
///
/// `order`, when not null and aligned, addresses an order the init export wrote, whose proof
/// value is unchanged; `out` describes writable bytes; `out_written`, when not null, is valid for
/// a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_signing_payload_encode(
    order: Option<NonNull<VersionedOrder>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode(order, output, out_written, Encoded::Payload) })
}

/// Writes the signing message of `order` to `out`, and its length to `out_written`, also when
/// `out` is too small.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_payload_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_signing_message_encode(
    order: Option<NonNull<VersionedOrder>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode(order, output, out_written, Encoded::Message) })
}

/// Verifies `signature` over the signing message of `order`, consumes the order and its proof
/// value, and writes the `MultiSignature` to `out`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_payload_encode`]; `signature`, when not
/// null, is readable; `out`, when not null, is valid for a write of its bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(
    order: Option<NonNull<VersionedOrder>>,
    signature: Option<NonNull<Ed25519Signature>>,
    output: Option<NonNull<[u8; versioned_order::MULTISIGNATURE_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        multi_signature(order, signature, output, ed25519_multi_signature)
    })
}

/// As [`bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode`], for an
/// sr25519 signature.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode(
    order: Option<NonNull<VersionedOrder>>,
    signature: Option<NonNull<Sr25519Signature>>,
    output: Option<NonNull<[u8; versioned_order::MULTISIGNATURE_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        multi_signature(order, signature, output, sr25519_multi_signature)
    })
}

/// Writes the signing form of `order` to `out_form`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_payload_encode`]; `out_form`, when not
/// null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_signing_form(
    order: Option<NonNull<VersionedOrder>>,
    out_form: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { signing_form(order, out_form) })
}

/// Starts a value cursor over the order `order` holds.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_payload_encode`]; `out_cursor`, when
/// not null and aligned, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_value_cursor_init(
    order: Option<NonNull<VersionedOrder>>,
    out_cursor: Option<NonNull<VersionedOrderValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { cursor_init(order, out_cursor) })
}

/// Writes the next node of `cursor` to `out_node`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor the init export wrote, whose order and proof
/// value are unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_value_cursor_next(
    cursor: Option<NonNull<VersionedOrderValueCursor>>,
    out_node: Option<NonNull<CursorNode>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next(
            cursor.map(NonNull::cast),
            VERSIONED_ORDER_VALUE_CURSOR_BYTES,
            out_node,
            out_has_value,
            step_order,
        )
    })
}

/// Writes up to `scratch_nodes.len` next nodes of `cursor` to `scratch_nodes`, how many to
/// `out_written`, and whether the order is complete to `out_done`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_value_cursor_next`]; `scratch_nodes`, when not
/// empty, describes writable nodes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_value_cursor_next_many(
    cursor: Option<NonNull<VersionedOrderValueCursor>>,
    scratch_nodes: CursorNodeMutSlice,
    out_written: Option<NonNull<usize>>,
    out_done: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_next_many(
            cursor.map(NonNull::cast),
            VERSIONED_ORDER_VALUE_CURSOR_BYTES,
            scratch_nodes,
            out_written,
            out_done,
            step_order_many,
        )
    })
}

/// Skips the children of the last node of `cursor`, and writes whether it had any to
/// `out_skipped`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_value_cursor_next`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_value_cursor_skip(
    cursor: Option<NonNull<VersionedOrderValueCursor>>,
    out_skipped: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        walk::cursor_skip(
            cursor.map(NonNull::cast),
            VERSIONED_ORDER_VALUE_CURSOR_BYTES,
            out_skipped,
            step_order,
        )
    })
}

/// Validates a proof value as `VersionedOrder::Authorized` owned by `*expected_signer` and
/// computes its 32-byte `order_id` under `*genesis_hash` into `output_order_id`.
///
/// # Safety
///
/// `value`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_value_init` filled; `expected_signer` and `genesis_hash`, when
/// not null, are readable; `output_order_id`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_authorized_order_id(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    genesis_hash: Option<NonNull<H256>>,
    output_order_id: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        authorized_order_id(value, expected_signer, genesis_hash, output_order_id)
    })
}

/// Validates a proof value as `VersionedOrder::Authorized` owned by `*expected_signer` and
/// computes its 64-byte SHAKE256 `approval_commitment` under `*genesis_hash` into
/// `output_commitment`.
///
/// # Safety
///
/// `value`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_value_init` filled; `expected_signer` and `genesis_hash`, when
/// not null, are readable; `output_commitment`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_versioned_order_authorized_approval_commitment(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    genesis_hash: Option<NonNull<H256>>,
    output_commitment: Option<NonNull<[u8; versioned_order::APPROVAL_COMMITMENT_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        authorized_approval_commitment(value, expected_signer, genesis_hash, output_commitment)
    })
}

/// Computes the 32-byte `order_id` of a `VersionedOrder::Authorized`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_authorized_order_id`].
unsafe fn authorized_order_id(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    genesis_hash: Option<NonNull<H256>>,
    output_order_id: Option<NonNull<H256>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output_order_id)];
    // SAFETY: the caller guarantees a proof value handle its init export wrote.
    let (bound, separated) = unsafe { proof_value::admitted_value(value, writable) }?;
    let _: Separated = admission::check_borrowed_slices(
        &writable,
        &[Extent::pointee(expected_signer), Extent::pointee(genesis_hash)],
        separated,
    )?;
    let signer = admission::admitted(expected_signer)?;
    let genesis = admission::admitted(genesis_hash)?;
    let output = admission::admitted(output_order_id)?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let leaf = unsafe { bound.leaf_view() }?;
    // SAFETY: as above.
    let encoded = unsafe { admission::input(bound.encoded()) }?;
    // SAFETY: as above.
    let spec_name = unsafe { bound.spec_name() }?;
    // SAFETY: `signer` and `genesis` are admitted and separated from `output`; alignment is 1.
    let AccountId32 { bytes: signer_bytes } = unsafe { signer.as_ref() };
    // SAFETY: as above.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    let order = AuthorizedOrder::new_from_parts(
        &leaf,
        bound.root_type_id(),
        encoded,
        spec_name,
        signer_bytes,
    )
    .map_err(order_status)?;
    let order_id = order.order_id_bytes(encoded, genesis_bytes).map_err(payload_status)?;
    // SAFETY: `output` is admitted and separated from every input; written only on Ok.
    unsafe { admission::put(output, H256 { bytes: order_id }) };
    Ok(())
}

/// Computes the 64-byte `approval_commitment` of a `VersionedOrder::Authorized`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_authorized_approval_commitment`].
unsafe fn authorized_approval_commitment(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    genesis_hash: Option<NonNull<H256>>,
    output_commitment: Option<NonNull<[u8; versioned_order::APPROVAL_COMMITMENT_BYTES]>>,
) -> Result<(), Status> {
    let writable = [Extent::pointee(output_commitment)];
    // SAFETY: the caller guarantees a proof value handle its init export wrote.
    let (bound, separated) = unsafe { proof_value::admitted_value(value, writable) }?;
    let _: Separated = admission::check_borrowed_slices(
        &writable,
        &[Extent::pointee(expected_signer), Extent::pointee(genesis_hash)],
        separated,
    )?;
    let signer = admission::admitted(expected_signer)?;
    let genesis = admission::admitted(genesis_hash)?;
    let output = admission::admitted(output_commitment)?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let leaf = unsafe { bound.leaf_view() }?;
    // SAFETY: as above.
    let encoded = unsafe { admission::input(bound.encoded()) }?;
    // SAFETY: as above.
    let spec_name = unsafe { bound.spec_name() }?;
    // SAFETY: `signer` and `genesis` are admitted and separated from `output`; alignment is 1.
    let AccountId32 { bytes: signer_bytes } = unsafe { signer.as_ref() };
    // SAFETY: as above.
    let H256 { bytes: genesis_bytes } = unsafe { genesis.as_ref() };
    let order = AuthorizedOrder::new_from_parts(
        &leaf,
        bound.root_type_id(),
        encoded,
        spec_name,
        signer_bytes,
    )
    .map_err(order_status)?;
    let commitment =
        order.approval_commitment_bytes(encoded, genesis_bytes).map_err(payload_status)?;
    // SAFETY: `output` is admitted and separated from every input; written only on Ok.
    unsafe { admission::put(output, commitment) };
    Ok(())
}

/// Binds an order.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_init`].
unsafe fn init(
    value: Option<NonNull<ProofValueCursor>>,
    expected_signer: Option<NonNull<AccountId32>>,
    form: u8,
    workspace: MutSlice,
    out_order: Option<NonNull<Option<NonNull<VersionedOrder>>>>,
) -> Result<(), Status> {
    let writable = [workspace.extent(), Extent::pointee(out_order)];
    // SAFETY: the caller guarantees a handle the proof value init export wrote.
    let (bound, separated) = unsafe { proof_value::admitted_value(value, writable) }?;
    let separated =
        admission::check_one_borrowed(&writable, Extent::pointee(expected_signer), separated)?;
    let signer = admission::admitted(expected_signer)?;
    let output = admission::admitted(out_order)?;
    let Separated { .. } = separated;
    if workspace.len < VERSIONED_ORDER_BYTES {
        return Err(Status::InsufficientWorkspace);
    }
    let handle_address = NonNull::new(workspace.ptr).ok_or(Status::InvalidArgument)?;
    if !handle_address.addr().get().is_multiple_of(VERSIONED_ORDER_ALIGNMENT) {
        return Err(Status::MisalignedBuffer);
    }
    let form = SigningForm::try_from_byte(form).ok_or(Status::InvalidArgument)?;
    // SAFETY: `handle_address` is aligned and holds `VERSIONED_ORDER_BYTES` writable separated
    // bytes; `bound` and `signer` are admitted and separated.
    unsafe { build_and_write_order(bound, signer, form, handle_address) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, Some(handle_address.cast::<VersionedOrder>())) };
    Ok(())
}

/// Decodes and binds a versioned order and writes its handle out of line.
///
/// # Safety
///
/// `handle_address` holds `VERSIONED_ORDER_BYTES` aligned writable separated bytes; `bound` and
/// `signer` are admitted and separated.
// reason: stack-frame barrier keeping Order and OrderHandle stack slots out of early-rejection
// calls of bittensor_metal_subtensor_versioned_order_init on Cortex-M33.
#[inline(never)]
unsafe fn build_and_write_order(
    bound: handle::AdmittedProofValueCursor,
    signer: NonNull<AccountId32>,
    form: SigningForm,
    handle_address: NonNull<u8>,
) -> Result<(), Status> {
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let leaf = unsafe { bound.leaf_view() }?;
    // SAFETY: as above.
    let encoded = unsafe { admission::input(bound.encoded()) }?;
    // SAFETY: as above.
    let spec_name = unsafe { bound.spec_name() }?;
    // SAFETY: the signer is admitted; `AccountId32` has alignment 1 and takes every bit pattern.
    let signer = unsafe { signer.as_ref() };
    let order = Order::new_from_parts(
        &leaf,
        bound.root_type_id(),
        encoded,
        spec_name,
        bound.base58_prefix(),
        &signer.bytes,
        form,
    )
    .map_err(order_status)?;
    let value_address = bound.address();
    // SAFETY: the proof value's workspace is writable, as its init export required, and the
    // owner byte lies outside every borrow of the value.
    let _: ProofValueRetention = unsafe { bound.retain() }?;
    let handle = OrderHandle::new(handle_address.as_ptr().cast_const(), value_address, &order);
    // SAFETY: the workspace holds the handle's bytes at an alignment checked above, and it is
    // separated from every other buffer of the call.
    unsafe { handle_address.cast::<OrderHandle>().write(handle) };
    Ok(())
}

/// Writes the signing payload or message of an order.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_payload_encode`].
unsafe fn encode(
    order: Option<NonNull<VersionedOrder>>,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
    encoded: Encoded,
) -> Result<(), Status> {
    let writable = [output.extent(), Extent::pointee(out_written)];
    // SAFETY: the caller guarantees an order the init export wrote.
    let (admitted_order, separated) = unsafe { admit_order(order, writable, []) }?;
    let written = admission::admitted(out_written)?;
    let value = admitted_order.bound.bound();
    // SAFETY: the handle is admitted and its encoding stays as init left it.
    let order_bytes = unsafe { admission::input(value.encoded()) }?;
    let prefix = value.base58_prefix();
    let record = admitted_order.order();
    let len = match encoded {
        Encoded::Payload => record.payload_len(),
        Encoded::Message => record.message_len(),
    };
    if output.len < len {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, len) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the caller guarantees the output is writable, separated from every other buffer,
    // and holds `len` bytes.
    let room = unsafe { admission::output_zeroed(output, len, separated) }?;
    let result = match encoded {
        Encoded::Payload => record.signing_payload_bytes(order_bytes, prefix, room),
        Encoded::Message => record.signing_message_bytes(order_bytes, prefix, room),
    };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(written, len) };
    result.map_err(payload_status)
}

/// Verification and `MultiSignature` encoding callback for a signature scheme.
type OrderSigner<T> = fn(
    &Order,
    &[u8],
    u16,
    &T,
) -> Result<[u8; versioned_order::MULTISIGNATURE_BYTES], SignatureError>;

/// Verifies a signature with `scheme` and encodes its `MultiSignature`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode`].
unsafe fn multi_signature<T: Copy>(
    order: Option<NonNull<VersionedOrder>>,
    signature: Option<NonNull<T>>,
    output: Option<NonNull<[u8; versioned_order::MULTISIGNATURE_BYTES]>>,
    scheme: OrderSigner<T>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees an order the init export wrote.
    let (admitted_order, _) = unsafe { admit_order(order, [], [Extent::pointee(signature)]) }?;
    let signature = admission::admitted(signature)?;
    let output = admission::admitted(output)?;
    let [workspace, ..] = admitted_order.bound.bound().retained();
    let borrowed = [admitted_order.extent(), workspace, Extent::pointee(Some(signature))];
    let _: Separated = admission::separate([Extent::pointee(Some(output))], borrowed)?;
    let value = admitted_order.bound.bound();
    // SAFETY: the handle is admitted and its encoding stays as init left it.
    let order_bytes = unsafe { admission::input(value.encoded()) }?;
    let prefix = value.base58_prefix();
    const {
        assert!(align_of::<T>() == 1, "header signatures are byte arrays with alignment 1");
    }
    // SAFETY: the signature is admitted and separated from every writable buffer; `T` has
    // alignment 1 and takes every bit pattern.
    let signature = unsafe { signature.as_ref() };
    let encoded =
        scheme(admitted_order.order(), order_bytes, prefix, signature).map_err(signature_status)?;
    // SAFETY: the proof value's workspace is writable, as its init export required, and no
    // borrow of the value is used after this point.
    unsafe { admitted_order.bound.consume() };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, encoded) };
    Ok(())
}

/// The `MultiSignature` of an ed25519 signature that verifies over the order.
fn ed25519_multi_signature(
    order: &Order,
    encoded: &[u8],
    prefix: u16,
    signature: &Ed25519Signature,
) -> Result<[u8; versioned_order::MULTISIGNATURE_BYTES], SignatureError> {
    order.multi_signature_ed25519_bytes(
        encoded,
        prefix,
        &ed25519::Signature { bytes: signature.bytes },
    )
}

/// The `MultiSignature` of an sr25519 signature that verifies over the order.
fn sr25519_multi_signature(
    order: &Order,
    encoded: &[u8],
    prefix: u16,
    signature: &Sr25519Signature,
) -> Result<[u8; versioned_order::MULTISIGNATURE_BYTES], SignatureError> {
    order.multi_signature_sr25519_bytes(
        encoded,
        prefix,
        &sr25519::Signature { bytes: signature.bytes },
    )
}

/// Writes an order's signing form.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_signing_form`].
unsafe fn signing_form(
    order: Option<NonNull<VersionedOrder>>,
    out_form: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees an order the init export wrote.
    let (admitted_order, _) = unsafe { admit_order_one(order, Extent::pointee(out_form)) }?;
    let output = admission::admitted(out_form)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, admitted_order.order().form_byte()) };
    Ok(())
}

/// Starts a value cursor over an order.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_versioned_order_value_cursor_init`].
unsafe fn cursor_init(
    order: Option<NonNull<VersionedOrder>>,
    out_cursor: Option<NonNull<VersionedOrderValueCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees an order the init export wrote.
    let (admitted_order, _) = unsafe { admit_order_one(order, Extent::pointee(out_cursor)) }?;
    let output = slice::aligned(out_cursor).map_err(Status::pointer)?;
    let value = admitted_order.bound.bound();
    // SAFETY: the handle is admitted and the value stays as its init export left it.
    let encoded = unsafe { admission::input(value.encoded()) }?;
    // SAFETY: `aligned` checked the carrier's alignment, which the state's does not exceed, and
    // its extent, which holds the state; the caller guarantees it is writable.
    unsafe {
        OrderValueWalk::write_start(
            output,
            admitted_order.address.as_ptr().cast_const(),
            encoded,
            value.root_type_id(),
        );
    }
    Ok(())
}

/// Admits a versioned-order value cursor and executes `action`.
///
/// # Safety
///
/// `carrier` is aligned for [`VersionedOrderValueCursor`] and readable; `writable` lists every
/// writable buffer.
unsafe fn step_order(
    carrier: NonNull<u8>,
    writable: &[Extent],
    action: StepAction,
) -> Result<bool, Status> {
    let carrier = carrier.cast::<VersionedOrderValueCursor>();
    // SAFETY: the caller guarantees a cursor the init export wrote.
    let (admitted_order, _) = unsafe { admit_walk(carrier, writable) }?;
    // SAFETY: the caller guarantees a live cursor and its unchanged inputs.
    unsafe { admitted_order.step(carrier, action) }
}

/// Admits a versioned-order value cursor and advances a batch into `nodes`.
///
/// # Safety
///
/// As [`step_order`].
unsafe fn step_order_many(
    carrier: NonNull<u8>,
    writable: &[Extent],
    nodes: MutSlice,
) -> Result<(usize, bool), Status> {
    let carrier = carrier.cast::<VersionedOrderValueCursor>();
    // SAFETY: the caller guarantees a cursor the init export wrote.
    let (admitted_order, separated) = unsafe { admit_walk(carrier, writable) }?;
    // SAFETY: `staging` validated alignment and extent; `separated` proves exclusive access.
    let slots = unsafe { UninitCursorNode::slice_from_staging(nodes, separated) }?;
    // SAFETY: the carrier and the outputs are admitted and separated; the order stays.
    unsafe { admitted_order.next_many(carrier, slots) }
}

/// Admits the order the state of a cursor carrier holds with the writable buffers of the call; any
/// other tag is an invalid argument.
///
/// # Safety
///
/// `carrier` is aligned and readable; the order address its state holds is null or addresses an
/// order the init export wrote.
#[inline]
unsafe fn admit_walk(
    carrier: NonNull<VersionedOrderValueCursor>,
    writable: &[Extent],
) -> Result<(AdmittedOrder, Separated), Status> {
    // SAFETY: the carrier is admitted aligned and readable; every field of the state takes every
    // bit pattern, and no other reference to it is live.
    let state = unsafe { carrier.cast::<OrderValueWalk>().as_ref() };
    if state.tag != ORDER_VALUE_TAG {
        return Err(Status::InvalidArgument);
    }
    let order = NonNull::new(state.order().cast_mut()).map(NonNull::cast);
    // SAFETY: the caller guarantees an order the init export wrote, when not null.
    unsafe { admit_order_slices(order, writable, &[]) }
}

/// Admits an order handle with the writable and borrowed buffers of a call: the writable buffers
/// are separated first, then the handle and its proof value, held by the order, are admitted, and
/// then the buffers are separated from the proof value, the handle and the borrowed buffers.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an order the init export wrote.
#[inline]
unsafe fn admit_order<const WRITABLE: usize, const BORROWED: usize>(
    carrier: Option<NonNull<VersionedOrder>>,
    writable: [Extent; WRITABLE],
    borrowed: [Extent; BORROWED],
) -> Result<(AdmittedOrder, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admit_order_slices(carrier, &writable, &borrowed) }
}

/// Locates and validates an order handle and its retained proof value.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses an order the init export wrote.
unsafe fn locate_order(carrier: Option<NonNull<VersionedOrder>>) -> Result<AdmittedOrder, Status> {
    let address = carrier.ok_or(Status::InvalidArgument)?.cast::<u8>();
    if !address.addr().get().is_multiple_of(VERSIONED_ORDER_ALIGNMENT)
        || Range::try_new(address.addr().get(), VERSIONED_ORDER_BYTES).is_err()
    {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: the carrier is aligned and holds the handle's bytes; the caller guarantees they are
    // readable, and every field of the handle takes every bit pattern.
    let handle = unsafe { address.cast::<OrderHandle>().as_ref() };
    if handle.address.addr() != address.addr().get() {
        return Err(Status::InvalidArgument);
    }
    let value = NonNull::new(handle.value().cast_mut()).map(NonNull::cast);
    // SAFETY: the init export stored the address of a proof value handle its init export wrote.
    let bound = unsafe { handle::admit_proof_value(value) }?;
    // SAFETY: the proof value's workspace stays readable.
    let held = unsafe { bound.require_retained() }?;
    Ok(AdmittedOrder { address, bound: held })
}

/// Admits an order handle with one writable extent without staging `[Extent; N]` arrays.
///
/// # Safety
///
/// As [`admit_order`].
// reason: stack-frame barrier keeping 1-output order admission out of `signing_form` and
// `value_cursor_init` on Cortex-M33.
#[inline(never)]
unsafe fn admit_order_one(
    carrier: Option<NonNull<VersionedOrder>>,
    writable: Extent,
) -> Result<(AdmittedOrder, Separated), Status> {
    let check = SingleCheck::new(writable).map_err(Status::ranges)?;
    // SAFETY: the caller's guarantee passes on.
    let admitted_order = unsafe { locate_order(carrier) }?;
    let check = admitted_order.bound.bound().check_single(&check).map_err(Status::ranges)?;
    let separated = check.without(admitted_order.extent()).map_err(Status::ranges)?.finish();
    Ok((admitted_order, separated))
}

/// Admits an order handle with `writable` and `borrowed` slices.
///
/// # Safety
///
/// As [`admit_order`].
// reason: 1 slice implementation replaces const-generic copies on Cortex-M33.
#[inline(never)]
unsafe fn admit_order_slices(
    carrier: Option<NonNull<VersionedOrder>>,
    writable: &[Extent],
    borrowed: &[Extent],
) -> Result<(AdmittedOrder, Separated), Status> {
    let separated = admission::validate_writable(writable)?;
    // SAFETY: the caller's guarantee passes on.
    let admitted_order = unsafe { locate_order(carrier) }?;
    let separated = admitted_order.bound.bound().separate_retained(writable, separated)?;
    let separated = admission::check_one_borrowed(writable, admitted_order.extent(), separated)?;
    if borrowed.is_empty() {
        return Ok((admitted_order, separated));
    }
    let separated = admission::check_borrowed_slices(writable, borrowed, separated)?;
    Ok((admitted_order, separated))
}

/// The status of an order that does not bind.
const fn order_status(failure: OrderError) -> Status {
    match failure {
        OrderError::Schema(schema) => match schema {
            SchemaError::UnknownType => Status::MetadataProofIncomplete,
            SchemaError::Malformed | SchemaError::MetadataMismatch => {
                Status::SubtensorVersionedOrderInvalid
            }
        },
        OrderError::Cursor(cursor_failure) => match cursor_failure {
            CursorError::InvalidCursor => Status::InvalidArgument,
            CursorError::UnknownType => Status::MetadataProofIncomplete,
            CursorError::NestingTooDeep => Status::MetadataNestingTooDeep,
            CursorError::InvalidField | CursorError::Malformed => {
                Status::SubtensorVersionedOrderInvalid
            }
        },
        OrderError::MetadataMismatch | OrderError::Malformed => {
            Status::SubtensorVersionedOrderInvalid
        }
        OrderError::UnsupportedVariant => Status::SubtensorUnsupportedVersionedOrderVariant,
        OrderError::RootNetUidNotAllowed => Status::SubtensorInvalidNetuid,
        OrderError::SignerMismatch => Status::SubtensorVersionedOrderSignerMismatch,
    }
}

/// The status of a payload or message that is not written: a record that does not describe the
/// order is an invalid argument.
const fn payload_status(failure: PayloadError) -> Status {
    match failure {
        PayloadError::InvalidOrder => Status::InvalidArgument,
        PayloadError::OutputTooSmall => Status::OutputTooSmall,
        PayloadError::MetadataMismatch => Status::SubtensorVersionedOrderInvalid,
    }
}

/// The status of a signature that is not encoded.
const fn signature_status(failure: SignatureError) -> Status {
    match failure {
        SignatureError::Payload(payload) => payload_status(payload),
        SignatureError::CryptoMalformed => Status::CryptoMalformed,
        SignatureError::InvalidSignature => Status::CryptoVerificationFailed,
    }
}

#[cfg(test)]
mod tests;

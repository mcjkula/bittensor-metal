//! The init export: a Shield transaction bound to its signing transaction, its outer values and
//! the next key its outer header's state proves.

use core::ptr::NonNull;

use bittensor_crypto::ss58;
use bittensor_metadata::proof::parts::{self, Parts};
use bittensor_metadata::trie::{self, IndexError, ProofIndex};
use bittensor_shield::transaction::{self, AuthorizationMode, BoundsInput, Inner, Outer};

use crate::admission;
use crate::metadata::storage::LentNodes;
use crate::range::{Extent, Range};
use crate::shield::handle::{self, Layout, Record, ShieldHandle};
use crate::shield::{
    ShieldOuterTransactionInput, ShieldTransaction, ShieldTransactionMeasurement, bounds,
};
use crate::slice::{self, MutSlice, Slice, SliceSlice};
use crate::status::Status;
use crate::subtensor::signing_transaction::{self, AdmittedSigning, SigningTransaction};

/// Writable extents admitted during Shield transaction init: workspace, measurement, and handle.
const INIT_WRITABLE: usize = 3;

/// The buffers init writes.
#[derive(Debug, Clone, Copy)]
struct Outputs {
    /// The workspace.
    workspace: MutSlice,
    /// Where the measurement goes.
    out_measurement: Option<NonNull<ShieldTransactionMeasurement>>,
    /// Where the transaction's address goes.
    out_transaction: Option<NonNull<Option<NonNull<ShieldTransaction>>>>,
}

/// The outer values init reads.
#[derive(Debug, Clone, Copy)]
struct Lent<'call> {
    /// The outer extension values.
    extension: &'call [u8],
    /// The outer implicit values.
    implicit: &'call [u8],
    /// The outer header.
    encoded_header: &'call [u8],
    /// The state proof nodes.
    nodes: &'call [Slice],
    /// The outer signer.
    account: [u8; ss58::ACCOUNT_ID_BYTES],
}

/// Selected inner and outer authorization modes for [`init`].
#[derive(Debug, Clone, Copy)]
struct ModeSelection {
    /// Stored inner mode byte recorded in `ShieldHandle`.
    inner_tag: u8,
    /// Stored outer mode byte recorded in `ShieldHandle`.
    outer_tag: u8,
    /// Explicit inner and outer authorization modes when initialized via `_init_for`, or `None`
    /// for classical `_init`.
    explicit: Option<(AuthorizationMode, AuthorizationMode)>,
}

/// Binds a classical Shield transaction in `workspace` and writes its measurement to
/// `out_measurement` and its address to `out_transaction`; with too little workspace, only the
/// measurement is written.
///
/// # Safety
///
/// `inner_transaction`, when not null and aligned, addresses a signing transaction its init
/// export wrote, whose buffers stay; `outer_carrier` and the buffers it describes, when not null,
/// are readable; `workspace`, when its pointer is not null, is writable for its length; the
/// out-parameters, when not null, are valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_init(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    workspace: MutSlice,
    output_measurement: Option<NonNull<ShieldTransactionMeasurement>>,
    output_transaction: Option<NonNull<Option<NonNull<ShieldTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init_classical(
            inner_transaction,
            outer_carrier,
            &Outputs {
                workspace,
                out_measurement: output_measurement,
                out_transaction: output_transaction,
            },
        )
    })
}

/// Binds a Shield transaction for explicit `inner_mode` and `outer_mode`.
///
/// Sizes temporary workspace buffers for the selected `BT_SHIELD_AUTHORIZATION_*` modes without
/// enlarging classical workspaces.
///
/// # Safety
///
/// As [`bt_shield_transaction_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_shield_transaction_init_for(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    inner_mode: u32,
    outer_mode: u32,
    workspace: MutSlice,
    output_measurement: Option<NonNull<ShieldTransactionMeasurement>>,
    output_transaction: Option<NonNull<Option<NonNull<ShieldTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init_for(
            inner_transaction,
            outer_carrier,
            inner_mode,
            outer_mode,
            &Outputs {
                workspace,
                out_measurement: output_measurement,
                out_transaction: output_transaction,
            },
        )
    })
}

/// [`bt_shield_transaction_init`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_init`].
unsafe fn init_classical(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    outputs: &Outputs,
) -> Result<(), Status> {
    let modes = ModeSelection {
        inner_tag: bounds::MODE_CLASSICAL_ANY,
        outer_tag: bounds::MODE_CLASSICAL_ANY,
        explicit: None,
    };
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe { init(inner_transaction, outer_carrier, modes, outputs) }
}

/// [`bt_shield_transaction_init_for`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_init_for`].
unsafe fn init_for(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    inner_mode: u32,
    outer_mode: u32,
    outputs: &Outputs,
) -> Result<(), Status> {
    if !bounds::is_supported_retained_mode(inner_mode)
        || !bounds::is_supported_retained_mode(outer_mode)
    {
        return Err(Status::InvalidArgument);
    }
    let Some(parsed_inner) = bounds::parse_mode(inner_mode) else {
        return Err(Status::InvalidArgument);
    };
    let Some(parsed_outer) = bounds::parse_mode(outer_mode) else {
        return Err(Status::InvalidArgument);
    };
    let inner_tag = u8::try_from(inner_mode).map_err(|_overflow| Status::InvalidArgument)?;
    let outer_tag = u8::try_from(outer_mode).map_err(|_overflow| Status::InvalidArgument)?;
    let modes =
        ModeSelection { inner_tag, outer_tag, explicit: Some((parsed_inner, parsed_outer)) };
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe { init(inner_transaction, outer_carrier, modes, outputs) }
}

/// [`bt_shield_transaction_init`] and [`bt_shield_transaction_init_for`] with `?`.
///
/// # Safety
///
/// As [`bt_shield_transaction_init`].
unsafe fn init(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    modes: ModeSelection,
    outputs: &Outputs,
) -> Result<(), Status> {
    let measurement_out = slice::aligned(outputs.out_measurement).map_err(Status::pointer)?;
    let outer = slice::aligned(outer_carrier).map_err(Status::pointer)?;
    let writable = [
        outputs.workspace.extent(),
        Extent::pointee(Some(measurement_out)),
        Extent::pointee(outputs.out_transaction),
    ];
    let active_writable: &[Extent] =
        if outputs.workspace.len == 0 && outputs.out_transaction.is_none() {
            &writable[1..2]
        } else {
            &writable
        };
    let lent_outer = Extent::pointee(Some(outer));
    // SAFETY: the caller guarantees a signing transaction its init export wrote.
    let (signing, separated) = unsafe {
        signing_transaction::admit_signing_slices(inner_transaction, active_writable, &[])
    }?;
    // SAFETY: `outer` is admitted aligned; `admit_outer` separates `outer`, its borrowed slices,
    // and every state-proof node from `writable` and `signing.workspace()` before reading them.
    let lent = unsafe { admit_outer(outer, lent_outer, &writable, &signing) }?;
    if !signing.is_available() {
        return Err(Status::InvalidArgument);
    }
    if lent.account == signing.account() && modes.inner_tag != modes.outer_tag {
        return Err(Status::InvalidArgument);
    }
    let layout = layout(&signing, &lent, modes)?;
    let measurement = ShieldTransactionMeasurement {
        workspace: layout.workspace,
        final_extrinsic_max: layout.final_extrinsic_max,
    };
    if outputs.workspace.len < layout.workspace {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(measurement_out, measurement) };
        return Err(Status::InsufficientWorkspace);
    }
    if !outputs
        .workspace
        .ptr
        .addr()
        .is_multiple_of(crate::shield::SHIELD_TRANSACTION_WORKSPACE_ALIGNMENT)
    {
        return Err(Status::MisalignedBuffer);
    }
    let transaction_out = admission::admitted(outputs.out_transaction)?;
    // SAFETY: the workspace is separated from every other buffer of the call, aligned and holds
    // `layout.workspace` bytes.
    let used = unsafe { admission::output_zeroed(outputs.workspace, layout.workspace, separated) }?;
    // SAFETY: the signing transaction and its proof transaction stay as init left them.
    unsafe { bind(&signing, &lent, &layout, modes, used) }?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(measurement_out, measurement) };
    let handle = NonNull::new(outputs.workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(transaction_out, handle) };
    Ok(())
}

/// Maximum number of mutated ranges checked against outer inputs during Shield init:
/// measurement, signing workspace, optional Shield workspace, and optional handle output.
const MAX_MUTATED_RANGES: usize = 4;

/// Checks whether `range` overlaps any range in `active`.
fn overlaps_any_active(range: Range, active: &[Range]) -> bool {
    for &target in active {
        if range.overlaps_nonempty(target) {
            return true;
        }
    }
    false
}

/// Checks `borrowed_fields` and every state-proof node against `active`, then reads the lent
/// outer values.
///
/// # Safety
///
/// `carrier` was read from an admitted aligned pointer separated from all mutated buffers, and the
/// caller guarantees its lent slices and state-proof node descriptors are readable.
unsafe fn check_outer_fields<'call>(
    carrier: &ShieldOuterTransactionInput,
    borrowed_fields: &[Extent],
    active: &[Range],
) -> Result<Lent<'call>, Status> {
    for &extent in borrowed_fields {
        if let Some(range) = extent.range().map_err(Status::extent)?
            && overlaps_any_active(range, active)
        {
            return Err(Status::OverlappingRanges);
        }
    }
    // SAFETY: `borrowed_fields` validated `extension`, `implicit`, `encoded_header`, and
    // `state_proof_nodes`; the caller guarantees the outer values are readable.
    let lent = unsafe { lent_of(carrier) }?;
    for node in lent.nodes {
        if let Some(range) = node.extent().range().map_err(Status::extent)?
            && overlaps_any_active(range, active)
        {
            return Err(Status::OverlappingRanges);
        }
    }
    Ok(lent)
}

/// Separates `outer`, its borrowed slices, and every state-proof node from all mutated extents,
/// then reads the lent outer values.
///
/// # Safety
///
/// `outer` is admitted aligned; the caller guarantees `outer` and its lent slices are readable.
unsafe fn admit_outer<'call>(
    outer: NonNull<ShieldOuterTransactionInput>,
    lent_outer: Extent,
    writable: &[Extent; INIT_WRITABLE],
    signing: &AdmittedSigning,
) -> Result<Lent<'call>, Status> {
    let Some(measurement) = Range::of_validated(writable[1]) else {
        return Err(Status::InvalidArgument);
    };
    let Some(signing_range) = Range::of_validated(signing.workspace()) else {
        return Err(Status::InvalidArgument);
    };
    let mut active = [measurement; MAX_MUTATED_RANGES];
    active[1] = signing_range;
    let mut active_len: usize = 2;
    for optional in [writable[0], writable[2]] {
        if let Some(range) = Range::of_validated(optional) {
            if let Some(slot) = active.get_mut(active_len) {
                *slot = range;
            }
            active_len = active_len.saturating_add(1);
        }
    }
    let active_ranges = active.get(..active_len).unwrap_or(&active);
    if let Some(outer_range) = lent_outer.range().map_err(Status::extent)?
        && overlaps_any_active(outer_range, active_ranges)
    {
        return Err(Status::OverlappingRanges);
    }
    // SAFETY: the pointer is admitted aligned, separated from every mutated buffer, and readable;
    // the carrier takes every bit pattern.
    let carrier = unsafe { outer.read() };
    let borrowed_fields = [
        carrier.extension.extent(),
        carrier.implicit.extent(),
        carrier.encoded_header.extent(),
        carrier.state_proof_nodes.extent(),
    ];
    // SAFETY: `carrier` was separated from all mutated buffers above and its slices stay readable.
    unsafe { check_outer_fields(&carrier, &borrowed_fields, active_ranges) }
}

/// Converts a `Slice` whose pointer, address range and `isize::MAX` bound were already validated.
///
/// # Safety
///
/// When `value.len != 0`, `value.ptr` is non-null, `value.ptr + value.len` does not overflow,
/// `value.len <= isize::MAX`, and the bytes stay readable and unchanged for `'call`.
#[inline]
unsafe fn validated_slice<'call>(value: Slice) -> &'call [u8] {
    if value.len == 0 {
        &[]
    } else {
        // SAFETY: the caller upholds all `slice::from_raw_parts` preconditions.
        unsafe { core::slice::from_raw_parts(value.ptr, value.len) }
    }
}

/// Converts a `SliceSlice` whose extent was already validated after checking element alignment.
///
/// # Safety
///
/// When `nodes.len != 0`, `nodes.ptr` is non-null, `nodes.len * size_of::<Slice>() <= isize::MAX`,
/// the range does not wrap, and the descriptors stay readable for `'call`.
#[inline]
unsafe fn validated_nodes<'call>(nodes: SliceSlice) -> Result<&'call [Slice], Status> {
    if nodes.len == 0 {
        return Ok(&[]);
    }
    if !nodes.ptr.is_aligned() {
        return Err(Status::MisalignedBuffer);
    }
    // SAFETY: `nodes.extent().range()` already verified non-null, `<= isize::MAX` bytes, and
    // non-wrapping bounds; alignment is verified above and the caller guarantees readability.
    Ok(unsafe { core::slice::from_raw_parts(nodes.ptr, nodes.len) })
}

/// Reads the outer values a carrier lends after their extents were validated.
///
/// # Safety
///
/// The caller guarantees the values and the node slices are readable, and `extension`, `implicit`,
/// `encoded_header`, and `state_proof_nodes` have already passed `Extent::range()`.
#[inline]
unsafe fn lent_of<'call>(carrier: &ShieldOuterTransactionInput) -> Result<Lent<'call>, Status> {
    // SAFETY: the caller's guarantee passes on.
    let extension = unsafe { validated_slice(carrier.extension) };
    // SAFETY: as above.
    let implicit = unsafe { validated_slice(carrier.implicit) };
    // SAFETY: as above.
    let encoded_header = unsafe { validated_slice(carrier.encoded_header) };
    // SAFETY: as above.
    let nodes = unsafe { validated_nodes(carrier.state_proof_nodes) }?;
    Ok(Lent { extension, implicit, encoded_header, nodes, account: carrier.account.bytes })
}

/// Measures a Shield transaction's workspace.
fn layout(
    signing: &AdmittedSigning,
    lent: &Lent<'_>,
    modes: ModeSelection,
) -> Result<Layout, Status> {
    let extension_count =
        usize::try_from(signing.extension_count()).map_err(|_widened| Status::InvalidArgument)?;
    let parts = extension_count
        .checked_mul(parts::EXTENSION_BOUNDS_BYTES)
        .ok_or(Status::InvalidArgument)?;
    let proof_index = trie::index_workspace_len(lent.nodes.len()).ok_or(Status::InvalidArgument)?;
    let bounds = match modes.explicit {
        Some((inner_mode, outer_mode)) => transaction::bounds_for(&BoundsInput {
            inner_mode,
            inner_extension_len: signing.extension().len,
            inner_call_len: signing.call().len,
            outer_mode,
            outer_extension_len: lent.extension.len(),
        }),
        None => {
            transaction::bounds(signing.extension().len, signing.call().len, lent.extension.len())
        }
    }
    .map_err(|_overflowed| Status::InvalidArgument)?;
    let temporary_offset = handle::TRANSACTION_END
        .checked_add(parts)
        .and_then(|end| end.checked_next_multiple_of(trie::INDEX_ALIGNMENT))
        .ok_or(Status::InvalidArgument)?;
    let post_outer_min = lent
        .extension
        .len()
        .checked_add(handle::inner_authority_bytes(modes.inner_tag))
        .ok_or(Status::InvalidArgument)?;
    let transition = bounds
        .inner_extrinsic
        .max(post_outer_min)
        .checked_add(bounds.outer_call)
        .ok_or(Status::InvalidArgument)?;
    let workspace =
        temporary_offset.checked_add(proof_index.max(transition)).ok_or(Status::InvalidArgument)?;
    Ok(Layout {
        parts,
        temporary_offset,
        proof_index,
        outer_call: bounds.outer_call,
        inner_extrinsic: bounds.inner_extrinsic,
        extension_staging: lent.extension.len(),
        workspace,
        final_extrinsic_max: bounds.final_extrinsic,
    })
}

/// Binds the transaction in `used`, the workspace of the layout's length, writes its handle and
/// holds the signing transaction.
///
/// # Safety
///
/// The signing transaction and its proof transaction stay as init left them, and `used` is
/// aligned and separated from every borrowed buffer of the call.
// reason: keeps the 152-byte `Transaction` and binding frame out of `init`'s admission and
// early-rejection stack on Cortex-M33 (PR2/PR3).
#[inline(never)]
unsafe fn bind(
    signing: &AdmittedSigning,
    lent: &Lent<'_>,
    layout: &Layout,
    modes: ModeSelection,
    output: &mut [u8],
) -> Result<(), Status> {
    // SAFETY: the caller guarantees the signing transaction and proof transaction stay intact.
    let proven = unsafe { signing.transaction() }?;
    let (head, rest) =
        output.split_at_mut_checked(handle::TRANSACTION_END).ok_or(Status::InvalidArgument)?;
    let gap = layout.temporary_offset.saturating_sub(handle::TRANSACTION_END);
    let (bounds_bytes, temporary) =
        rest.split_at_mut_checked(gap).ok_or(Status::InvalidArgument)?;
    let index_bytes = temporary.get_mut(..layout.proof_index).ok_or(Status::InvalidArgument)?;
    let nodes = LentNodes::new(lent.nodes);
    let index = ProofIndex::try_new(&nodes, index_bytes).map_err(index_status)?;
    let bounds_bytes = bounds_bytes.get_mut(..layout.parts).ok_or(Status::InvalidArgument)?;
    let (bounds, _) = bounds_bytes.as_chunks_mut::<{ parts::EXTENSION_BOUNDS_BYTES }>();
    let outer_parts: Parts<'_> = proven
        .parts()
        .with_extensions(lent.extension, lent.implicit, bounds)
        .map_err(signing_transaction::status::proof)?;
    let account = signing.account();
    let inner = Inner { parts: proven.parts(), mortal: signing.mortal_header(), account: &account };
    let outer =
        Outer { parts: &outer_parts, encoded_header: lent.encoded_header, account: &lent.account };
    let binding = transaction::bind(&inner, &outer, &index).map_err(handle::bind_status)?;
    if (bounds::is_mldsa65_stored_mode(modes.inner_tag)
        || bounds::is_mldsa65_stored_mode(modes.outer_tag))
        && bittensor_subtensor::signing_transaction::raw_address_tag_of(&proven)
            .map_err(signing_transaction::status::prepare)?
            .is_none()
    {
        return Err(Status::RuntimeMetadataMismatch);
    }
    let address = NonNull::from(head).cast::<u8>();
    let record = Record {
        layout: *layout,
        signing: signing.address(),
        extension: lent.extension,
        implicit: lent.implicit,
        encoded_header: lent.encoded_header,
        header: binding.header,
        account: lent.account,
        next_key: binding.next_key,
        next_key_expires_at: binding.next_key_expires_at,
        call: binding.call,
        inner_mode: modes.inner_tag,
        outer_mode: modes.outer_tag,
    };
    // SAFETY: `head` is the workspace's first `TRANSACTION_END` bytes, aligned for the handle
    // and disjoint from `rest` and `lent.nodes`.
    unsafe { ShieldHandle::write_at(address.as_ptr(), &record) };
    // SAFETY: the signing transaction's workspace is writable, as its init export required, and
    // separated from every buffer of the call.
    unsafe { signing.hold() };
    Ok(())
}

/// The status of a state proof that cannot be indexed.
const fn index_status(failure: IndexError) -> Status {
    match failure {
        IndexError::Overflow | IndexError::InsufficientWorkspace => Status::InvalidArgument,
        IndexError::InvalidProofNodeLengths => Status::MetadataMalformed,
    }
}

#[cfg(test)]
pub(crate) mod tests;

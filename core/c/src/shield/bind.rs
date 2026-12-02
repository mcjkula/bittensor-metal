//! The init export: a Shield transaction bound to its signing transaction, its outer values and
//! the next key its outer header's state proves.

use core::ptr::NonNull;

use crypto::ss58;
use metadata::proof::parts::{self, Parts};
use metadata::trie::{self, IndexError, ProofIndex};
use shield::kem;
use shield::transaction::{self, Inner, Outer};

use crate::admission;
use crate::metadata::storage::{self, LentNodes};
use crate::range::{Extent, Separated};
use crate::shield::handle::{self, Layout, Record, ShieldHandle};
use crate::shield::{ShieldOuterTransactionInput, ShieldTransaction, ShieldTransactionMeasurement};
use crate::slice::{self, MutSlice, Scratch, Slice};
use crate::status::Status;
use crate::subtensor::signing_transaction::{self, AdmittedSigning, SigningTransaction};

/// The buffers init writes.
#[derive(Debug, Clone, Copy)]
struct Outputs {
    /// The scratch the next key is checked in.
    scratch: Scratch,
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

/// Binds a Shield transaction in `workspace` and writes its measurement to `out_measurement` and
/// its address to `out_transaction`; with too little workspace, only the measurement is
/// written.
///
/// # Safety
///
/// `inner_transaction`, when not null and aligned, addresses a signing transaction its init
/// export wrote, whose buffers stay; `outer_carrier` and the buffers it describes, when not null,
/// are readable; the scratch and the workspace, when their pointers are not null, are writable
/// for their lengths; the out-parameters, when not null, are valid for writes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_shield_transaction_init(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    scratch: Scratch,
    workspace: MutSlice,
    output_measurement: Option<NonNull<ShieldTransactionMeasurement>>,
    output_transaction: Option<NonNull<Option<NonNull<ShieldTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init(
            inner_transaction,
            outer_carrier,
            &Outputs {
                scratch,
                workspace,
                out_measurement: output_measurement,
                out_transaction: output_transaction,
            },
        )
    })
}

/// [`bittensor_metal_shield_transaction_init`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_shield_transaction_init`].
unsafe fn init(
    inner_transaction: Option<NonNull<SigningTransaction>>,
    outer_carrier: Option<NonNull<ShieldOuterTransactionInput>>,
    outputs: &Outputs,
) -> Result<(), Status> {
    let measurement_out = slice::aligned(outputs.out_measurement).map_err(Status::pointer)?;
    let outer = slice::aligned(outer_carrier).map_err(Status::pointer)?;
    let writable = [
        outputs.workspace.extent(),
        Extent::pointee(outputs.out_measurement),
        Extent::pointee(outputs.out_transaction),
    ];
    let lent_outer = Extent::pointee(Some(outer));
    // SAFETY: the caller guarantees a signing transaction its init export wrote.
    let (signing, separated) =
        unsafe { signing_transaction::admit_signing(inner_transaction, writable, [lent_outer]) }?;
    // SAFETY: the pointer is admitted aligned, and the caller guarantees the read; the carrier
    // takes every bit pattern.
    let carrier = unsafe { outer.read() };
    // SAFETY: the caller guarantees the outer values are readable.
    let lent = unsafe { lent_of(&carrier) }?;
    let borrowed = [
        lent_outer,
        carrier.extension.extent(),
        carrier.implicit.extent(),
        carrier.encoded_header.extent(),
        carrier.state_proof_nodes.extent(),
    ];
    let separated = admission::check_borrowed_slices(&writable, &borrowed[1..], separated)?;
    for node in lent.nodes {
        let _: Separated = admission::check_one_borrowed(&writable, node.extent(), separated)?;
    }
    if !signing.is_available() {
        return Err(Status::InvalidArgument);
    }
    let layout = layout(&signing, &lent)?;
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
    let mut working = crate::shield::admit_kem_scratch(outputs.scratch)?;
    let scratch_writable = [
        outputs.scratch.extent(),
        outputs.workspace.extent(),
        Extent::pointee(outputs.out_measurement),
        Extent::pointee(outputs.out_transaction),
    ];
    // SAFETY: the signing transaction's workspace stays readable.
    let _: Separated = unsafe { signing.separate_from(scratch_writable) }?;
    let scratch_separated = admission::separate(scratch_writable, borrowed)?;
    for node in lent.nodes {
        let _: Separated =
            admission::check_one_borrowed(&scratch_writable, node.extent(), scratch_separated)?;
    }
    // SAFETY: the workspace is separated from every other buffer of the call, aligned and holds
    // `layout.workspace` bytes.
    let used = unsafe { admission::output_zeroed(outputs.workspace, layout.workspace, separated) }?;
    // SAFETY: the ML-KEM scratch is admitted at its alignment and separated from every other
    // buffer; zeroing initializes only `kem::Scratch`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: the ML-KEM scratch is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: the signing transaction and its proof transaction stay as init left them.
    unsafe { bind(&signing, &lent, &layout, working, used) }?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(measurement_out, measurement) };
    let handle = NonNull::new(outputs.workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(transaction_out, handle) };
    Ok(())
}

/// Reads the outer values a carrier lends; every failure is an invalid argument.
///
/// # Safety
///
/// The caller guarantees the values and the node slices are readable.
unsafe fn lent_of<'call>(carrier: &ShieldOuterTransactionInput) -> Result<Lent<'call>, Status> {
    // SAFETY: the caller's guarantee passes on.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let implicit = unsafe { admission::input(carrier.implicit) }?;
    // SAFETY: as above.
    let encoded_header = unsafe { admission::input(carrier.encoded_header) }?;
    // SAFETY: as above.
    let nodes = unsafe { storage::slices_of(carrier.state_proof_nodes) }?;
    Ok(Lent { extension, implicit, encoded_header, nodes, account: carrier.account.bytes })
}

/// Measures a Shield transaction's workspace.
fn layout(signing: &AdmittedSigning, lent: &Lent<'_>) -> Result<Layout, Status> {
    let extension_count =
        usize::try_from(signing.extension_count()).map_err(|_widened| Status::InvalidArgument)?;
    let parts = extension_count
        .checked_mul(parts::EXTENSION_BOUNDS_BYTES)
        .ok_or(Status::InvalidArgument)?;
    let proof_index = trie::index_workspace_len(lent.nodes.len()).ok_or(Status::InvalidArgument)?;
    let bounds =
        transaction::bounds(signing.extension().len, signing.call().len, lent.extension.len())
            .map_err(|_overflowed| Status::InvalidArgument)?;
    let temporary_offset = handle::TRANSACTION_END
        .checked_add(parts)
        .and_then(|end| end.checked_next_multiple_of(trie::INDEX_ALIGNMENT))
        .ok_or(Status::InvalidArgument)?;
    let transition = bounds
        .inner_extrinsic
        .max(lent.extension.len())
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
    scratch: &mut kem::Scratch,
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
    let binding =
        transaction::bind(&inner, &outer, &index, scratch).map_err(handle::bind_status)?;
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

//! The exports that open a metadata, a proof transaction or a proof value into a caller
//! workspace, their workspace alignments, and the configuration each handle reports.

use core::ptr::NonNull;

use metadata::decode::header::HeaderError;
use metadata::decode::opened::Opened;
use metadata::decode::{OpenError, open};
use metadata::proof::parts::Parts;
use metadata::proof::transaction::{Transaction, TransactionValues};
use metadata::proof::verify::{self, Measurement};
use metadata::proof::{ProofError, value};
use metadata::registry::TypeId;

use crate::admission;
use crate::metadata::handle::{
    self, Metadata, MetadataHandle, ProofTransaction, ProofTransactionHandle, ProofValueCursor,
    ProofValueHandle,
};
use crate::metadata::{proof_transaction, proof_value};
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Bytes of a metadata digest.
pub(crate) const DIGEST_BYTES: usize = 32;

/// Values a proof transaction borrows: the proof, the call, and the extension and implicit
/// values.
const TRANSACTION_VALUES: usize = 4;

/// Values a proof value borrows: the envelope and the value's encoding.
const PROOF_VALUE_VALUES: usize = 2;

/// Returns the alignment a metadata workspace needs.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_metadata_workspace_align() -> usize {
    handle::WORKSPACE_ALIGNMENT
}

/// Returns the alignment a proof transaction workspace needs.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_metadata_proof_transaction_workspace_align() -> usize {
    handle::WORKSPACE_ALIGNMENT
}

/// Returns the alignment a proof value workspace needs.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_metadata_proof_value_workspace_align() -> usize {
    handle::WORKSPACE_ALIGNMENT
}

/// Opens `metadata_bytes` into `workspace` and writes the handle to `out_metadata`.
///
/// `out_required` receives the workspace size once the metadata is counted, on failure as well.
///
/// # Safety
///
/// `metadata_bytes` and `workspace` describe caller memory, readable and writable; the
/// out-parameters, when not null, are valid for a write. The metadata bytes and the workspace
/// stay unchanged while the handle is used.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_init(
    metadata_bytes: Slice,
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_metadata: Option<NonNull<Option<NonNull<Metadata>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init_metadata(metadata_bytes, workspace, out_required, out_metadata)
    })
}

/// Verifies `proof` with the `call`, `extension` and `implicit` values it covers into
/// `workspace`, and writes the handle to `out_transaction`.
///
/// # Safety
///
/// The slices describe caller memory, readable and, for `workspace`, writable; the
/// out-parameters, when not null, are valid for a write. Every buffer stays unchanged while the
/// handle is used.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_init(
    proof: Slice,
    call: Slice,
    extension: Slice,
    implicit: Slice,
    workspace: MutSlice,
    output_required: Option<NonNull<usize>>,
    output_transaction: Option<NonNull<Option<NonNull<ProofTransaction>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init_transaction(
            &[proof, call, extension, implicit],
            workspace,
            output_required,
            output_transaction,
        )
    })
}

/// Verifies the proof of `envelope` with the `encoded_value` it covers into `workspace`, and
/// writes the handle to `out_value`.
///
/// # Safety
///
/// The slices describe caller memory, readable and, for `workspace`, writable; the
/// out-parameters, when not null, are valid for a write. Every buffer stays unchanged while the
/// handle is used.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_init(
    envelope: Slice,
    encoded_value: Slice,
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_value: Option<NonNull<Option<NonNull<ProofValueCursor>>>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        init_value(&[envelope, encoded_value], workspace, out_required, out_value)
    })
}

/// Writes the SS58 address prefix of `metadata` to `out_prefix`.
///
/// # Safety
///
/// `metadata`, when not null, is a handle `bittensor_metal_metadata_init` wrote; `out_prefix`,
/// when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_ss58_prefix(
    metadata: Option<NonNull<Metadata>>,
    output_prefix: Option<NonNull<u16>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { report(metadata, output_prefix, ss58_prefix) })
}

/// Writes the runtime version of `metadata` to `output_version`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_ss58_prefix`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_spec_version(
    metadata: Option<NonNull<Metadata>>,
    output_version: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { report(metadata, output_version, spec_version) })
}

/// Writes the transaction format version of `metadata` to `output_version`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_ss58_prefix`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_transaction_version(
    metadata: Option<NonNull<Metadata>>,
    output_version: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { report(metadata, output_version, transaction_version) })
}

/// Writes the metadata digest the proof of `transaction` rebuilds to `out_digest`.
///
/// # Safety
///
/// `transaction`, when not null, is a handle `bittensor_metal_metadata_proof_transaction_init`
/// wrote; `out_digest`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_digest(
    transaction: Option<NonNull<ProofTransaction>>,
    out_digest: Option<NonNull<[u8; DIGEST_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { transaction_digest(transaction, out_digest) })
}

/// Writes the metadata digest the proof of `value` rebuilds to `out_digest`.
///
/// # Safety
///
/// `value`, when not null, is a handle `bittensor_metal_metadata_proof_value_init` wrote;
/// `out_digest`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_value_digest(
    value: Option<NonNull<ProofValueCursor>>,
    out_digest: Option<NonNull<[u8; DIGEST_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value_digest(value, out_digest) })
}

/// Opens metadata into a caller workspace.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_init`].
unsafe fn init_metadata(
    metadata_bytes: Slice,
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_metadata: Option<NonNull<Option<NonNull<Metadata>>>>,
) -> Result<(), Status> {
    let writable =
        [workspace.extent(), Extent::pointee(out_required), Extent::pointee(out_metadata)];
    let separated = admission::separate(writable, [metadata_bytes.extent()])?;
    let required = admission::admitted(out_required)?;
    // SAFETY: the caller guarantees the metadata bytes are readable for the call.
    let bytes = unsafe { admission::input(metadata_bytes) }?;
    let aligned = workspace.ptr.addr().is_multiple_of(handle::WORKSPACE_ALIGNMENT);
    let holds_handle = out_metadata.is_some() && aligned;
    let tables = match workspace.len.checked_sub(handle::METADATA_HANDLE_BYTES) {
        Some(tables_len) if holds_handle => {
            let tail = MutSlice {
                ptr: workspace.ptr.wrapping_add(handle::METADATA_HANDLE_BYTES),
                len: tables_len,
            };
            // SAFETY: `workspace` is separated and holds `METADATA_HANDLE_BYTES + tables_len`
            // bytes; zeroing only the tables region leaves the handle prefix untouched on failure.
            unsafe { admission::output_zeroed(tail, tables_len, separated) }?
        }
        Some(_) | None => &mut [][..],
    };
    let mut counted = usize::MAX;
    let opened = open::Metadata::open(bytes, tables, &mut counted);
    let total = handle::METADATA_HANDLE_BYTES.checked_add(counted);
    let opened = match opened {
        Ok(opened) => opened.map(|metadata| metadata.opened()),
        Err(failure) => {
            if counted != usize::MAX {
                // SAFETY: the out-parameter is admitted and separated from every buffer.
                unsafe { admission::put(required, total.ok_or(Status::MetadataMalformed)?) };
            }
            return Err(init_status(failure));
        }
    };
    let total = total.ok_or(Status::MetadataMalformed)?;
    if workspace.len < total {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(required, total) };
        return Err(Status::InsufficientWorkspace);
    }
    if !aligned {
        // SAFETY: as above.
        unsafe { admission::put(required, total) };
        return Err(Status::MisalignedBuffer);
    }
    let out_metadata = admission::admitted(out_metadata)?;
    let opened = opened.ok_or(Status::InsufficientWorkspace)?;
    let table_bytes = opened.table_bytes().map_err(|_malformed| Status::MetadataMalformed)?;
    let address = workspace.ptr;
    // SAFETY: `workspace` is separated, aligned, and holds `total >= METADATA_HANDLE_BYTES` bytes.
    unsafe { address.write_bytes(0, handle::METADATA_HANDLE_BYTES) };
    let state = MetadataHandle::new(address.cast_const(), table_bytes, bytes, &opened);
    // SAFETY: the head holds `METADATA_HANDLE_BYTES` bytes of the admitted workspace, aligned
    // for the handle, which fits them.
    unsafe { address.cast::<MetadataHandle>().write_unaligned(state) };
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(required, total) };
    let handle = NonNull::new(workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(out_metadata, handle) };
    Ok(())
}

/// Admits a proof transaction's slices out of line so `[Extent; 3]` and `[Extent; 4]` stay off
/// `init_transaction`'s stack frame during verification.
// reason: keeps 56 bytes of admission arrays out of `init_transaction` on Cortex-M33 (PR2).
#[inline(never)]
fn separate_transaction_init(
    slices: &[Slice; TRANSACTION_VALUES],
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_transaction: Option<NonNull<Option<NonNull<ProofTransaction>>>>,
) -> Result<Separated, Status> {
    let &[proof, call, extension, implicit] = slices;
    let writable =
        [workspace.extent(), Extent::pointee(out_required), Extent::pointee(out_transaction)];
    let borrowed = [proof.extent(), call.extent(), extension.extent(), implicit.extent()];
    admission::separate(writable, borrowed)
}

/// Verifies a proof transaction into a caller workspace.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_init`].
unsafe fn init_transaction(
    slices: &[Slice; TRANSACTION_VALUES],
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_transaction: Option<NonNull<Option<NonNull<ProofTransaction>>>>,
) -> Result<(), Status> {
    let separated = separate_transaction_init(slices, workspace, out_required, out_transaction)?;
    let &[proof, call, extension, implicit] = slices;
    // SAFETY: the caller guarantees each value is readable for the call.
    let proof = unsafe { admission::input(proof) }?;
    // SAFETY: as for the proof.
    let call = unsafe { admission::input(call) }?;
    // SAFETY: as for the proof.
    let extension = unsafe { admission::input(extension) }?;
    // SAFETY: as for the proof.
    let implicit = unsafe { admission::input(implicit) }?;
    let required = admission::admitted(out_required)?;
    let mut measurement = Measurement::EMPTY;
    let _: usize = verify::measure_into(proof, &mut measurement).map_err(proof_status)?;
    let parts = Parts::measured_workspace_len(&measurement).map_err(proof_status)?;
    let total = handle::PROOF_TRANSACTION_HANDLE_BYTES
        .saturating_add(handle::OWNER_BYTES)
        .checked_add(parts)
        .ok_or(Status::InvalidArgument)?;
    if workspace.len < total {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(required, total) };
        return Err(Status::InsufficientWorkspace);
    }
    if !workspace.ptr.addr().is_multiple_of(handle::WORKSPACE_ALIGNMENT) {
        return Err(Status::MisalignedBuffer);
    }
    let out_transaction = admission::admitted(out_transaction)?;
    // SAFETY: the caller guarantees the workspace is writable and lent for the call, and holds
    // `total` aligned bytes.
    let used = unsafe { admission::output_zeroed(workspace, total, separated) }?;
    let (head, after) = proof_workspace(used, handle::PROOF_TRANSACTION_HANDLE_BYTES)?;
    let (owner, rest) = after.split_first_mut().ok_or(Status::InsufficientWorkspace)?;
    let values = TransactionValues { proof, call, extension, implicit };
    // SAFETY: `head` holds `PROOF_TRANSACTION_HANDLE_BYTES` bytes of the admitted workspace,
    // aligned for the handle; `owner` and `rest` follow it inside `used`.
    unsafe { verify_and_write_transaction(&values, &measurement, total, head, owner, rest) }?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(required, total) };
    let handle = NonNull::new(workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(out_transaction, handle) };
    Ok(())
}

/// Verifies a measured proof transaction directly into `head`'s [`Verified`] slot and writes its
/// header fields out of line.
///
/// # Safety
///
/// `head` holds `PROOF_TRANSACTION_HANDLE_BYTES` aligned writable bytes of the caller workspace.
// reason: writes Verified directly into `head` without a 104-byte stack slot on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn verify_and_write_transaction<'measured>(
    values: &TransactionValues<'measured>,
    measurement: &Measurement<'measured>,
    total: usize,
    head: &mut [u8],
    owner: &mut u8,
    rest: &'measured mut [u8],
) -> Result<(), Status> {
    // SAFETY: `head` is aligned to `WORKSPACE_ALIGNMENT` and holds `PROOF_TRANSACTION_HANDLE_BYTES`.
    let verified = unsafe { ProofTransactionHandle::verified_slot_mut(head) };
    Transaction::verify_measured_into(values, measurement, rest, verified).map_err(proof_status)?;
    *owner = handle::AVAILABLE;
    let destination = head.as_mut_ptr();
    // SAFETY: the caller guarantees `head` is aligned and holds the handle.
    unsafe { ProofTransactionHandle::write_header_at(destination, total, values) };
    Ok(())
}

/// Admits a proof value's slices out of line so `[Extent; 3]` and `[Extent; 2]` stay off
/// `init_value`'s stack frame during verification.
// reason: keeps 40 bytes of admission arrays out of `init_value` on Cortex-M33 (PR2).
#[inline(never)]
fn separate_value_init(
    slices: &[Slice; PROOF_VALUE_VALUES],
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_value: Option<NonNull<Option<NonNull<ProofValueCursor>>>>,
) -> Result<Separated, Status> {
    let &[envelope, encoded] = slices;
    let writable = [workspace.extent(), Extent::pointee(out_required), Extent::pointee(out_value)];
    admission::separate(writable, [envelope.extent(), encoded.extent()])
}

/// Verifies a proof value into a caller workspace.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_init`].
unsafe fn init_value(
    slices: &[Slice; PROOF_VALUE_VALUES],
    workspace: MutSlice,
    out_required: Option<NonNull<usize>>,
    out_value: Option<NonNull<Option<NonNull<ProofValueCursor>>>>,
) -> Result<(), Status> {
    let separated = separate_value_init(slices, workspace, out_required, out_value)?;
    let &[envelope, encoded] = slices;
    // SAFETY: the caller guarantees the envelope is readable for the call.
    let envelope = unsafe { admission::input(envelope) }?;
    // SAFETY: as for the envelope.
    let encoded = unsafe { admission::input(encoded) }?;
    let required = admission::admitted(out_required)?;
    let decoded = value::decode_envelope(envelope).map_err(proof_status)?;
    let mut measurement = Measurement::EMPTY;
    let scratch_size =
        verify::measure_into(decoded.proof, &mut measurement).map_err(proof_status)?;
    let total = handle::PROOF_VALUE_HANDLE_BYTES
        .saturating_add(handle::OWNER_BYTES)
        .checked_add(scratch_size)
        .ok_or(Status::MetadataMalformed)?;
    if workspace.len < total {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(required, total) };
        return Err(Status::InsufficientWorkspace);
    }
    if !workspace.ptr.addr().is_multiple_of(handle::WORKSPACE_ALIGNMENT) {
        return Err(Status::MisalignedBuffer);
    }
    if total < handle::PROOF_VALUE_HANDLE_BYTES.saturating_add(handle::OWNER_BYTES) {
        return Err(Status::InsufficientWorkspace);
    }
    let out_value = admission::admitted(out_value)?;
    // SAFETY: the caller guarantees the workspace is writable and lent for the call, and holds
    // `total` aligned bytes.
    let used = unsafe { admission::output_zeroed(workspace, total, separated) }?;
    // SAFETY: `used` starts aligned for `ProofValueHandle` and holds the handle, owner and scratch.
    unsafe { verify_and_write_value(envelope, encoded, &decoded, &measurement, used) }?;
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { admission::put(required, total) };
    let handle = NonNull::new(workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(out_value, handle) };
    Ok(())
}

/// Verifies a measured proof value directly into `head`'s [`Verified`] slot and writes its header
/// fields out of line.
///
/// # Safety
///
/// `used` starts aligned for `ProofValueHandle` and holds the handle, owner byte and scratch.
// reason: writes Verified directly into `head` without a 104-byte stack slot on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn verify_and_write_value<'measured>(
    envelope: &[u8],
    encoded: &[u8],
    decoded: &value::Envelope<'measured>,
    measurement: &Measurement<'measured>,
    used: &'measured mut [u8],
) -> Result<(), Status> {
    let total = used.len();
    let (head, after) = proof_workspace(used, handle::PROOF_VALUE_HANDLE_BYTES)?;
    let (owner, rest) = after.split_first_mut().ok_or(Status::InsufficientWorkspace)?;
    let proof_offset = u32::try_from(envelope.len().saturating_sub(decoded.proof.len()))
        .map_err(|_overflow| Status::MetadataMalformed)?;
    // SAFETY: `proof_workspace` verified alignment and length for `ProofValueHandle`.
    let verified = unsafe { ProofValueHandle::verified_slot_mut(head) };
    let root = value::verify_measured_into(
        decoded.proof,
        decoded.root_per_id,
        measurement,
        encoded,
        rest,
        verified,
    )
    .map_err(proof_status)?;
    *owner = handle::AVAILABLE;
    let destination = head.as_mut_ptr();
    // SAFETY: `proof_workspace` verified alignment and length for `ProofValueHandle`.
    unsafe {
        ProofValueHandle::write_header_at(
            destination,
            total,
            envelope,
            proof_offset,
            encoded,
            root,
        );
    }
    Ok(())
}

/// Verifies a previously measured proof value into `used`, writing the handle, owner byte and
/// scratch in place without staging `ProofValueCursor` or `VerifiedView`, and returns its root
/// type and metadata digest.
///
/// # Errors
///
/// The errors of [`value::verify_measured_into`]; [`ProofError::ScratchTooSmall`] when `used`
/// does not hold the handle and the owner byte.
// reason: stack-frame barrier avoiding `ProofValueCursor::open_measured` and `VerifiedView`
// linkage in `module/subtensor` and keeping its frame out of `bind_preimages` on Cortex-M33.
#[inline(never)]
pub(crate) fn write_value_measured<'used>(
    used: &'used mut [u8],
    envelope: &'used [u8],
    proof_offset: u32,
    root_per_id: u32,
    measurement: &Measurement<'used>,
    encoded: &'used [u8],
) -> Result<(TypeId, [u8; DIGEST_BYTES]), ProofError> {
    let total = used.len();
    if !used.as_ptr().addr().is_multiple_of(handle::WORKSPACE_ALIGNMENT) {
        return Err(ProofError::ScratchTooSmall);
    }
    let (head, after) = used
        .split_at_mut_checked(handle::PROOF_VALUE_HANDLE_BYTES)
        .ok_or(ProofError::ScratchTooSmall)?;
    let (owner, rest) = after.split_first_mut().ok_or(ProofError::ScratchTooSmall)?;
    let proof = envelope
        .get(usize::try_from(proof_offset).unwrap_or(envelope.len())..)
        .ok_or(ProofError::InvalidEnvelope)?;
    // SAFETY: alignment and length of `head` were verified above.
    let verified = unsafe { ProofValueHandle::verified_slot_mut(head) };
    let root =
        value::verify_measured_into(proof, root_per_id, measurement, encoded, rest, verified)?;
    let digest = *verified.digest();
    *owner = handle::AVAILABLE;
    let destination = head.as_mut_ptr();
    // SAFETY: `head` holds `PROOF_VALUE_HANDLE_BYTES` aligned writable bytes.
    unsafe {
        ProofValueHandle::write_header_at(
            destination,
            total,
            envelope,
            proof_offset,
            encoded,
            root,
        );
    }
    Ok((root, digest))
}

/// Splits the bytes a proof takes into the handle and the owner byte with the rest; a
/// misaligned workspace holds no handle.
fn proof_workspace(used: &mut [u8], handle_bytes: usize) -> Result<(&mut [u8], &mut [u8]), Status> {
    if !used.as_ptr().addr().is_multiple_of(handle::WORKSPACE_ALIGNMENT) {
        return Err(Status::MisalignedBuffer);
    }
    used.split_at_mut_checked(handle_bytes).ok_or(Status::InsufficientWorkspace)
}

/// Reads the SS58 prefix from an opened metadata header.
const fn ss58_prefix(opened: &Opened) -> u16 {
    opened.ss58_prefix
}

/// Reads the spec version from an opened metadata header.
const fn spec_version(opened: &Opened) -> u32 {
    opened.spec_version
}

/// Reads the transaction version from an opened metadata header.
const fn transaction_version(opened: &Opened) -> u32 {
    opened.transaction_version
}

/// Writes what `field` reads from the integers recorded in metadata handle `carrier` to `out`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_ss58_prefix`].
unsafe fn report<T, F: FnOnce(&Opened) -> T>(
    carrier: Option<NonNull<Metadata>>,
    output: Option<NonNull<T>>,
    field: F,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let admitted_metadata = unsafe { handle::admit_metadata(carrier) }?;
    let [own, bytes, tables] = admitted_metadata.retained();
    let _: Separated = admission::separate([Extent::pointee(output)], [own, bytes, tables])?;
    let output = admission::admitted(output)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, field(admitted_metadata.opened())) };
    Ok(())
}

/// Writes the digest of a proof transaction.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_digest`].
unsafe fn transaction_digest(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<[u8; DIGEST_BYTES]>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (admitted_transaction, _) =
        unsafe { proof_transaction::admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = admission::admitted(output)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, *admitted_transaction.digest()) };
    Ok(())
}

/// Writes the digest of a proof value.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_value_digest`].
unsafe fn value_digest(
    carrier: Option<NonNull<ProofValueCursor>>,
    output: Option<NonNull<[u8; DIGEST_BYTES]>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (admitted_value, _) =
        unsafe { proof_value::admitted_value_one(carrier, Extent::pointee(output)) }?;
    let output = admission::admitted(output)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, *admitted_value.digest()) };
    Ok(())
}

/// The status of a failed open.
const fn init_status(failure: OpenError) -> Status {
    match failure {
        OpenError::InvalidHeader(HeaderError::UnsupportedVersion { version: _ }) => {
            Status::MetadataUnsupportedVersion
        }
        OpenError::InvalidHeader(HeaderError::InvalidMagic | HeaderError::UnexpectedEnd)
        | OpenError::MalformedMetadata(_) => Status::MetadataMalformed,
        OpenError::InsufficientWorkspace => Status::InsufficientWorkspace,
    }
}

/// The status of a failed proof verification.
pub(crate) const fn proof_status(failure: ProofError) -> Status {
    match failure {
        ProofError::ProofMalformed
        | ProofError::DuplicateLeaf
        | ProofError::DuplicateExtensionIdentifier
        | ProofError::MissingLeaf
        | ProofError::ProofGeometryMismatch
        | ProofError::InvalidEnvelope => Status::MetadataMalformed,
        ProofError::IncompleteProof => Status::MetadataProofIncomplete,
        ProofError::ScratchTooSmall => Status::InsufficientWorkspace,
        ProofError::Malformed | ProofError::InvalidField | ProofError::SpecVersionMismatch => {
            Status::RuntimeEncodeMismatch
        }
        ProofError::NestingTooDeep => Status::MetadataNestingTooDeep,
        ProofError::MetadataHashMismatch => Status::MetadataHashMismatch,
        ProofError::TooLarge | ProofError::InvalidCursor => Status::InvalidArgument,
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec::Vec;
    use core::{mem, ptr};

    use metadata::decode::census;
    use metadata::registry::reference::TypeRef;
    use metadata::value::Resolver as _;
    use scale::compact;
    use vectors::metadata_proof;

    use super::*;
    use crate::metadata::tests;

    /// Tag of a reference to a type of the proof.
    const PER_ID: u8 = 22;

    /// The SS58 prefix of the pinned metadata.
    const SS58_PREFIX: u16 = 42;

    /// Byte an envelope starts with.
    const ENVELOPE_VERSION: u8 = 1;

    /// Address of a handle no init wrote.
    const SENTINEL_ADDRESS: usize = 8;

    /// A size a failed init leaves in place.
    const UNTOUCHED_REQUIRED: usize = 0xA5A5;

    /// A prefix a failed read leaves in place.
    const UNTOUCHED_PREFIX: u16 = 0xA5A5;

    /// Word of a workspace a failed init leaves in place.
    const FILL_WORD: u64 = 0xA5A5_A5A5_A5A5_A5A5;

    /// Index of the metadata version byte, after the magic.
    const VERSION_BYTE: usize = 4;

    /// A metadata version no init supports.
    const UNSUPPORTED_VERSION: u8 = 17;

    /// Metadata version 15, under which the pinned V16 bytes are malformed.
    const V15: u8 = 15;

    /// Words that hold `len` bytes, aligned for every handle.
    fn words(len: usize) -> Vec<u64> {
        alloc::vec![0_u64; len.div_ceil(size_of::<u64>())]
    }

    /// The writable slice of the first `len` bytes of `words`, from `offset` on.
    fn lent_mut(words: &mut [u64], offset: usize, len: usize) -> MutSlice {
        MutSlice { ptr: words.as_mut_ptr().cast::<u8>().wrapping_add(offset), len }
    }

    /// The slice that lends `bytes`.
    const fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    /// Opens `bytes` into `workspace`, writes the handle to `handle` and returns the status and
    /// the size.
    fn init(
        bytes: &[u8],
        workspace: MutSlice,
        handle: &mut Option<NonNull<Metadata>>,
    ) -> (Status, usize) {
        let mut required = usize::MAX;
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            bittensor_metal_metadata_init(
                lent(bytes),
                workspace,
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(handle)),
            )
        };
        (status, required)
    }

    /// Reads the runtime version through `handle`, into `out`.
    fn spec_version(handle: Option<NonNull<Metadata>>, output: NonNull<u32>) -> Status {
        // SAFETY: the handle is tested as given; `out` is valid for a write.
        unsafe { bittensor_metal_metadata_spec_version(handle, Some(output)) }
    }

    #[test]
    fn a_v15_source_is_opened_after_its_workspace_is_reported() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(vectors::metadata::SUBTENSOR_SPEC419_V15).unwrap();
        let mut handle = None;
        let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
        let short = init(vectors::metadata::SUBTENSOR_SPEC419_V15, empty, &mut handle);
        assert_eq!((short, handle), ((Status::InsufficientWorkspace, total), None));
        let mut workspace = words(total);
        let room = lent_mut(&mut workspace, 0, total);
        assert_eq!(
            init(vectors::metadata::SUBTENSOR_SPEC419_V15, room, &mut handle),
            (Status::Ok, total)
        );
        assert_eq!(handle.map(NonNull::cast), NonNull::new(workspace.as_mut_ptr()));
    }

    #[test]
    fn a_metadata_handle_reports_its_workspace_and_its_runtime() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut handle = None;
        let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
        assert_eq!(
            init(subtensor_metadata::METADATA, empty, &mut handle),
            (Status::InsufficientWorkspace, total)
        );
        assert_eq!(handle, None);
        let mut workspace = words(total);
        let misaligned = lent_mut(&mut workspace, 1, total);
        assert_eq!(
            init(subtensor_metadata::METADATA, misaligned, &mut handle),
            (Status::MisalignedBuffer, total)
        );
        assert_eq!(handle, None);
        let aligned = lent_mut(&mut workspace, 0, total);
        assert_eq!(init(subtensor_metadata::METADATA, aligned, &mut handle), (Status::Ok, total));
        assert_eq!(handle.map(NonNull::cast), NonNull::new(workspace.as_mut_ptr()));
        let mut prefix = 0_u16;
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let prefix_status = unsafe {
            bittensor_metal_metadata_ss58_prefix(handle, Some(NonNull::from(&mut prefix)))
        };
        assert_eq!((prefix_status, prefix), (Status::Ok, SS58_PREFIX));
        let mut version = 0_u32;
        assert_eq!(spec_version(handle, NonNull::from(&mut version)), Status::Ok);
        assert_eq!(version, subtensor_metadata::SPEC_VERSION);
        let mut transaction = 0_u32;
        let output = Some(NonNull::from(&mut transaction));
        // SAFETY: as above.
        let transaction_status =
            unsafe { bittensor_metal_metadata_transaction_version(handle, output) };
        assert_eq!(
            (transaction_status, transaction),
            (Status::Ok, subtensor_metadata::TRANSACTION_VERSION)
        );
    }

    #[test]
    fn a_moved_misplaced_or_overlapped_metadata_handle_is_rejected() {
        let bytes = Vec::from(subtensor_metadata::METADATA);
        let total = handle::METADATA_HANDLE_BYTES + census::workspace_len(&bytes).unwrap();
        let mut workspace = words(total);
        let mut handle = None;
        let (opened, _) = init(&bytes, lent_mut(&mut workspace, 0, total), &mut handle);
        assert_eq!(opened, Status::Ok);
        let mut version = 0_u32;
        let output = NonNull::from(&mut version);
        assert_eq!(spec_version(None, output), Status::InvalidArgument);
        let base = workspace.as_mut_ptr().cast::<u8>();
        let shifted = NonNull::new(base.wrapping_add(1).cast::<Metadata>());
        assert_eq!(spec_version(shifted, output), Status::InvalidArgument);
        let mut moved = workspace.clone();
        let moved_handle = NonNull::new(moved.as_mut_ptr().cast::<Metadata>());
        assert_eq!(spec_version(moved_handle, output), Status::InvalidArgument);
        let inside_handle = NonNull::new(base.wrapping_add(8)).map(NonNull::cast::<u32>);
        // SAFETY: the output lies inside the handle; the export rejects the overlap.
        let overlapped = unsafe { bittensor_metal_metadata_spec_version(handle, inside_handle) };
        assert_eq!(overlapped, Status::OverlappingRanges);
        let in_tables = NonNull::new(base.wrapping_add(total - 8)).map(NonNull::cast::<u32>);
        // SAFETY: the output lies inside the tables; the export rejects the overlap.
        let in_tables_status = unsafe { bittensor_metal_metadata_spec_version(handle, in_tables) };
        assert_eq!(in_tables_status, Status::OverlappingRanges);
        assert_eq!(spec_version(handle, output), Status::Ok);
        // SAFETY: the handle is one init wrote.
        let admitted = unsafe { handle::admit_metadata(handle) }.unwrap();
        let [own, source, tables] = admitted.retained();
        assert_eq!(
            own,
            Extent::elements(workspace.as_ptr().cast::<u8>(), handle::METADATA_HANDLE_BYTES)
        );
        assert_eq!(source, lent(&bytes).extent());
        let table_bytes = census::workspace_len(&bytes).unwrap() - 3;
        let after_handle =
            workspace.as_ptr().cast::<u8>().wrapping_add(handle::METADATA_HANDLE_BYTES);
        assert_eq!(tables, Extent::elements(after_handle, table_bytes));
    }

    #[test]
    fn a_proof_transaction_handle_reports_its_digest_and_its_owner() {
        let row = metadata_proof::TRANSACTION.rows().next().unwrap();
        let (proof, call) = (tests::field(&row, "proof"), tests::field(&row, "call"));
        let (extension, implicit) =
            (tests::field(&row, "extension"), tests::field(&row, "implicit"));
        let digest: [u8; DIGEST_BYTES] = row.get("digest").unwrap().parse_bytes().unwrap();
        let total =
            handle::PROOF_TRANSACTION_HANDLE_BYTES + 1 + Parts::workspace_len(&proof).unwrap();
        let mut workspace = words(total + 8);
        let base = workspace.as_mut_ptr().cast::<u8>();
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            bittensor_metal_metadata_proof_transaction_init(
                lent(&proof),
                lent(&call),
                lent(&extension),
                lent(&implicit),
                MutSlice { ptr: base, len: total + 8 },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!((status, required), (Status::Ok, total));
        let mut output = [0_u8; DIGEST_BYTES];
        // SAFETY: the handle is one init wrote; `out` is valid for a write.
        let read = unsafe {
            bittensor_metal_metadata_proof_transaction_digest(
                handle,
                Some(NonNull::from(&mut output)),
            )
        };
        assert_eq!((read, output), (Status::Ok, digest));
        let owner = base.wrapping_add(handle::PROOF_TRANSACTION_HANDLE_BYTES);
        for (byte, expected) in
            [(2, Status::Consumed), (3, Status::InvalidArgument), (1, Status::Ok)]
        {
            // SAFETY: the owner byte lies inside the workspace.
            unsafe { owner.write(byte) };
            // SAFETY: as above.
            let owned_read = unsafe {
                bittensor_metal_metadata_proof_transaction_digest(
                    handle,
                    Some(NonNull::from(&mut output)),
                )
            };
            assert_eq!(owned_read, expected);
        }
    }

    #[test]
    fn a_proof_value_handle_reports_its_digest() {
        let row = metadata_proof::EXTERNAL.rows().next().unwrap();
        let (proof, call) = (tests::field(&row, "proof"), tests::field(&row, "call"));
        let digest: [u8; DIGEST_BYTES] = row.get("digest").unwrap().parse_bytes().unwrap();
        let TypeRef::PerId(root) = verify::measure(&proof).unwrap().proof.extrinsic.call_ty else {
            panic!("the call type is a type of the proof");
        };
        let mut envelope = alloc::vec![ENVELOPE_VERSION, PER_ID];
        let mut root_bytes = [0_u8; 5];
        let written = compact::encode_into(u128::from(root), &mut root_bytes).unwrap();
        envelope.extend_from_slice(&root_bytes[..written]);
        envelope.extend_from_slice(&proof);
        let scratch = value::ProofValueCursor::scratch_len(&envelope).unwrap();
        let total = handle::PROOF_VALUE_HANDLE_BYTES + 1 + scratch;
        let mut workspace = words(total);
        let (mut required, mut handle) = (0_usize, None);
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            bittensor_metal_metadata_proof_value_init(
                lent(&envelope),
                lent(&call),
                lent_mut(&mut workspace, 0, total),
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!((status, required), (Status::Ok, total));
        let mut output = [0_u8; DIGEST_BYTES];
        // SAFETY: the handle is one init wrote; `out` is valid for a write.
        let read = unsafe {
            bittensor_metal_metadata_proof_value_digest(handle, Some(NonNull::from(&mut output)))
        };
        assert_eq!((read, output), (Status::Ok, digest));
    }

    /// A handle address no init wrote, which a failed init leaves in place.
    fn sentinel<T>() -> Option<NonNull<T>> {
        NonNull::new(ptr::without_provenance_mut(SENTINEL_ADDRESS))
    }

    /// Opens `bytes` with the size starting at `required` and the handle written to `handle`;
    /// a `None` passes the out-parameter as null. Returns the status and the size.
    fn opening(
        bytes: &[u8],
        workspace: MutSlice,
        required: Option<usize>,
        handle: Option<&mut Option<NonNull<Metadata>>>,
    ) -> (Status, Option<usize>) {
        let mut size = required.unwrap_or(0);
        let out_required = required.map(|_| NonNull::from(&mut size));
        let out_handle = handle.map(NonNull::from);
        // SAFETY: every argument is null or valid for the call.
        let status = unsafe {
            bittensor_metal_metadata_init(lent(bytes), workspace, out_required, out_handle)
        };
        (status, required.map(|_| size))
    }

    #[test]
    fn a_forged_metadata_handle_is_rejected() {
        let mut forged = words(handle::METADATA_HANDLE_BYTES);
        let handle = NonNull::new(forged.as_mut_ptr().cast::<Metadata>());
        let mut prefix = UNTOUCHED_PREFIX;
        // SAFETY: the forged handle is readable; the output is valid for a write.
        let status = unsafe {
            bittensor_metal_metadata_ss58_prefix(handle, Some(NonNull::from(&mut prefix)))
        };
        assert_eq!((status, prefix), (Status::InvalidArgument, UNTOUCHED_PREFIX));
    }

    #[test]
    fn metadata_outputs_reject_the_address_binding_word() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut workspace = words(total);
        let mut handle = None;
        assert_eq!(
            init(subtensor_metadata::METADATA, lent_mut(&mut workspace, 0, total), &mut handle).0,
            Status::Ok
        );
        let before = workspace[0];
        assert_eq!(spec_version(handle, handle.unwrap().cast()), Status::OverlappingRanges);
        assert_eq!(workspace[0], before);
    }

    #[test]
    fn metadata_handle_construction_reports_each_failure_exactly() {
        let empty = MutSlice { ptr: ptr::null_mut(), len: 0 };
        let mut handle = sentinel();
        assert_eq!(
            opening(subtensor_metadata::METADATA, empty, None, Some(&mut handle)),
            (Status::InvalidArgument, None)
        );
        assert_eq!(handle, sentinel());
        let total = if size_of::<usize>() == size_of::<u64>() { 87_801 } else { 84_177 };
        let short = (Status::InsufficientWorkspace, Some(total));
        assert_eq!(opening(subtensor_metadata::METADATA, empty, Some(0), None), short);
        assert_eq!(opening(subtensor_metadata::METADATA, empty, Some(0), Some(&mut handle)), short);
        assert_eq!(handle, sentinel());
        let mut workspace = words(total + handle::WORKSPACE_ALIGNMENT);
        let misaligned = lent_mut(&mut workspace, 1, total);
        let misaligned_opening =
            opening(subtensor_metadata::METADATA, misaligned, Some(0), Some(&mut handle));
        assert_eq!(misaligned_opening, (Status::MisalignedBuffer, Some(total)));
        assert_eq!(handle, sentinel());
        let mut unsupported = Vec::from(subtensor_metadata::METADATA);
        unsupported[VERSION_BYTE] = UNSUPPORTED_VERSION;
        let rejected = opening(&unsupported, empty, Some(UNTOUCHED_REQUIRED), Some(&mut handle));
        assert_eq!(rejected, (Status::MetadataUnsupportedVersion, Some(UNTOUCHED_REQUIRED)));
        unsupported[VERSION_BYTE] = V15;
        let malformed = opening(&unsupported, empty, Some(UNTOUCHED_REQUIRED), Some(&mut handle));
        assert_eq!(malformed, (Status::MetadataMalformed, Some(UNTOUCHED_REQUIRED)));
        assert_eq!(handle, sentinel());
        let mut filled = alloc::vec![FILL_WORD; total.div_ceil(size_of::<u64>())];
        let unwritable = opening(
            subtensor_metadata::METADATA,
            lent_mut(&mut filled, 0, total),
            Some(UNTOUCHED_REQUIRED),
            None,
        );
        assert_eq!(unwritable, (Status::InvalidArgument, Some(UNTOUCHED_REQUIRED)));
        assert!(filled.iter().all(|word| *word == FILL_WORD));
    }

    #[test]
    fn metadata_handle_construction_admits_only_its_own_handle() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut workspace = words(total);
        let mut handle = None;
        assert_eq!(
            init(subtensor_metadata::METADATA, lent_mut(&mut workspace, 0, total), &mut handle).0,
            Status::Ok
        );
        let mut prefix = 0_u16;
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let read = unsafe {
            bittensor_metal_metadata_ss58_prefix(handle, Some(NonNull::from(&mut prefix)))
        };
        assert_eq!((read, prefix), (Status::Ok, SS58_PREFIX));
        let table_word = NonNull::new(
            workspace.as_mut_ptr().cast::<u8>().wrapping_add(handle::METADATA_HANDLE_BYTES),
        );
        // SAFETY: the output lies inside the tables; the export rejects the overlap.
        let in_tables =
            unsafe { bittensor_metal_metadata_ss58_prefix(handle, table_word.map(NonNull::cast)) };
        assert_eq!(in_tables, Status::OverlappingRanges);
        let mut copied = workspace.clone();
        let copied_handle = NonNull::new(copied.as_mut_ptr().cast::<Metadata>());
        let mut untouched = UNTOUCHED_PREFIX;
        // SAFETY: the copied handle is readable; the output is valid for a write.
        let moved = unsafe {
            bittensor_metal_metadata_ss58_prefix(copied_handle, Some(NonNull::from(&mut untouched)))
        };
        assert_eq!((moved, untouched), (Status::InvalidArgument, UNTOUCHED_PREFIX));
    }

    #[test]
    fn metadata_init_preserves_exact_capacity_overlap_and_failed_handle_behavior() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut workspace = words(total);
        let mut handle = None;
        assert_eq!(
            init(subtensor_metadata::METADATA, lent_mut(&mut workspace, 0, total), &mut handle).0,
            Status::Ok
        );
        let opened = handle;
        let mut short = alloc::vec![FILL_WORD; total.div_ceil(size_of::<u64>())];
        let too_short =
            init(subtensor_metadata::METADATA, lent_mut(&mut short, 0, total - 1), &mut handle);
        assert_eq!((too_short, handle), ((Status::InsufficientWorkspace, total), opened));
        let handle_words = handle::METADATA_HANDLE_BYTES / size_of::<u64>();
        assert!(short[..handle_words].iter().all(|word| *word == FILL_WORD));
        let before = workspace[0];
        let inside = NonNull::new(workspace.as_mut_ptr().cast::<usize>());
        let whole = lent_mut(&mut workspace, 0, total);
        // SAFETY: the size lies inside the workspace; the export rejects the overlap.
        let overlapped = unsafe {
            bittensor_metal_metadata_init(
                lent(subtensor_metadata::METADATA),
                whole,
                inside,
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!((overlapped, handle, workspace[0]), (Status::OverlappingRanges, opened, before));
        let mut trailing = Vec::from(subtensor_metadata::METADATA);
        trailing.push(0);
        let with_trailing = init(&trailing, lent_mut(&mut workspace, 0, total), &mut handle);
        assert_eq!((with_trailing, handle), ((Status::MetadataMalformed, total), opened));
        let truncated = &subtensor_metadata::METADATA[..subtensor_metadata::METADATA.len() - 1];
        let reused = lent_mut(&mut workspace, 0, total);
        let cut = opening(truncated, reused, Some(UNTOUCHED_REQUIRED), Some(&mut handle));
        assert_eq!((cut, handle), ((Status::MetadataMalformed, Some(UNTOUCHED_REQUIRED)), opened));
    }

    #[test]
    fn malformed_proof_lengths_preserve_transaction_outputs() {
        let call = tests::field(&metadata_proof::TRANSACTION.rows().next().unwrap(), "call");
        let malformed = metadata_proof::MALFORMED_PROOFS
            .rows()
            .next()
            .unwrap()
            .get("malformed_proofs")
            .unwrap();
        for item in malformed.items() {
            let mut proof = alloc::vec![0_u8; item.byte_len()];
            item.parse_bytes_into(&mut proof).unwrap();
            let mut required = UNTOUCHED_REQUIRED;
            let mut handle = sentinel::<ProofTransaction>();
            let empty = Slice { ptr: ptr::null(), len: 0 };
            // SAFETY: every buffer outlives the call.
            let status = unsafe {
                bittensor_metal_metadata_proof_transaction_init(
                    lent(&proof),
                    lent(&call),
                    empty,
                    empty,
                    MutSlice { ptr: ptr::null_mut(), len: 0 },
                    Some(NonNull::from(&mut required)),
                    Some(NonNull::from(&mut handle)),
                )
            };
            assert_eq!(
                (status, required, handle),
                (Status::MetadataMalformed, UNTOUCHED_REQUIRED, sentinel())
            );
        }
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn metadata_init_and_cursor_accept_uninit_buffers() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut raw_workspace =
            alloc::vec![mem::MaybeUninit::<u64>::uninit(); total.div_ceil(size_of::<u64>())];
        let mut required = 0_usize;
        let mut handle = None;
        let room = MutSlice { ptr: raw_workspace.as_mut_ptr().cast(), len: total };
        // SAFETY: `raw_workspace` is aligned, separated, and sized for `total` bytes.
        let status = unsafe {
            bittensor_metal_metadata_init(
                lent(subtensor_metadata::METADATA),
                room,
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!((status, required), (Status::Ok, total));
        assert!(handle.is_some());

        let mut cursor = mem::MaybeUninit::<crate::metadata::cursor::ValueCursor>::uninit();
        // SAFETY: `handle` is initialized and stays untouched while `view` is borrowed.
        let bound = unsafe { handle::admit_metadata(handle) }.unwrap();
        // SAFETY: as above.
        let view = unsafe { bound.view() }.unwrap();
        let u8_ty = (0_u32..512)
            .find(|&id| {
                matches!(
                    view.type_def(TypeId::new(id)),
                    Ok(metadata::registry::TypeDef::Primitive(metadata::registry::Primitive::U8))
                )
            })
            .unwrap();
        let value = [42_u8];
        // SAFETY: `handle` is initialized and `cursor` is aligned writable storage.
        let cursor_init = unsafe {
            crate::metadata::value::bittensor_metal_metadata_value_cursor_type_init(
                handle,
                u8_ty,
                lent(&value),
                NonNull::new(cursor.as_mut_ptr()),
            )
        };
        assert_eq!(cursor_init, Status::Ok);
        let mut nodes = [mem::MaybeUninit::<crate::metadata::node::CursorNode>::uninit(); 4];
        let mut count = 0_usize;
        let mut done = 0_u8;
        let nodes_slice = crate::metadata::node::CursorNodeMutSlice {
            ptr: nodes.as_mut_ptr().cast(),
            len: nodes.len(),
        };
        // SAFETY: `cursor` is initialized and `nodes` holds 4 uninitialized `CursorNode` slots.
        let stepped = unsafe {
            crate::metadata::value::bittensor_metal_metadata_value_cursor_next_many(
                NonNull::new(cursor.as_mut_ptr()),
                nodes_slice,
                Some(NonNull::from(&mut count)),
                Some(NonNull::from(&mut done)),
            )
        };
        assert_eq!((stepped, count, done), (Status::Ok, 1, 1));
        // SAFETY: `next_many` initialized the first `count` nodes.
        let node = unsafe { nodes[0].assume_init() };
        assert_eq!(node.value.kind, crate::metadata::node::KIND_PRIMITIVE);
    }

    #[test]
    fn metadata_rejects_oversized_forged_handle() {
        let total = handle::METADATA_HANDLE_BYTES
            + census::workspace_len(subtensor_metadata::METADATA).unwrap();
        let mut forged = words(total);
        let mut handle = None;
        assert_eq!(
            init(subtensor_metadata::METADATA, lent_mut(&mut forged, 0, total), &mut handle).0,
            Status::Ok
        );
        let header_ptr = forged.as_mut_ptr().cast::<usize>();
        let forged_addr = forged.as_ptr().addr();
        // `address` is field 0, `tables` is field 1, `table_bytes` is field 2 of `MetadataHandle`.
        // SAFETY: `forged` is word-aligned and holds the full handle header.
        unsafe { header_ptr.write(forged_addr) };
        // SAFETY: field 2 lies within `METADATA_HANDLE_BYTES`.
        let table_bytes_ptr = unsafe { header_ptr.add(2) };
        // SAFETY: `table_bytes_ptr` is aligned and writable within `forged`.
        unsafe { table_bytes_ptr.write(usize::MAX / 2 + 1) };
        let mut prefix = UNTOUCHED_PREFIX;
        let forged_handle = NonNull::new(forged.as_mut_ptr().cast::<Metadata>());
        // SAFETY: forged handle is readable; oversized `table_bytes` is rejected.
        let rejected = unsafe {
            bittensor_metal_metadata_ss58_prefix(forged_handle, Some(NonNull::from(&mut prefix)))
        };
        assert_eq!((rejected, prefix), (Status::InvalidArgument, UNTOUCHED_PREFIX));
    }
}

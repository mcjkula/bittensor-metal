//! The init export: the layout a transaction takes, and the binding of its proof transaction,
//! mortality and call preimages in caller workspace.

use core::mem::offset_of;
use core::ptr::NonNull;

use bittensor_metadata::proof::transaction::Transaction;
use bittensor_metadata::proof::{ProofError, value, verify};
use bittensor_metadata::trie;
use bittensor_runtime::encoding::SignedEncoding;
use bittensor_runtime::era::Era;
use bittensor_runtime::extrinsic::SigningScheme;
use bittensor_runtime::signed;
use bittensor_subtensor::call_preimage::{self, Preimage, Relation};
use bittensor_subtensor::signing_transaction::{self, Mortality};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::metadata::handle::{
    self, AdmittedProofTransaction, ProofTransaction, ProofTransactionRetention,
};
use crate::metadata::storage::{self, LentNodes};
use crate::metadata::{open, proof_transaction};
use crate::range::{Extent, Separated};
use crate::slice::{self, Scratch, UnalignedElements};
use crate::status::Status;
use crate::subtensor::signing_transaction::{
    CallPreimageInput, CallPreimageInputSlice, RetainedPreimage, SigningHandle,
    SigningTransactionInput, SigningTransactionMeasurement, Writable, status,
};

/// Workspace layout sizes for a transaction's proof, header, and preimages.
#[derive(Debug, Clone, Copy)]
struct Layout {
    /// What the caller is told.
    measurement: SigningTransactionMeasurement,
    /// The tags of the address and signatures.
    encoding: SignedEncoding,
    /// Number of relations.
    relation_count: usize,
    /// The offset of the first retained preimage.
    input_offset: usize,
    /// Number of retained preimages.
    input_count: usize,
    /// The offset of the extension staging bytes.
    staging_offset: usize,
}

impl Layout {
    /// Zeroed layout filled in place by [`layout`].
    const EMPTY: Self = Self {
        measurement: SigningTransactionMeasurement {
            workspace: 0,
            scratch: 0,
            signed_extrinsic_ed25519: 0,
            signed_extrinsic_sr25519: 0,
            signed_extrinsic_ecdsa: 0,
        },
        encoding: SignedEncoding { address: 0, ed25519: 0, sr25519: 0, ecdsa: 0 },
        relation_count: 0,
        input_offset: 0,
        input_count: 0,
        staging_offset: 0,
    };
}

/// The retained preimage records of an init call, in the workspace at the preimage alignment.
#[derive(Debug)]
struct Retained<'call> {
    /// The records' bytes.
    bytes: &'call mut [u8],
}

impl Retained<'_> {
    /// Reads the record at `index`.
    fn read(&self, index: usize) -> Result<RetainedPreimage, Status> {
        let start = index
            .checked_mul(crate::subtensor::signing_transaction::RETAINED_BYTES)
            .ok_or(Status::InvalidArgument)?;
        let end = start
            .checked_add(crate::subtensor::signing_transaction::RETAINED_BYTES)
            .ok_or(Status::InvalidArgument)?;
        let record = self.bytes.get(start..end).ok_or(Status::InvalidArgument)?;
        let address = NonNull::from(record).cast::<RetainedPreimage>();
        // SAFETY: the bytes hold a record, written by `write`, at the preimage alignment; every
        // bit pattern is a record.
        Ok(unsafe { address.read() })
    }

    /// Writes `record` at `index`.
    fn write(&mut self, index: usize, record: &RetainedPreimage) -> Result<(), Status> {
        let start = index
            .checked_mul(crate::subtensor::signing_transaction::RETAINED_BYTES)
            .ok_or(Status::InvalidArgument)?;
        let end = start
            .checked_add(crate::subtensor::signing_transaction::RETAINED_BYTES)
            .ok_or(Status::InvalidArgument)?;
        let bytes = self.bytes.get_mut(start..end).ok_or(Status::InvalidArgument)?;
        let address = NonNull::from(bytes).cast::<RetainedPreimage>();
        // SAFETY: the bytes are writable and hold a record at the preimage alignment, which
        // the workspace's alignment and the layout's offsets give.
        unsafe { address.write(*record) };
        Ok(())
    }
}

/// Admits a signing transaction's proof transaction and separates its writable and lent extents
/// out of line so `[Extent; 4]` does not remain on `init`'s stack frame during binding.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_init`].
// reason: keeps 32 bytes of `[Extent; 4]` off `init`'s stack frame on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn admit(
    transaction: Option<NonNull<ProofTransaction>>,
    input_ptr: Option<NonNull<SigningTransactionInput>>,
    writable: &Writable,
) -> Result<(AdmittedProofTransaction, SigningTransactionInput, Separated), Status> {
    let input_ptr = slice::aligned(input_ptr).map_err(Status::pointer)?;
    let extents = [
        writable.proof_scratch.extent(),
        writable.workspace.extent(),
        Extent::pointee(writable.out_measurement),
        Extent::pointee(writable.out_signing_transaction),
    ];
    // SAFETY: the caller guarantees a handle the proof transaction init export wrote.
    let (bound, separated) =
        unsafe { proof_transaction::admitted_transaction(transaction, extents) }?;
    let [scratch_ext, workspace_ext, measurement_ext, signing_ext] = extents;
    let mutated = [scratch_ext, workspace_ext, measurement_ext, signing_ext, bound.workspace()];
    let separated =
        admission::check_one_borrowed(&mutated, Extent::pointee(Some(input_ptr)), separated)?;
    // SAFETY: `input_ptr` is admitted aligned, separated from every mutated buffer, and readable.
    let carrier = unsafe { input_ptr.read() };
    // SAFETY: the caller guarantees the lent descriptors are readable.
    let separated = unsafe { separate_lent(&mutated, &carrier, separated) }?;
    // SAFETY: the proof transaction's workspace stays readable.
    let bound = unsafe { bound.require_available() }?;
    Ok((bound, carrier, separated))
}

/// Binds a signing transaction.
///
/// # Safety
///
/// As [`bt_subtensor_signing_transaction_init`].
pub(crate) unsafe fn init(
    transaction: Option<NonNull<ProofTransaction>>,
    input_ptr: Option<NonNull<SigningTransactionInput>>,
    writable: &Writable,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    let (bound, carrier, separated) = unsafe { admit(transaction, input_ptr, writable) }?;
    let account = NonNull::from(&carrier.account);
    // SAFETY: the caller guarantees the header is readable.
    let header = unsafe { admission::input(carrier.encoded_header) }?;
    // SAFETY: the caller guarantees the slices are readable.
    let slices = unsafe { storage::slices_of(carrier.last_runtime_upgrade_proof_nodes) }?;
    // SAFETY: the caller guarantees the inputs, their envelopes and calls are readable.
    let preimages = unsafe { preimages_of(carrier.preimage_calls) }?;
    let measurement_out = slice::aligned(writable.out_measurement).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let proven = unsafe { bound.transaction() }?;
    let mut required = Layout::EMPTY;
    layout(&proven, slices.len(), preimages, &mut required)?;
    let Some(signing_out) = writable.out_signing_transaction else {
        if writable.workspace.len >= required.measurement.workspace {
            return Err(Status::InvalidArgument);
        }
        // SAFETY: the out-parameter is admitted aligned and separated from every buffer.
        unsafe { measurement_out.write(required.measurement) };
        return Err(Status::InsufficientWorkspace);
    };
    let signing_out = admission::admitted(Some(signing_out))?;
    if writable.workspace.len < required.measurement.workspace {
        // SAFETY: the out-parameter is admitted aligned and separated from every buffer.
        unsafe { measurement_out.write(required.measurement) };
        return Err(Status::InsufficientWorkspace);
    }
    if writable.proof_scratch.len < required.measurement.scratch {
        return Err(Status::InsufficientScratch);
    }
    if !workspace_and_scratch_aligned(writable) {
        return Err(Status::MisalignedBuffer);
    }
    let decoded_mortality =
        signing_transaction::decode_mortality(proven.parts()).map_err(status::mortality)?;
    let index_scratch = match decoded_mortality.era {
        Era::Immortal => &mut [],
        Era::Mortal(_) => {
            let bytes = writable.proof_scratch.bytes();
            // SAFETY: the scratch is separated and holds `required.measurement.scratch` bytes.
            unsafe { admission::output_zeroed(bytes, required.measurement.scratch, separated) }?
        }
    };
    if required.measurement.workspace < crate::subtensor::signing_transaction::TRANSACTION_END {
        return Err(Status::InvalidArgument);
    }
    let address = writable.workspace.ptr;
    let transaction_address = bound.address();
    let binding = HandleBinding {
        header,
        slices,
        address,
        transaction: transaction_address,
        required: &required,
        account,
    };
    // SAFETY: `address` is aligned and holds `TRANSACTION_END` writable separated bytes; `account`
    // is admitted and readable. `write_handle` initializes `address` only after `bind` succeeds.
    unsafe { bind_and_write_handle(&proven, &binding, index_scratch) }?;
    // SAFETY: `address` holds the freshly written handle and the trailing workspace bytes after
    // `TRANSACTION_END` are separated and writable.
    unsafe { finish_preimages(&proven, preimages, &required, address, separated) }?;
    // SAFETY: the proof transaction's workspace is writable, as its init export required, and
    // the owner byte lies outside every borrow of the transaction.
    let retention: Result<ProofTransactionRetention, Status> = unsafe { bound.retain() };
    if let Err(failure) = retention {
        // SAFETY: `address` holds the freshly written `SigningHandle` in separated writable
        // memory; wiping it ensures a failed init leaves no locatable handle header behind.
        unsafe { address.write_bytes(0, size_of::<SigningHandle>()) };
        return Err(failure);
    }
    // SAFETY: the out-parameters are admitted and separated from every buffer.
    unsafe { measurement_out.write(required.measurement) };
    let handle = NonNull::new(writable.workspace.ptr).map(NonNull::cast);
    // SAFETY: as above.
    unsafe { admission::put(signing_out, handle) };
    Ok(())
}

/// Binds call preimages into the trailing workspace, wiping the newly written [`SigningHandle`] if
/// binding fails.
///
/// # Safety
///
/// `address` holds a freshly written [`SigningHandle`] followed by the remaining workspace bytes
/// admitted by `separated`.
unsafe fn finish_preimages(
    proven: &Transaction<'_>,
    preimages: &[CallPreimageInput],
    required: &Layout,
    address: *mut u8,
    separated: Separated,
) -> Result<(), Status> {
    let rest_len = required
        .measurement
        .workspace
        .saturating_sub(crate::subtensor::signing_transaction::TRANSACTION_END);
    let tail = slice::MutSlice {
        ptr: address.wrapping_add(crate::subtensor::signing_transaction::TRANSACTION_END),
        len: rest_len,
    };
    // SAFETY: the trailing workspace bytes after `TRANSACTION_END` are separated and writable.
    let rest = unsafe { admission::output_zeroed(tail, rest_len, separated) }?;
    if let Err(failure) = bind_preimages(proven, preimages, required, rest) {
        // SAFETY: `address` holds the freshly written `SigningHandle` in separated writable
        // memory; wiping it ensures a failed init leaves no locatable handle header behind.
        unsafe { address.write_bytes(0, size_of::<SigningHandle>()) };
        return Err(failure);
    }
    Ok(())
}

/// Whether the signing workspace and non-empty proof scratch meet workspace alignment.
fn workspace_and_scratch_aligned(writable: &Writable) -> bool {
    let align = crate::subtensor::signing_transaction::SIGNING_TRANSACTION_WORKSPACE_ALIGNMENT;
    let workspace_aligned = writable.workspace.ptr.addr().is_multiple_of(align);
    let scratch_aligned = scratch_is_empty(writable.proof_scratch)
        || writable.proof_scratch.ptr.addr().is_multiple_of(align);
    workspace_aligned && scratch_aligned
}

/// Inputs [`bind_and_write_handle`] reads to bind mortality and write the handle.
struct HandleBinding<'call> {
    /// The encoded header of a mortal transaction.
    header: &'call [u8],
    /// The `System::LastRuntimeUpgrade` proof nodes.
    slices: &'call [slice::Slice],
    /// The handle destination inside the workspace.
    address: *mut u8,
    /// The proof transaction handle address.
    transaction: *const u8,
    /// The computed workspace layout.
    required: &'call Layout,
    /// The admitted signer account pointer.
    account: NonNull<AccountId32>,
}

/// Binds mortality against `proven` and writes `SigningHandle` directly into `binding.address` out
/// of line so `Result<Mortality, MortalityError>` and `Mortality` (116B) never occupy `init`'s
/// stack.
///
/// # Safety
///
/// `binding.address` is aligned and writable for `size_of::<SigningHandle>()` bytes, and
/// `binding.account` is admitted and readable.
// reason: removes 116 bytes of `Result<Mortality, MortalityError>` and `Mortality` staging from
// `bt_subtensor_signing_transaction_init`'s stack frame on Cortex-M33 (PR2).
#[inline(never)]
unsafe fn bind_and_write_handle(
    proven: &Transaction<'_>,
    binding: &HandleBinding<'_>,
    index_scratch: &mut [u8],
) -> Result<(), Status> {
    let nodes = LentNodes::new(binding.slices);
    let mortality =
        signing_transaction::bind(proven.parts(), binding.header, &nodes, index_scratch)
            .map_err(status::mortality)?;
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe {
        write_handle(
            binding.address,
            binding.transaction,
            binding.required,
            binding.header,
            &mortality,
            binding.account,
        );
    }
    Ok(())
}

/// Writes `SigningHandle` directly into `address` out of line without keeping handle or signer
/// staging on `init`'s stack while `bind` or `bind_preimages` runs.
///
/// # Safety
///
/// `address` is aligned and writable for `size_of::<SigningHandle>()` bytes, and `account` is
/// admitted and readable.
// reason: stack-frame barrier keeping handle assembly and signer copy out of `init` during
// `bind_preimages` on Cortex-M33.
#[inline(never)]
unsafe fn write_handle(
    address: *mut u8,
    transaction: *const u8,
    required: &Layout,
    header: &[u8],
    mortality: &Mortality,
    account: NonNull<AccountId32>,
) {
    // SAFETY: the caller guarantees `account` is admitted and readable; `AccountId32` has
    // alignment 1.
    let signer = unsafe { account.as_ref() };
    let _: usize = transaction.expose_provenance();
    // SAFETY: the caller guarantees `address` is writable for `size_of::<SigningHandle>()` bytes.
    unsafe { address.write_bytes(0, size_of::<SigningHandle>()) };
    let encoding = required.encoding;
    // SAFETY: `address` is writable for `SigningHandle`.
    let mortal = unsafe { write_mortal_fields(address, header, mortality) };
    // SAFETY: each field offset lies inside `SigningHandle`.
    unsafe {
        write_signing_field(address, offset_of!(SigningHandle, address), address.cast_const());
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, workspace_len),
            required.measurement.workspace,
        );
    }
    // SAFETY: as above.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, transaction), transaction) };
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, relation_count),
            required.relation_count,
        );
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(address, offset_of!(SigningHandle, input_count), required.input_count);
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, input_offset),
            required.input_offset,
        );
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, staging_offset),
            required.staging_offset,
        );
    }
    // SAFETY: as above.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, account), signer.bytes) };
    let tags = [encoding.address, encoding.ed25519, encoding.sr25519, encoding.ecdsa];
    // SAFETY: as above.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, encoding), tags) };
    // SAFETY: as above.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, mortality), mortal) };
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, available),
            crate::subtensor::signing_transaction::AVAILABLE,
        )
    };
}

/// Writes the mortality and header fields into `address` and returns the mortality tag byte.
///
/// # Safety
///
/// `address` is aligned and writable for `size_of::<SigningHandle>()` bytes.
#[inline]
unsafe fn write_mortal_fields(address: *mut u8, header: &[u8], mortality: &Mortality) -> u8 {
    let Mortality::Mortal(record) = *mortality else {
        return crate::subtensor::signing_transaction::IMMORTAL;
    };
    // SAFETY: each field offset lies inside `SigningHandle`.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, number), record.number) };
    // SAFETY: as above.
    unsafe { write_signing_field(address, offset_of!(SigningHandle, period), record.period) };
    // SAFETY: as above.
    unsafe {
        write_signing_field(
            address,
            offset_of!(SigningHandle, digest_offset),
            record.digest_offset,
        );
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(address, offset_of!(SigningHandle, block_hash), record.block_hash);
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(address, offset_of!(SigningHandle, encoded_header), header.as_ptr());
    }
    // SAFETY: as above.
    unsafe {
        write_signing_field(address, offset_of!(SigningHandle, encoded_header_len), header.len());
    }
    crate::subtensor::signing_transaction::MORTAL
}

/// Writes `value` at `offset` bytes from `base` inside an admitted [`SigningHandle`].
///
/// # Safety
///
/// `base.wrapping_add(offset)` is writable for `size_of::<T>()` bytes.
unsafe fn write_signing_field<T>(base: *mut u8, offset: usize, value: T) {
    // SAFETY: the caller guarantees `base + offset` is writable for `T`.
    unsafe { base.wrapping_add(offset).cast::<T>().write_unaligned(value) };
}

/// Whether a scratch carrier lends no bytes.
const fn scratch_is_empty(scratch: Scratch) -> bool {
    scratch.len == 0
}

/// Measures what a transaction, its proof nodes and its preimages take, writing the result into
/// `out` to avoid a 44-byte sret copy on `init`'s stack.
fn layout(
    transaction: &Transaction<'_>,
    node_count: usize,
    preimages: &[CallPreimageInput],
    output: &mut Layout,
) -> Result<(), Status> {
    let prepared = signing_transaction::prepare(transaction).map_err(status::prepare)?;
    let relation_bytes = prepared
        .relation_count
        .checked_mul(call_preimage::RELATION_BYTES)
        .ok_or(Status::InvalidArgument)?;
    let input_start = crate::subtensor::signing_transaction::align_workspace_offset(relation_bytes)
        .ok_or(Status::InvalidArgument)?;
    let mut preimage_bytes = preimages
        .len()
        .checked_mul(crate::subtensor::signing_transaction::RETAINED_BYTES)
        .and_then(|bytes| bytes.checked_add(input_start))
        .ok_or(Status::InvalidArgument)?;
    for preimage in preimages {
        // SAFETY: the export admitted every envelope as readable.
        let envelope = unsafe { admission::input(preimage.envelope) }?;
        let value = value_bytes(envelope).map_err(status::proof)?;
        preimage_bytes =
            crate::subtensor::signing_transaction::align_workspace_offset(preimage_bytes)
                .and_then(|start| start.checked_add(value))
                .ok_or(Status::InvalidArgument)?;
    }
    let staging_offset = crate::subtensor::signing_transaction::TRANSACTION_END
        .checked_add(preimage_bytes)
        .ok_or(Status::InvalidArgument)?;
    let extension_len = transaction.parts().extension().len();
    let call_len = transaction.call().len();
    let ed25519 = signed::encoded_len(SigningScheme::Ed25519, extension_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    let workspace = staging_offset.checked_add(extension_len).ok_or(Status::InvalidArgument)?;
    let scratch = trie::index_workspace_len(node_count).ok_or(Status::InvalidArgument)?;
    let ecdsa = signed::encoded_len(SigningScheme::Ecdsa, extension_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    *output = Layout {
        measurement: SigningTransactionMeasurement {
            workspace,
            scratch,
            signed_extrinsic_ed25519: ed25519,
            signed_extrinsic_sr25519: ed25519,
            signed_extrinsic_ecdsa: ecdsa,
        },
        encoding: prepared.encoding,
        relation_count: prepared.relation_count,
        input_offset: crate::subtensor::signing_transaction::TRANSACTION_END
            .saturating_add(input_start),
        input_count: preimages.len(),
        staging_offset,
    };
    Ok(())
}

/// Verifies each preimage into its proof value, writes the retained preimages and the relation
/// records to `rest`, the workspace after the handle, and binds each relation to its preimage.
fn bind_preimages(
    transaction: &Transaction<'_>,
    preimages: &[CallPreimageInput],
    required: &Layout,
    rest: &mut [u8],
) -> Result<(), Status> {
    let input_start = required
        .input_offset
        .saturating_sub(crate::subtensor::signing_transaction::TRANSACTION_END);
    let retained_bytes = preimages
        .len()
        .checked_mul(crate::subtensor::signing_transaction::RETAINED_BYTES)
        .ok_or(Status::InvalidArgument)?;
    let (relations, after) =
        rest.split_at_mut_checked(input_start).ok_or(Status::InvalidArgument)?;
    let (retained, values) =
        after.split_at_mut_checked(retained_bytes).ok_or(Status::InvalidArgument)?;
    let mut records = Retained { bytes: retained };
    let values_start = input_start.saturating_add(retained_bytes);
    let end = verify_preimages(transaction, preimages, &mut records, values, values_start)?;
    if end
        != required
            .staging_offset
            .saturating_sub(crate::subtensor::signing_transaction::TRANSACTION_END)
    {
        return Err(Status::InvalidArgument);
    }
    let relation_bytes = required.relation_count.saturating_mul(call_preimage::RELATION_BYTES);
    let records_bytes = relations.get_mut(..relation_bytes).ok_or(Status::InvalidArgument)?;
    let (relation_records, _) = records_bytes.as_chunks_mut::<{ call_preimage::RELATION_BYTES }>();
    let found = call_preimage::relate(transaction, relation_records).map_err(status::relation)?;
    if found != required.relation_count {
        return Err(Status::InvalidArgument);
    }
    link(transaction.call(), relation_records, &records, preimages.len())
}

/// Verifies each preimage into a proof value in `values`, which starts `offset` bytes after
/// the handle, checks that no two are the same call or hash, and records each; returns the
/// offset after the last value.
fn verify_preimages(
    transaction: &Transaction<'_>,
    preimages: &[CallPreimageInput],
    records: &mut Retained<'_>,
    mut values: &mut [u8],
    mut offset: usize,
) -> Result<usize, Status> {
    for (index, preimage) in preimages.iter().enumerate() {
        // SAFETY: the export admitted every envelope as readable.
        let envelope = unsafe { admission::input(preimage.envelope) }?;
        // SAFETY: the export admitted every call as readable.
        let call = unsafe { admission::input(preimage.call) }?;
        let start = crate::subtensor::signing_transaction::align_workspace_offset(offset)
            .ok_or(Status::InvalidArgument)?;
        let decoded = value::decode_envelope(envelope).map_err(status::proof)?;
        let mut measurement = verify::Measurement::EMPTY;
        let scratch_size =
            verify::measure_into(decoded.proof, &mut measurement).map_err(status::proof)?;
        let size = handle::PROOF_VALUE_HANDLE_BYTES
            .saturating_add(handle::OWNER_BYTES)
            .checked_add(scratch_size)
            .ok_or(Status::MetadataMalformed)?;
        let (_, aligned_values) = values
            .split_at_mut_checked(start.saturating_sub(offset))
            .ok_or(Status::InvalidArgument)?;
        let (used, later) =
            aligned_values.split_at_mut_checked(size).ok_or(Status::InvalidArgument)?;
        let proof_offset = u32::try_from(envelope.len().saturating_sub(decoded.proof.len()))
            .map_err(|_overflow| Status::MetadataMalformed)?;
        let (root_type_id, value_digest) = open::write_value_measured(
            used,
            envelope,
            proof_offset,
            decoded.root_per_id,
            &measurement,
            call,
        )
        .map_err(status::value)?;
        let mut admitted_preimage =
            call_preimage::admit_verified(transaction, &value_digest, root_type_id, call)
                .map_err(status::preimage)?;
        for (earlier_index, earlier) in preimages.iter().enumerate().take(index) {
            // SAFETY: as above.
            let earlier_call = unsafe { admission::input(earlier.call) }?;
            let hash = records.read(earlier_index)?.call_hash;
            let previous = Preimage { call: earlier_call, hash };
            admitted_preimage =
                admitted_preimage.distinct_from(&previous).map_err(status::distinct)?;
        }
        let call_hash = admitted_preimage.hash;
        // reason: taken after the value is written, so that the exposed pointer reads what was
        // written rather than a borrow the write ended.
        let address = used.as_mut_ptr().cast_const();
        let _: usize = address.expose_provenance();
        records.write(index, &RetainedPreimage { value: address, call_hash })?;
        offset = start.saturating_add(size);
        values = later;
    }
    Ok(offset)
}

/// Requires each of `count` preimages to hash to some relation, and stores in each relation the
/// first preimage that hashes to it.
fn link(
    call: &[u8],
    relations: &mut [[u8; call_preimage::RELATION_BYTES]],
    records: &Retained<'_>,
    count: usize,
) -> Result<(), Status> {
    for index in 0..count {
        let hash = records.read(index)?.call_hash;
        let mut related = false;
        for record in relations.iter() {
            let relation = Relation::try_from_record(record).ok_or(Status::InvalidArgument)?;
            related |=
                *relation.call_hash(call).map_err(|_unhashed| Status::InvalidArgument)? == hash;
        }
        if !related {
            return Err(Status::SubtensorCallPreimageUnrelated);
        }
    }
    for record in relations.iter_mut() {
        let mut relation = Relation::try_from_record(record).ok_or(Status::InvalidArgument)?;
        let hash = *relation.call_hash(call).map_err(|_unhashed| Status::InvalidArgument)?;
        let mut matching = None;
        for index in (0..count).rev() {
            if records.read(index)?.call_hash == hash {
                matching = Some(u32::try_from(index).map_err(|_wide| Status::InvalidArgument)?);
            }
        }
        relation.preimage_index = matching;
        *record = relation.to_record();
    }
    Ok(())
}

/// Bytes a proof value of `envelope` takes in the workspace.
fn value_bytes(envelope: &[u8]) -> Result<usize, ProofError> {
    let decoded = value::decode_envelope(envelope)?;
    let mut measurement = verify::Measurement::EMPTY;
    let scratch = verify::measure_into(decoded.proof, &mut measurement)?;
    handle::PROOF_VALUE_HANDLE_BYTES
        .saturating_add(handle::OWNER_BYTES)
        .checked_add(scratch)
        .ok_or(ProofError::TooLarge)
}

/// Separates the writable buffers of an init call from the buffers it reads: the header, the
/// account, the node descriptors and each node, the input descriptors and each envelope and call.
///
/// # Safety
///
/// The node and input descriptors, when their extents are admitted, are readable.
unsafe fn separate_lent(
    extents: &[Extent],
    lent: &SigningTransactionInput,
    mut separated: Separated,
) -> Result<Separated, Status> {
    let header_and_lists =
        [lent.encoded_header.extent(), lent.last_runtime_upgrade_proof_nodes.extent()];
    separated = admission::check_borrowed_slices(extents, &header_and_lists, separated)?;
    // SAFETY: the descriptor extent is admitted, and the caller lends its slices.
    let nodes = unsafe {
        UnalignedElements::try_new(
            lent.last_runtime_upgrade_proof_nodes.ptr,
            lent.last_runtime_upgrade_proof_nodes.len,
        )
    }
    .map_err(Status::extent)?;
    for node in nodes {
        separated = admission::check_one_borrowed(extents, node.extent(), separated)?;
    }
    let calls = lent.preimage_calls;
    separated =
        admission::check_one_borrowed(extents, Extent::elements(calls.ptr, calls.len), separated)?;
    // SAFETY: the input extent is admitted, and the caller lends its inputs.
    let inputs =
        unsafe { UnalignedElements::try_new(calls.ptr, calls.len) }.map_err(Status::extent)?;
    for preimage in inputs {
        separated = admission::check_borrowed_slices(
            extents,
            &[preimage.envelope.extent(), preimage.call.extent()],
            separated,
        )?;
    }
    Ok(separated)
}

/// The inputs `calls` lends: aligned for an input, each with an envelope and a call.
///
/// # Safety
///
/// The inputs and their envelopes and calls, when there are any, are readable for the call, and
/// their extents were admitted.
unsafe fn preimages_of<'call>(
    calls: CallPreimageInputSlice,
) -> Result<&'call [CallPreimageInput], Status> {
    // SAFETY: the caller lends the inputs for the call.
    let preimages = unsafe { admission::admitted_slice(calls.ptr, calls.len) }?;
    for preimage in preimages {
        // SAFETY: the caller guarantees each envelope is readable.
        let envelope = unsafe { admission::input(preimage.envelope) }?;
        // SAFETY: the caller guarantees each call is readable.
        let call = unsafe { admission::input(preimage.call) }?;
        if envelope.is_empty() || call.is_empty() {
            return Err(Status::InvalidArgument);
        }
    }
    Ok(preimages)
}

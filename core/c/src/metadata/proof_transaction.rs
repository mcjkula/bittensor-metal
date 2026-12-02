//! The exports that read a proof transaction handle.
//!
//! They read the fields its proof's digest commits to, its extrinsic metadata, its call,
//! extension and implicit values and the walk of its extensions, and start the value and type
//! path cursors on it.

use core::mem::offset_of;
use core::ptr::{self, NonNull};

use metadata::decode::QueryError;
use metadata::registry::TypeId;
use metadata::registry::path::Path;

use crate::admission;
use crate::metadata::cursor::{
    self, ExtensionWalk, ProofExtensionCursor, ProofTransactionValueWalk, TypePathCursor,
    TypePathWalk, ValueCursor,
};
use crate::metadata::handle::{self, AdmittedProofTransaction, ProofTransaction};
use crate::metadata::open;
use crate::range::{Extent, Separated, SingleCheck};
use crate::slice::{self, Slice};
use crate::status::Status;

/// Whether addresses are 64 bits wide; the header has a 64-bit and a 32-bit layout.
const WIDE: bool = size_of::<usize>() == size_of::<u64>();

/// Bytes after the type ids of an extrinsic metadata up to the alignment of its count, kept
/// zero.
const ID_GAP: usize = if WIDE { 4 } else { 0 };

/// Bytes after the version of an extrinsic metadata up to its alignment, kept zero.
const VERSION_TAIL: usize = size_of::<usize>() - size_of::<u8>();

/// `BITTENSOR_METAL_TRUE`.
const TRUE: u8 = 1;

/// `BITTENSOR_METAL_FALSE`.
const FALSE: u8 = 0;

/// The source byte of a value cursor over the call.
const CALL_SOURCE: u8 = 0;

/// The source byte of a value cursor over an explicit extension value.
const EXTENSION_SOURCE: u8 = 1;

/// The source byte of a value cursor over an implicit extension value.
const IMPLICIT_SOURCE: u8 = 2;

/// The header's `BittensorMetalMetadataProofTransactionExtrinsicMetadata`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ProofTransactionExtrinsicMetadata {
    /// Type of the address.
    pub address_type_id: u32,
    /// Type of the call.
    pub call_type_id: u32,
    /// Type of the signature.
    pub signature_type_id: u32,
    /// The bytes up to the alignment of the count, which the export leaves as they were.
    pub gap: [u8; ID_GAP],
    /// Number of transaction extensions.
    pub extension_count: usize,
    /// Extrinsic version.
    pub version: u8,
    /// The bytes up to the alignment, which the export leaves as they were.
    pub tail: [u8; VERSION_TAIL],
}

const _: () = assert!(
    size_of::<ProofTransactionExtrinsicMetadata>() == if WIDE { 32 } else { 20 }
        && align_of::<ProofTransactionExtrinsicMetadata>() == align_of::<usize>(),
    "BittensorMetalMetadataProofTransactionExtrinsicMetadata layout",
);

/// The header's `BittensorMetalMetadataProofTransactionExtension`: one extension's identifier,
/// values and types.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct ProofTransactionExtension {
    /// Identifier of the extension.
    pub identifier: Slice,
    /// Its explicit value.
    pub extension: Slice,
    /// Its implicit value.
    pub implicit: Slice,
    /// Type of its explicit value.
    pub extension_type_id: u32,
    /// Type of its implicit value.
    pub implicit_type_id: u32,
}

const _: () = assert!(
    size_of::<ProofTransactionExtension>() == 3 * size_of::<Slice>() + 2 * size_of::<u32>()
        && align_of::<ProofTransactionExtension>() == align_of::<usize>(),
    "BittensorMetalMetadataProofTransactionExtension layout",
);

/// Which part of a proof transaction a value cursor reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartSource {
    /// The call.
    Call,
    /// An extension's explicit value.
    Extension,
    /// An extension's implicit value.
    Implicit,
}

/// The part of a proof transaction a value cursor reads: its source and, for an extension's
/// value, the extension.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct TransactionPart {
    /// The source.
    source: PartSource,
    /// The extension, zero for the call.
    extension_index: u32,
}

impl TransactionPart {
    /// The call.
    const CALL: Self = Self { source: PartSource::Call, extension_index: 0 };

    /// The part a value cursor stores as `source` and `extension_index`, or `None` for a source
    /// byte no start writes.
    pub(crate) const fn try_from_bytes(source: u8, extension_index: u32) -> Option<Self> {
        let source = match source {
            CALL_SOURCE => PartSource::Call,
            EXTENSION_SOURCE => PartSource::Extension,
            IMPLICIT_SOURCE => PartSource::Implicit,
            _ => return None,
        };
        Some(Self { source, extension_index })
    }

    /// Returns the source byte a value cursor stores.
    pub(crate) const fn source_byte(self) -> u8 {
        match self.source {
            PartSource::Call => CALL_SOURCE,
            PartSource::Extension => EXTENSION_SOURCE,
            PartSource::Implicit => IMPLICIT_SOURCE,
        }
    }

    /// Returns the extension, zero for the call.
    pub(crate) const fn extension_index(self) -> u32 {
        self.extension_index
    }

    /// Returns the bytes of the part: a call part names extension zero, and an extension part
    /// names an extension of the transaction.
    ///
    /// # Safety
    ///
    /// The proof transaction's buffers stay as the init export left them.
    pub(crate) unsafe fn bytes<'bytes>(
        self,
        bound: &AdmittedProofTransaction,
    ) -> Result<&'bytes [u8], Status> {
        let Ok(index) = usize::try_from(self.extension_index) else {
            return Err(Status::InvalidArgument);
        };
        if self.source == PartSource::Call {
            if index != 0 {
                return Err(Status::InvalidArgument);
            }
            // SAFETY: the caller guarantees the call stays readable and unchanged.
            return unsafe { admission::input(bound.call()) };
        }
        let part = if self.source == PartSource::Implicit {
            metadata::proof::parts::ExtensionPart::Implicit
        } else {
            metadata::proof::parts::ExtensionPart::Explicit
        };
        // SAFETY: the caller guarantees the proof transaction buffers stay as init left them.
        let Ok((_, bytes)) = unsafe { bound.extension_value_at(index, part) }? else {
            return Err(Status::InvalidArgument);
        };
        Ok(bytes)
    }

    /// The value of the extension at `index` that `source` names; an index wider than the 32
    /// bits a cursor stores is an invalid argument.
    fn of(source: PartSource, index: usize) -> Result<Self, Status> {
        let Ok(extension_index) = u32::try_from(index) else {
            return Err(Status::InvalidArgument);
        };
        Ok(Self { source, extension_index })
    }
}

/// The part a value cursor starts on, as the export names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PartStart {
    /// The call.
    Call,
    /// The explicit value of the extension at this index.
    Extension(usize),
    /// The implicit value of the extension at this index.
    Implicit(usize),
}

impl ProofTransactionExtension {
    /// The extension a finished walk writes: every slice null and every type zero.
    const EMPTY: Self = Self {
        identifier: Slice { ptr: ptr::null(), len: 0 },
        extension: Slice { ptr: ptr::null(), len: 0 },
        implicit: Slice { ptr: ptr::null(), len: 0 },
        extension_type_id: 0,
        implicit_type_id: 0,
    };
}

/// Writes the runtime name the proof of `transaction` commits to, to `out_spec_name`.
///
/// # Safety
///
/// `transaction`, when not null, is a handle `bittensor_metal_metadata_proof_transaction_init`
/// wrote, whose buffers are unchanged; `out_spec_name`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_spec_name(
    transaction: Option<NonNull<ProofTransaction>>,
    out_spec_name: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend_bytes(transaction, out_spec_name, AdmittedProofTransaction::spec_name)
    })
}

/// Writes the runtime version the proof of `transaction` commits to, to `out_spec_version`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_spec_version(
    transaction: Option<NonNull<ProofTransaction>>,
    out_spec_version: Option<NonNull<u32>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(transaction, out_spec_version, AdmittedProofTransaction::spec_version)
    })
}

/// Writes the SS58 address prefix the proof of `transaction` commits to, to
/// `out_base58_prefix`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_base58_prefix(
    transaction: Option<NonNull<ProofTransaction>>,
    out_base58_prefix: Option<NonNull<u16>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(transaction, out_base58_prefix, AdmittedProofTransaction::base58_prefix)
    })
}

/// Writes the token decimals the proof of `transaction` commits to, to `out_decimals`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_decimals(
    transaction: Option<NonNull<ProofTransaction>>,
    out_decimals: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        report(transaction, out_decimals, AdmittedProofTransaction::decimals)
    })
}

/// Writes the token symbol the proof of `transaction` commits to, to `out_token_symbol`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_token_symbol(
    transaction: Option<NonNull<ProofTransaction>>,
    out_token_symbol: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend_bytes(transaction, out_token_symbol, AdmittedProofTransaction::token_symbol)
    })
}

/// Writes the extrinsic metadata the proof of `transaction` records to
/// `out_extrinsic_metadata`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
    transaction: Option<NonNull<ProofTransaction>>,
    out_extrinsic_metadata: Option<NonNull<ProofTransactionExtrinsicMetadata>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extrinsic_metadata(transaction, out_extrinsic_metadata) })
}

/// Lends the call of `transaction` in `out_call`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_call(
    transaction: Option<NonNull<ProofTransaction>>,
    output_call: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { lend(transaction, output_call, AdmittedProofTransaction::call) })
}

/// Lends the explicit extension values of `transaction` in `output_extension`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_extension(
    transaction: Option<NonNull<ProofTransaction>>,
    output_extension: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend(transaction, output_extension, AdmittedProofTransaction::extension)
    })
}

/// Lends the implicit extension values of `transaction` in `output_implicit`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_implicit(
    transaction: Option<NonNull<ProofTransaction>>,
    output_implicit: Option<NonNull<Slice>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        lend(transaction, output_implicit, AdmittedProofTransaction::implicit)
    })
}

/// Starts `out_cursor` at the first extension of `transaction`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`], with `out_cursor` for the
/// output.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_extension_cursor_init(
    transaction: Option<NonNull<ProofTransaction>>,
    out_cursor: Option<NonNull<ProofExtensionCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_cursor_init(transaction, out_cursor) })
}

/// Writes the next extension of `cursor` to `out_extension`, and whether there was one to
/// `out_has_value`.
///
/// # Safety
///
/// `cursor`, when not null and aligned, is a cursor the init export wrote, whose transaction is
/// unchanged; the out-parameters, when not null, are valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_extension_cursor_next(
    cursor: Option<NonNull<ProofExtensionCursor>>,
    out_extension: Option<NonNull<ProofTransactionExtension>>,
    out_has_value: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { extension_cursor_next(cursor, out_extension, out_has_value) })
}

/// Starts `out_cursor` on the call of `transaction`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
    transaction: Option<NonNull<ProofTransaction>>,
    out_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { value_cursor_init(transaction, PartStart::Call, out_cursor) })
}

/// Starts `out_cursor` on the explicit value of the extension `extension_index` of
/// `transaction`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(
    transaction: Option<NonNull<ProofTransaction>>,
    extension_index: usize,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        value_cursor_init(transaction, PartStart::Extension(extension_index), output_cursor)
    })
}

/// Starts `output_cursor` on the implicit value of the extension `extension_index` of
/// `transaction`.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init(
    transaction: Option<NonNull<ProofTransaction>>,
    extension_index: usize,
    output_cursor: Option<NonNull<ValueCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        value_cursor_init(transaction, PartStart::Implicit(extension_index), output_cursor)
    })
}

/// Starts `out_cursor` at the first segment of the path of `type_id`, a type the proof of
/// `transaction` holds.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_init`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(
    transaction: Option<NonNull<ProofTransaction>>,
    type_id: u32,
    out_cursor: Option<NonNull<TypePathCursor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { type_path_init(transaction, TypeId::new(type_id), out_cursor) })
}

/// The status of a failed path lookup in a proof.
pub(crate) const fn proof_path_status(failure: QueryError) -> Status {
    match failure {
        QueryError::UnknownType => Status::MetadataProofIncomplete,
        QueryError::Malformed => Status::RuntimeEncodeMismatch,
    }
}

/// Admits a proof transaction handle with the writable buffers of a call.
///
/// # Safety
///
/// `carrier`, when not null and aligned, addresses a workspace that
/// `bittensor_metal_metadata_proof_transaction_init` filled.
#[inline]
pub(crate) unsafe fn admitted_transaction<const WRITABLE: usize>(
    carrier: Option<NonNull<ProofTransaction>>,
    writable: [Extent; WRITABLE],
) -> Result<(AdmittedProofTransaction, Separated), Status> {
    // SAFETY: the caller's guarantee passes on.
    unsafe { admitted_transaction_slices(carrier, &writable) }
}

/// Admits a proof transaction handle with one writable extent without staging `[Extent; 1]` or
/// `[Extent; 5]` on the stack.
///
/// # Safety
///
/// As [`admitted_transaction`].
// reason: stack-frame barrier keeping 1-output proof transaction admission out of getter and
// cursor init frames on Cortex-M33.
#[inline(never)]
pub(crate) unsafe fn admitted_transaction_one(
    carrier: Option<NonNull<ProofTransaction>>,
    writable: Extent,
) -> Result<(AdmittedProofTransaction, Separated), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_proof_transaction(carrier) }?;
    let check = SingleCheck::new(writable).map_err(Status::ranges)?;
    let check = check
        .without(bound.workspace())
        .and_then(|next| next.without(bound.proof().extent()))
        .and_then(|next| next.without(bound.call().extent()))
        .map_err(Status::ranges)?;
    let separated = check
        .without(bound.extension().extent())
        .and_then(|next| next.without(bound.implicit().extent()))
        .map(SingleCheck::finish)
        .map_err(Status::ranges)?;
    Ok((bound, separated))
}

/// Admits a proof transaction handle with `writable` buffers from a slice.
///
/// # Safety
///
/// As [`admitted_transaction`].
// reason: one slice implementation replaces three const-generic copies (542 bytes of
// Cortex-M33 PR1 link code).
#[inline(never)]
pub(crate) unsafe fn admitted_transaction_slices(
    carrier: Option<NonNull<ProofTransaction>>,
    writable: &[Extent],
) -> Result<(AdmittedProofTransaction, Separated), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_proof_transaction(carrier) }?;
    let separated = admission::validate_writable(writable)?;
    let separated = bound.separate_retained(writable, separated)?;
    Ok((bound, separated))
}

/// Writes what `field` reads from an admitted proof transaction to an out-parameter whose
/// admission failures map to invalid argument.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
unsafe fn report<T, F: FnOnce(&AdmittedProofTransaction) -> T>(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<T>>,
    field: F,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = admission::admitted(output)?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, field(&bound)) };
    Ok(())
}

/// Lends what `field` reads from an admitted proof transaction in a slice out-parameter.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
unsafe fn lend<F: FnOnce(&AdmittedProofTransaction) -> Slice>(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<Slice>>,
    field: F,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let lent = field(&bound);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, lent) };
    Ok(())
}

/// Lends the proof bytes `field` reads from an admitted proof transaction in a slice
/// out-parameter.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_spec_name`].
unsafe fn lend_bytes<'call>(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<Slice>>,
    field: unsafe fn(&AdmittedProofTransaction) -> Result<&'call [u8], Status>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: the handle is admitted and its proof stays as init left it.
    let bytes = unsafe { field(&bound) }?;
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { admission::put(output, lent(bytes)) };
    Ok(())
}

/// Writes the extrinsic metadata of a proof transaction.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extrinsic_metadata`].
unsafe fn extrinsic_metadata(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<ProofTransactionExtrinsicMetadata>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let Ok(count) = usize::try_from(bound.extension_count()) else {
        return Err(Status::InvalidArgument);
    };
    // Write field by field so struct padding keeps what the caller left there.
    let address_field =
        field(output, offset_of!(ProofTransactionExtrinsicMetadata, address_type_id));
    // SAFETY: the out-parameter is admitted aligned and separated from every buffer, and the
    // field is one of its `u32` fields.
    unsafe { admission::put(address_field, bound.address_ty().get()) };
    let call_field = field(output, offset_of!(ProofTransactionExtrinsicMetadata, call_type_id));
    // SAFETY: as above.
    unsafe { admission::put(call_field, bound.call_ty().get()) };
    let signature_field =
        field(output, offset_of!(ProofTransactionExtrinsicMetadata, signature_type_id));
    // SAFETY: as above.
    unsafe { admission::put(signature_field, bound.signature_ty().get()) };
    let count_field = field(output, offset_of!(ProofTransactionExtrinsicMetadata, extension_count));
    // SAFETY: as above, for its `usize` field.
    unsafe { admission::put(count_field, count) };
    let version_field = field(output, offset_of!(ProofTransactionExtrinsicMetadata, version));
    // SAFETY: as above, for its `u8` field.
    unsafe { admission::put(version_field, bound.extrinsic_version()) };
    Ok(())
}

/// Starts a walk of a proof transaction's extensions.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_init`].
unsafe fn extension_cursor_init(
    carrier: Option<NonNull<ProofTransaction>>,
    output: Option<NonNull<ProofExtensionCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    // SAFETY: `aligned` checked the carrier's alignment and extent; the caller guarantees it is
    // writable and separated from every buffer.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `ProofExtensionCursor` holds `ExtensionWalk` at alignment 8 and `out` is aligned
    // and writable.
    unsafe {
        output.cast::<ExtensionWalk>().write(ExtensionWalk::new(bound.address()));
    }
    Ok(())
}

/// Steps a walk of a proof transaction's extensions.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_extension_cursor_next`].
unsafe fn extension_cursor_next(
    cursor: Option<NonNull<ProofExtensionCursor>>,
    out_extension: Option<NonNull<ProofTransactionExtension>>,
    out_has_value: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let carrier = slice::aligned(cursor).map_err(Status::pointer)?;
    // SAFETY: the carrier is admitted aligned and readable; every field of the walk takes every
    // bit pattern.
    let state = unsafe { carrier.cast::<ExtensionWalk>().read() };
    if state.tag() != cursor::PROOF_EXTENSION_TAG {
        return Err(Status::InvalidArgument);
    }
    let writable =
        [Extent::pointee(cursor), Extent::pointee(out_extension), Extent::pointee(out_has_value)];
    let owner = NonNull::new(state.transaction().cast_mut()).map(NonNull::cast);
    // SAFETY: the caller guarantees the walk's handle is one the init export wrote.
    let (bound, _) = unsafe { admitted_transaction(owner, writable) }?;
    let extension_out = slice::aligned(out_extension).map_err(Status::pointer)?;
    let has_value = admission::admitted(out_has_value)?;
    let count = bound.extension_count();
    if state.index() > count {
        return Err(Status::InvalidArgument);
    }
    if state.index() == count {
        // SAFETY: the out-parameters are admitted and separated from every buffer.
        unsafe { extension_out.write(ProofTransactionExtension::EMPTY) };
        // SAFETY: as above.
        unsafe { admission::put(has_value, FALSE) };
        return Ok(());
    }
    let Ok(index) = usize::try_from(state.index()) else { return Err(Status::InvalidArgument) };
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let proof = unsafe { admission::input(bound.proof()) }?;
    // SAFETY: as above.
    let extension = unsafe { admission::input(bound.extension()) }?;
    // SAFETY: as above.
    let implicit = unsafe { admission::input(bound.implicit()) }?;
    // SAFETY: as above.
    let workspace = unsafe { bound.proof_workspace_bytes() }?;
    let item = metadata::proof::parts::extension_at(
        proof,
        extension,
        implicit,
        workspace,
        bound.verified(),
        index,
    )
    .map_err(open::proof_status)?;
    let next = state.index().checked_add(1).ok_or(Status::InvalidArgument)?;
    // SAFETY: `extension_out` is admitted aligned, writable and separated.
    unsafe { write_extension(extension_out, &item) };
    // SAFETY: as above.
    unsafe { admission::put(has_value, TRUE) };
    // SAFETY: the carrier is admitted aligned, separated from every buffer and writable.
    unsafe { carrier.cast::<ExtensionWalk>().write(state.at(next)) };
    Ok(())
}

/// Writes `item` field by field into `extension_out` without staging a full
/// [`ProofTransactionExtension`] on the stack.
///
/// # Safety
///
/// `extension_out` is admitted aligned, writable and separated from `item`'s borrowed buffers.
#[inline]
pub(crate) unsafe fn write_extension(
    extension_out: NonNull<ProofTransactionExtension>,
    item: &metadata::proof::parts::TransactionExtension<'_>,
) {
    let output = extension_out.as_ptr();
    // SAFETY: `extension_out` is admitted aligned, writable and separated.
    let identifier = unsafe { &raw mut (*output).identifier };
    // SAFETY: as above.
    unsafe { identifier.write(lent(item.identifier)) };
    // SAFETY: as above.
    let extension = unsafe { &raw mut (*output).extension };
    // SAFETY: as above.
    unsafe { extension.write(lent(item.explicit)) };
    // SAFETY: as above.
    let implicit = unsafe { &raw mut (*output).implicit };
    // SAFETY: as above.
    unsafe { implicit.write(lent(item.implicit)) };
    // SAFETY: as above.
    let extension_type_id = unsafe { &raw mut (*output).extension_type_id };
    // SAFETY: as above.
    unsafe { extension_type_id.write(item.explicit_type_id.get()) };
    // SAFETY: as above.
    let implicit_type_id = unsafe { &raw mut (*output).implicit_type_id };
    // SAFETY: as above.
    unsafe { implicit_type_id.write(item.implicit_type_id.get()) };
}

/// Starts a value cursor on a part of a proof transaction.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_value_cursor_call_init`].
unsafe fn value_cursor_init(
    carrier: Option<NonNull<ProofTransaction>>,
    start: PartStart,
    output: Option<NonNull<ValueCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let (part, type_id, source) = match start {
        PartStart::Call => {
            // SAFETY: the handle is admitted and its call stays as init left it.
            let call = unsafe { admission::input(bound.call()) }?;
            (TransactionPart::CALL, bound.call_ty(), call)
        }
        PartStart::Extension(index) | PartStart::Implicit(index) => {
            let (part_kind, source_kind) = match start {
                PartStart::Implicit(_) => {
                    (metadata::proof::parts::ExtensionPart::Implicit, PartSource::Implicit)
                }
                PartStart::Extension(_) | PartStart::Call => {
                    (metadata::proof::parts::ExtensionPart::Explicit, PartSource::Extension)
                }
            };
            // SAFETY: the handle is admitted and its buffers stay as init left them.
            let Ok((ty, value)) = unsafe { bound.extension_value_at(index, part_kind) }? else {
                return Err(Status::InvalidArgument);
            };
            let part = TransactionPart::of(source_kind, index)?;
            (part, ty, value)
        }
    };
    // SAFETY: `aligned` checked the carrier's alignment, which the state's does not exceed, and
    // its extent, which holds the state; the caller guarantees it is writable.
    unsafe {
        ProofTransactionValueWalk::write_start(
            output,
            bound.address(),
            bound.ownership(),
            &part,
            source,
            type_id,
        );
    }
    Ok(())
}

/// Starts a type path walk over a type of a proof transaction.
///
/// # Safety
///
/// As [`bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init`].
unsafe fn type_path_init(
    carrier: Option<NonNull<ProofTransaction>>,
    type_id: TypeId,
    output: Option<NonNull<TypePathCursor>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let (bound, _) = unsafe { admitted_transaction_one(carrier, Extent::pointee(output)) }?;
    // SAFETY: the handle is admitted and its buffers stay as init left them.
    let leaf_view = unsafe { bound.leaf_view() }?;
    let _: Path<'_> = leaf_view.path(type_id).map_err(proof_path_status)?;
    let output = slice::aligned(output).map_err(Status::pointer)?;
    let walk = TypePathWalk::new(bound.address(), cursor::PROOF_TRANSACTION_TYPE_PATH_TAG, type_id);
    // SAFETY: `aligned` checked the carrier's alignment and extent; the caller guarantees it is
    // writable and separated from every buffer.
    unsafe {
        output.write_bytes(0, 1);
    }
    // SAFETY: `TypePathCursor` holds `TypePathWalk` at alignment 8 and `out` is aligned and
    // writable.
    unsafe {
        output.cast::<TypePathWalk>().write(walk);
    }
    Ok(())
}

/// The field `offset` bytes into the extrinsic metadata `out` addresses.
fn field<T>(output: NonNull<ProofTransactionExtrinsicMetadata>, offset: usize) -> NonNull<T> {
    output.cast::<u8>().map_addr(|address| address.saturating_add(offset)).cast()
}

/// The slice that lends `bytes` to the caller.
const fn lent(bytes: &[u8]) -> Slice {
    Slice { ptr: bytes.as_ptr(), len: bytes.len() }
}

#[cfg(test)]
mod tests {
    extern crate alloc;
    extern crate std;

    use alloc::vec::Vec;
    use core::num::NonZero;
    use core::slice;
    use std::sync;

    use metadata::proof::parts::Parts;
    use metadata::proof::{verify, wire};
    use metadata::registry::reference;
    use scale::compact;
    use vectors::metadata_proof;

    use super::*;
    use crate::metadata::node::{self, CursorNode, CursorNodeMutSlice};
    use crate::metadata::tests::{self, Carrier};
    use crate::metadata::{path, value};
    use crate::slice::MutSlice;

    /// The extensions of the transaction vector.
    const EXTENSIONS: usize = 13;

    /// The nodes of the transaction vector's call.
    const CALL_NODES: usize = 38;

    /// The extrinsic version the transaction vector's proof records.
    const EXTRINSIC_VERSION: u8 = 4;

    /// The runtime version the transaction vector's proof commits to.
    const SPEC_VERSION: u32 = 419;

    /// The SS58 prefix the transaction vector's proof commits to.
    const SS58_PREFIX: u16 = 42;

    /// The token decimals the transaction vector's proof commits to.
    const DECIMALS: u8 = 9;

    /// The path of the account id the transaction vector's call holds.
    const ACCOUNT_PATH: [&[u8]; 3] = [b"sp_core", b"crypto", b"AccountId32"];

    /// The depth of that account id in the call.
    const ACCOUNT_DEPTH: u8 = 3;

    /// Nodes a batch step of the call writes.
    const BATCH: usize = 4;

    /// Offset of the source part in a proof transaction value cursor, after the tag and the
    /// extension index.
    const PART: usize = 3 * size_of::<u32>();

    /// Offset of the extension index in a proof transaction value cursor, after the tag.
    const EXTENSION_INDEX: usize = 2 * size_of::<u32>();

    /// Offset of the transaction address in a proof transaction value cursor, after the part,
    /// its gap and the ownership address.
    const VALUE_OWNER: usize = PART + size_of::<u32>() + size_of::<usize>();

    /// Tag of a reference to a type of the proof.
    const PER_ID: u8 = 22;

    /// Bytes of the metadata digest an enabled `CheckMetadataHash` adds to the implicit value.
    const DIGEST: usize = 32;

    /// The owner byte of a consumed proof.
    const CONSUMED_OWNER: u8 = 2;

    /// What init leaves in the size output when it fails.
    const UNREPORTED: usize = 0xA5;

    /// An export that lends one part of a proof transaction.
    type Lender =
        unsafe extern "C" fn(Option<NonNull<ProofTransaction>>, Option<NonNull<Slice>>) -> Status;

    /// An export that starts a value cursor on one extension value of a proof transaction.
    type ExtensionStart = unsafe extern "C" fn(
        Option<NonNull<ProofTransaction>>,
        usize,
        Option<NonNull<ValueCursor>>,
    ) -> Status;

    /// The transaction of the transaction vector, opened once per process.
    #[expect(
        clippy::disallowed_types,
        reason = "made once per test process and only read; its handles stay at its address"
    )]
    static VECTOR: sync::OnceLock<Bound> = sync::OnceLock::new();

    /// A proof transaction handle in a workspace the fixture owns, with the bytes it verified.
    #[derive(Debug)]
    pub(crate) struct Bound {
        /// The proof, the call and the extension and implicit values.
        values: [Vec<u8>; 4],
        /// The workspace, in words for the handle's alignment.
        workspace: Vec<u64>,
        /// Bytes of the workspace the transaction took.
        len: usize,
    }

    impl Bound {
        /// The transaction of the transaction vector, opened once per process and lent to every
        /// test that only reads it. The handle is bound to its address, and the static never
        /// moves.
        pub(crate) fn shared() -> &'static Self {
            VECTOR.get_or_init(Self::vector)
        }

        /// The transaction of the transaction vector.
        pub(crate) fn vector() -> Self {
            let (status, bound) = Self::open(vector_values());
            assert_eq!(status, Status::Ok);
            bound
        }

        /// Opens `values` and returns the init status.
        pub(crate) fn open(values: [Vec<u8>; 4]) -> (Status, Self) {
            let parts = Parts::workspace_len(&values[0]).unwrap();
            let len = handle::PROOF_TRANSACTION_HANDLE_BYTES
                .checked_add(1)
                .and_then(|len| len.checked_add(parts));
            let len = len.unwrap();
            let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
            let [proof, call, extension, implicit] = &values;
            let (mut required, mut handle) = (0_usize, None);
            // SAFETY: every buffer outlives the call.
            let status = unsafe {
                open::bittensor_metal_metadata_proof_transaction_init(
                    lent(proof),
                    lent(call),
                    lent(extension),
                    lent(implicit),
                    MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                    Some(NonNull::from(&mut required)),
                    Some(NonNull::from(&mut handle)),
                )
            };
            (status, Self { values, workspace, len })
        }

        /// The handle.
        pub(crate) fn handle(&self) -> Option<NonNull<ProofTransaction>> {
            NonNull::new(self.workspace.as_ptr().cast_mut().cast())
        }

        /// The address of the handle.
        pub(crate) fn address(&self) -> usize {
            self.workspace.as_ptr().addr()
        }

        /// The workspace bytes.
        fn workspace_bytes(&self) -> &[u8] {
            // SAFETY: the words hold at least `len` bytes, and any u64 is eight bytes.
            unsafe { slice::from_raw_parts(self.workspace.as_ptr().cast(), self.len) }
        }
    }

    /// The proof, call, extension and implicit values of the transaction vector.
    pub(crate) fn vector_values() -> [Vec<u8>; 4] {
        let row = metadata_proof::TRANSACTION.rows().next().unwrap();
        ["proof", "call", "extension", "implicit"].map(|name| tests::field(&row, name))
    }

    /// Reads one `T` of `bound` through `export` into an output that starts as `initial`.
    fn read<T>(
        bound: &Bound,
        initial: T,
        export: unsafe extern "C" fn(
            Option<NonNull<ProofTransaction>>,
            Option<NonNull<T>>,
        ) -> Status,
    ) -> (Status, T) {
        let mut output = initial;
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let status = unsafe { export(bound.handle(), Some(NonNull::from(&mut output))) };
        (status, output)
    }

    /// The bytes a slice lends.
    fn bytes_of(lent: Slice) -> &'static [u8] {
        // SAFETY: every slice a test reads lends bytes a fixture of the test owns.
        unsafe { admission::input(lent) }.unwrap()
    }

    /// Takes one value cursor step into `node` and `has_value`.
    fn next(cursor: &mut Carrier, node: &mut CursorNode, has_value: &mut u8) -> Status {
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                cursor.as_ptr(),
                Some(NonNull::from(node)),
                Some(NonNull::from(has_value)),
            )
        }
    }

    /// Reads every segment of the path `cursor` walks.
    fn segments(cursor: &mut Carrier) -> Vec<&'static [u8]> {
        let mut found = Vec::new();
        loop {
            let mut segment = Slice { ptr: ptr::null(), len: 0 };
            let mut has_value = FALSE;
            // SAFETY: every buffer outlives the call; the cursor is one an init wrote.
            let status = unsafe {
                path::bittensor_metal_metadata_type_path_cursor_next(
                    cursor.as_ptr(),
                    Some(NonNull::from(&mut segment)),
                    Some(NonNull::from(&mut has_value)),
                )
            };
            assert_eq!(status, Status::Ok);
            if has_value == FALSE {
                return found;
            }
            found.push(bytes_of(segment));
        }
    }

    /// Starts a type path cursor on `type_id` of `bound`.
    fn path_init(bound: &Bound, type_id: u32, cursor: &mut Carrier) -> Status {
        // SAFETY: every buffer outlives the call; the handle is one init wrote.
        unsafe {
            bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(
                bound.handle(),
                type_id,
                cursor.as_ptr(),
            )
        }
    }

    /// Asserts that a value cursor step rejects `forged` and leaves every output.
    fn expect_invalid_value_cursor(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut node = CursorNode::ZERO;
        let mut has_value = tests::MARKER;
        assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::InvalidArgument);
        assert_eq!((&cursor, has_value), (forged, tests::MARKER));
    }

    /// Asserts that a type path step rejects `forged` and leaves every output.
    fn expect_invalid_path(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut segment = Slice { ptr: ptr::without_provenance(8), len: 0xA5 };
        let mut has_value = tests::MARKER;
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        let status = unsafe {
            path::bittensor_metal_metadata_type_path_cursor_next(
                cursor.as_ptr(),
                Some(NonNull::from(&mut segment)),
                Some(NonNull::from(&mut has_value)),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!((&cursor, segment.len, has_value), (forged, 0xA5, tests::MARKER));
    }

    /// Asserts that an extension step rejects `forged` and leaves every output.
    fn expect_invalid_extension_cursor(forged: &Carrier) {
        let mut cursor = forged.clone();
        let mut row = Carrier::of::<ProofTransactionExtension>(tests::MARKER);
        let mut has_value = tests::MARKER;
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        let status = unsafe {
            bittensor_metal_metadata_proof_transaction_extension_cursor_next(
                cursor.as_ptr(),
                row.as_ptr(),
                Some(NonNull::from(&mut has_value)),
            )
        };
        assert_eq!(status, Status::InvalidArgument);
        assert_eq!((&cursor, has_value), (forged, tests::MARKER));
        assert_eq!(row, Carrier::of::<ProofTransactionExtension>(tests::MARKER));
    }

    /// Steps the extension walk `walk` and returns the status, the extension it wrote, and the
    /// flag.
    fn step_extension(walk: &mut Carrier) -> (Status, Carrier, u8) {
        let mut row = Carrier::of::<ProofTransactionExtension>(tests::MARKER);
        let mut has_value = tests::MARKER;
        // SAFETY: every buffer outlives the call; the cursor is tested as given.
        let status = unsafe {
            bittensor_metal_metadata_proof_transaction_extension_cursor_next(
                walk.as_ptr(),
                row.as_ptr(),
                Some(NonNull::from(&mut has_value)),
            )
        };
        (status, row, has_value)
    }

    /// Walks the explicit and implicit values of extension `index` of `bound`, and the path of
    /// every node's type.
    fn walk_extension_values(bound: &Bound, index: usize) {
        let starts: [ExtensionStart; 2] = [
            bittensor_metal_metadata_proof_transaction_value_cursor_extension_init,
            bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init,
        ];
        for start in starts {
            let mut cursor = Carrier::of::<ValueCursor>(0);
            // SAFETY: the handle is one init wrote; the output is valid for a write.
            assert_eq!(unsafe { start(bound.handle(), index, cursor.as_ptr()) }, Status::Ok);
            loop {
                let (mut node, mut has_node) = (CursorNode::ZERO, FALSE);
                assert_eq!(next(&mut cursor, &mut node, &mut has_node), Status::Ok);
                if has_node == FALSE {
                    break;
                }
                let mut path = Carrier::of::<TypePathCursor>(0);
                assert_eq!(path_init(bound, node.type_id, &mut path), Status::Ok);
                assert!(segments(&mut path).iter().all(|segment| !segment.is_empty()));
            }
        }
    }

    /// Starts a value cursor on the call of `bound`.
    fn call_cursor(bound: &Bound) -> Carrier {
        let mut cursor = Carrier::of::<ValueCursor>(0);
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let status = unsafe {
            bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
                bound.handle(),
                cursor.as_ptr(),
            )
        };
        assert_eq!(status, Status::Ok);
        cursor
    }

    /// The index of the last byte of `bytes`.
    fn last_index(bytes: &[u8]) -> usize {
        bytes.len().checked_sub(1).unwrap()
    }

    /// `bytes` without its last `count` bytes.
    fn without_last(bytes: &[u8], count: usize) -> Vec<u8> {
        Vec::from(&bytes[..bytes.len().checked_sub(count).unwrap()])
    }

    /// The transaction vector with its call, extension and implicit values replaced.
    fn with(call: &[u8], extension: &[u8], implicit: &[u8]) -> [Vec<u8>; 4] {
        let [proof, _, _, _] = vector_values();
        [proof, Vec::from(call), Vec::from(extension), Vec::from(implicit)]
    }

    /// The workspace the transaction vector's proof takes after its handle.
    fn vector_parts() -> usize {
        Parts::workspace_len(&vector_values()[0]).unwrap()
    }

    /// Asserts that init rejects `values` with `expected` and leaves its outputs.
    fn expect_rejected(values: &[Vec<u8>; 4], expected: Status) {
        let parts = Parts::workspace_len(&values[0]).unwrap_or(0).max(vector_parts());
        let len = handle::PROOF_TRANSACTION_HANDLE_BYTES
            .checked_add(1)
            .and_then(|len| len.checked_add(parts));
        let len = len.unwrap();
        let mut workspace = alloc::vec![0_u64; len.div_ceil(size_of::<u64>())];
        let [proof, call, extension, implicit] = values;
        let (mut required, mut handle) = (UNREPORTED, NonNull::new(ptr::without_provenance_mut(8)));
        // SAFETY: every buffer outlives the call.
        let status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                lent(proof),
                lent(call),
                lent(extension),
                lent(implicit),
                MutSlice { ptr: workspace.as_mut_ptr().cast(), len },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!((status, required), (expected, UNREPORTED));
        assert_eq!(handle.map(NonNull::addr).map(NonZero::get), Some(8));
    }

    #[test]
    fn a_proof_transaction_reports_what_its_proof_commits_to() {
        let bound = Bound::shared();
        let version = read(bound, 0, bittensor_metal_metadata_proof_transaction_spec_version);
        assert_eq!(version, (Status::Ok, SPEC_VERSION));
        let prefix = read(bound, 0, bittensor_metal_metadata_proof_transaction_base58_prefix);
        assert_eq!(prefix, (Status::Ok, SS58_PREFIX));
        let decimals = read(bound, 0, bittensor_metal_metadata_proof_transaction_decimals);
        assert_eq!(decimals, (Status::Ok, DECIMALS));
        let empty = Slice { ptr: ptr::null(), len: 0 };
        let (name_status, name) =
            read(bound, empty, bittensor_metal_metadata_proof_transaction_spec_name);
        assert_eq!((name_status, bytes_of(name)), (Status::Ok, &b"node-subtensor"[..]));
        let (symbol_status, symbol) =
            read(bound, empty, bittensor_metal_metadata_proof_transaction_token_symbol);
        assert_eq!((symbol_status, bytes_of(symbol)), (Status::Ok, &b"TAO"[..]));
        let lenders: [Lender; 3] = [
            bittensor_metal_metadata_proof_transaction_call,
            bittensor_metal_metadata_proof_transaction_extension,
            bittensor_metal_metadata_proof_transaction_implicit,
        ];
        // reason: the three lenders lend the call, extension and implicit values, in that order.
        for (lender, value) in lenders.into_iter().zip(&bound.values[1..]) {
            let (lent_status, lent_value) = read(bound, empty, lender);
            let expected = (Status::Ok, value.as_ptr(), value.len());
            assert_eq!((lent_status, lent_value.ptr, lent_value.len), expected);
        }
        let mut extrinsic = Carrier::of::<ProofTransactionExtrinsicMetadata>(tests::MARKER);
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let extrinsic_status = unsafe {
            bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
                bound.handle(),
                extrinsic.as_ptr(),
            )
        };
        assert_eq!(extrinsic_status, Status::Ok);
        let measured = verify::measure(&bound.values[0]).unwrap();
        let extrinsic_types = [
            measured.proof.extrinsic.address_ty,
            measured.proof.extrinsic.call_ty,
            measured.proof.extrinsic.signature_ty,
        ];
        let [
            reference::TypeRef::PerId(address),
            reference::TypeRef::PerId(call),
            reference::TypeRef::PerId(signature),
        ] = extrinsic_types
        else {
            panic!("the extrinsic types are types of the proof");
        };
        let written = extrinsic.as_ptr::<ProofTransactionExtrinsicMetadata>().unwrap();
        // SAFETY: the export wrote every byte of the carrier.
        let written = unsafe { written.read() };
        assert_eq!((written.version, written.extension_count), (EXTRINSIC_VERSION, EXTENSIONS));
        let ids = (written.address_type_id, written.call_type_id, written.signature_type_id);
        assert_eq!(ids, (address, call, signature));
        assert_eq!(
            (written.gap, written.tail),
            ([tests::MARKER; ID_GAP], [tests::MARKER; VERSION_TAIL])
        );
        let mut missing = Carrier::of::<TypePathCursor>(tests::MARKER);
        assert_eq!(path_init(bound, u32::MAX, &mut missing), Status::MetadataProofIncomplete);
        assert_eq!(missing, Carrier::of::<TypePathCursor>(tests::MARKER));
    }

    #[test]
    fn every_byte_a_proof_transaction_retains_rejects_an_output() {
        let bound = Bound::shared();
        let mut sections: Vec<(*const u8, usize)> =
            bound.values.iter().map(|value| (value.as_ptr(), value.len())).collect();
        sections.push((bound.workspace.as_ptr().cast(), bound.len));
        let before = (bound.values.clone(), Vec::from(bound.workspace_bytes()));
        for (start, len) in sections {
            for index in 0..len {
                let output = NonNull::new(start.wrapping_add(index).cast_mut());
                // SAFETY: the output lies in a retained buffer; the export rejects it unwritten.
                let status = unsafe {
                    bittensor_metal_metadata_proof_transaction_decimals(bound.handle(), output)
                };
                assert_eq!(status, Status::OverlappingRanges);
            }
        }
        assert_eq!((bound.values.clone(), Vec::from(bound.workspace_bytes())), before);
    }

    #[test]
    fn proof_transaction_value_cursors_walk_its_call() {
        let bound = Bound::shared();
        let mut cursor = call_cursor(bound);
        let mut copy = cursor.clone();
        let (mut nodes, mut accounts) = (0_usize, 0_usize);
        loop {
            let (mut node, mut has_value) = (CursorNode::ZERO, FALSE);
            let (mut copied, mut copied_has_value) = (CursorNode::ZERO, FALSE);
            assert_eq!(next(&mut cursor, &mut node, &mut has_value), Status::Ok);
            assert_eq!(next(&mut copy, &mut copied, &mut copied_has_value), Status::Ok);
            assert_eq!((has_value, node.type_id), (copied_has_value, copied.type_id));
            if has_value == FALSE {
                break;
            }
            nodes = nodes.checked_add(1).unwrap();
            if node.type_id == 0 {
                assert_eq!((node.value.kind, node.value.child_count), (node::KIND_COMPOSITE, 1));
                assert_eq!(node.depth, ACCOUNT_DEPTH);
                let mut path = Carrier::of::<TypePathCursor>(0);
                assert_eq!(path_init(bound, node.type_id, &mut path), Status::Ok);
                assert_eq!(segments(&mut path), ACCOUNT_PATH);
                accounts = accounts.checked_add(1).unwrap();
            }
        }
        assert_eq!((nodes, accounts), (CALL_NODES, 1));
        let mut skipping = call_cursor(bound);
        let (mut first, mut has_first) = (CursorNode::ZERO, FALSE);
        assert_eq!(next(&mut skipping, &mut first, &mut has_first), Status::Ok);
        let mut skipped = FALSE;
        // SAFETY: every buffer outlives the call; the cursor is one an init wrote.
        let skip = unsafe {
            value::bittensor_metal_metadata_value_cursor_skip(
                skipping.as_ptr(),
                Some(NonNull::from(&mut skipped)),
            )
        };
        assert_eq!((skip, skipped), (Status::Ok, TRUE));
        let mut batched = call_cursor(bound);
        let mut slots = [CursorNode::ZERO; BATCH];
        let (mut written, mut done) = (0_usize, TRUE);
        let room = CursorNodeMutSlice { ptr: slots.as_mut_ptr(), len: BATCH };
        // SAFETY: every buffer outlives the call; the cursor is one an init wrote.
        let batch = unsafe {
            value::bittensor_metal_metadata_value_cursor_next_many(
                batched.as_ptr(),
                room,
                Some(NonNull::from(&mut written)),
                Some(NonNull::from(&mut done)),
            )
        };
        assert_eq!((batch, written, done), (Status::Ok, BATCH, FALSE));
    }

    #[test]
    fn a_proof_transaction_walks_its_extensions_with_their_values_and_paths() {
        let bound = Bound::shared();
        let mut walk = Carrier::of::<ProofExtensionCursor>(tests::MARKER);
        // SAFETY: the handle is one init wrote; the output is valid for a write.
        let status = unsafe {
            bittensor_metal_metadata_proof_transaction_extension_cursor_init(
                bound.handle(),
                walk.as_ptr(),
            )
        };
        assert_eq!(status, Status::Ok);
        let (extension, implicit) = (&bound.values[2], &bound.values[3]);
        let (mut count, mut explicit_offset, mut implicit_offset) = (0_usize, 0_usize, 0_usize);
        let mut identifiers = Vec::new();
        loop {
            let (stepped, mut row, has_value) = step_extension(&mut walk);
            assert_eq!(stepped, Status::Ok);
            if has_value == FALSE {
                assert!(row.bytes().iter().all(|&byte| byte == 0));
                break;
            }
            // SAFETY: the export wrote every byte of the carrier.
            let item = unsafe { row.as_ptr::<ProofTransactionExtension>().unwrap().read() };
            assert_eq!(has_value, TRUE);
            identifiers.push(bytes_of(item.identifier));
            assert_eq!(item.extension.ptr, extension.as_ptr().wrapping_add(explicit_offset));
            assert_eq!(item.implicit.ptr, implicit.as_ptr().wrapping_add(implicit_offset));
            explicit_offset = explicit_offset.checked_add(item.extension.len).unwrap();
            implicit_offset = implicit_offset.checked_add(item.implicit.len).unwrap();
            walk_extension_values(bound, count);
            count = count.checked_add(1).unwrap();
        }
        for identifier in [&b"CheckGenesis"[..], b"CheckMortality", b"CheckNonce"] {
            assert!(identifiers.contains(&identifier));
        }
        assert!(identifiers.iter().all(|identifier| !identifier.is_empty()));
        let walked = (count, explicit_offset, implicit_offset);
        assert_eq!(walked, (EXTENSIONS, extension.len(), implicit.len()));
        let finished = walk.clone();
        let (again, _, has_value) = step_extension(&mut walk);
        assert_eq!((again, has_value, &walk), (Status::Ok, FALSE, &finished));
        for index in [EXTENSIONS, usize::MAX] {
            let mut cursor = Carrier::of::<ValueCursor>(tests::MARKER);
            // SAFETY: as above.
            let started = unsafe {
                bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(
                    bound.handle(),
                    index,
                    cursor.as_ptr(),
                )
            };
            assert_eq!(started, Status::InvalidArgument);
            assert_eq!(cursor, Carrier::of::<ValueCursor>(tests::MARKER));
        }
    }

    #[test]
    fn forged_and_moved_proof_transaction_cursors_are_rejected() {
        let bound = Bound::vector();
        let call = call_cursor(&bound);
        let mut forged = call.clone();
        forged.put::<u32>(EXTENSION_INDEX, 1);
        expect_invalid_value_cursor(&forged);
        let mut forged_part = call.clone();
        forged_part.put::<u8>(PART, 3);
        expect_invalid_value_cursor(&forged_part);
        let mut moved = Carrier::copied(bound.workspace_bytes());
        let moved_address = moved.as_ptr::<u8>().unwrap().expose_provenance().get();
        let mut digest = [tests::MARKER; 32];
        // SAFETY: the moved copy is readable; the export rejects it.
        let digest_status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_digest(
                moved.as_ptr(),
                Some(NonNull::from(&mut digest)),
            )
        };
        assert_eq!((digest_status, digest), (Status::InvalidArgument, [tests::MARKER; 32]));
        let mut untouched = Carrier::of::<ValueCursor>(tests::MARKER);
        // SAFETY: as above.
        let moved_init = unsafe {
            bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
                moved.as_ptr(),
                untouched.as_ptr(),
            )
        };
        assert_eq!(moved_init, Status::InvalidArgument);
        assert_eq!(untouched, Carrier::of::<ValueCursor>(tests::MARKER));
        let mut path = Carrier::of::<TypePathCursor>(0);
        assert_eq!(path_init(&bound, 0, &mut path), Status::Ok);
        // SAFETY: the init wrote a walk to the carrier.
        let path_walk = unsafe { path.as_ptr::<TypePathWalk>().unwrap().read() };
        assert_eq!(path_walk.tag(), cursor::PROOF_TRANSACTION_TYPE_PATH_TAG);
        let mut extensions = Carrier::of::<ProofExtensionCursor>(0);
        // SAFETY: as above.
        let extensions_started = unsafe {
            bittensor_metal_metadata_proof_transaction_extension_cursor_init(
                bound.handle(),
                extensions.as_ptr(),
            )
        };
        assert_eq!(extensions_started, Status::Ok);
        for word in [0, bound.address().checked_add(1).unwrap(), moved_address] {
            let mut forged_path = path.clone();
            forged_path.put::<usize>(0, word);
            expect_invalid_path(&forged_path);
            let mut forged_walk = extensions.clone();
            forged_walk.put::<usize>(0, word);
            expect_invalid_extension_cursor(&forged_walk);
            let mut forged_cursor = call.clone();
            forged_cursor.put::<usize>(VALUE_OWNER, word);
            expect_invalid_value_cursor(&forged_cursor);
        }
        let mut untagged = extensions.clone();
        untagged.put::<u32>(size_of::<usize>(), 0);
        expect_invalid_extension_cursor(&untagged);
    }

    #[test]
    fn a_consumed_proof_transaction_rejects_every_read() {
        let mut bound = Bound::vector();
        let mut call = call_cursor(&bound);
        let owner = bound.workspace.as_mut_ptr().cast::<u8>();
        let owner = owner.wrapping_add(handle::PROOF_TRANSACTION_HANDLE_BYTES);
        // SAFETY: the owner byte lies inside the workspace.
        unsafe { owner.write(CONSUMED_OWNER) };
        let mut node = CursorNode::ZERO;
        let mut has_value = tests::MARKER;
        assert_eq!(next(&mut call, &mut node, &mut has_value), Status::Consumed);
        let decimals = read(&bound, 0, bittensor_metal_metadata_proof_transaction_decimals);
        assert_eq!(decimals.0, Status::Consumed);
        let mut path = Carrier::of::<TypePathCursor>(tests::MARKER);
        assert_eq!(path_init(&bound, 0, &mut path), Status::Consumed);
    }

    #[test]
    fn proof_transaction_rejects_an_overflowing_address_type() {
        let [proof, call, extension, implicit] = vector_values();
        let decoded = wire::decode(&proof).unwrap();
        let encoded = decoded.extrinsic_encoded;
        let offset = encoded.as_ptr().addr().checked_sub(proof.as_ptr().addr()).unwrap();
        let start = offset.checked_add(1).unwrap();
        let (_, after_address) = reference::decode(&encoded[1..]).unwrap();
        let end = start.checked_add(encoded.len() - 1 - after_address.len()).unwrap();
        let mut overflowing = Vec::from(&proof[..start]);
        overflowing.push(PER_ID);
        let mut per_id = [0_u8; 5];
        let per_id_len = compact::encode_into(u128::from(u32::MAX), &mut per_id).unwrap();
        overflowing.extend_from_slice(&per_id[..per_id_len]);
        overflowing.extend_from_slice(&proof[end..]);
        expect_rejected(&[overflowing, call, extension, implicit], Status::MetadataMalformed);
    }

    #[test]
    fn proof_transaction_rejects_incomplete_closure_and_metadata_hash_mutations() {
        let [_, call, extension, implicit] = vector_values();
        let mut wrong_hash = implicit.clone();
        wrong_hash[last_index(&implicit)] ^= 1;
        let mut disabled_extension = extension.clone();
        disabled_extension[last_index(&extension)] = 0;
        let mut disabled_implicit = without_last(&implicit, DIGEST);
        let disabled_last = last_index(&disabled_implicit);
        disabled_implicit[disabled_last] = 0;
        let mut wrong_spec = implicit.clone();
        wrong_spec[0] ^= 1;
        let mut missing_variant = call.clone();
        missing_variant[1] = 0;
        let mut malformed_extension = extension.clone();
        malformed_extension[last_index(&extension)] = 2;
        let mut trailing_extension = extension.clone();
        trailing_extension.push(0);
        let short_implicit = without_last(&implicit, 1);
        let cases: [([&[u8]; 3], Status); 7] = [
            ([&call, &extension, &wrong_hash], Status::MetadataHashMismatch),
            ([&call, &disabled_extension, &disabled_implicit], Status::MetadataProofIncomplete),
            ([&call, &extension, &wrong_spec], Status::RuntimeEncodeMismatch),
            ([&missing_variant, &extension, &implicit], Status::MetadataProofIncomplete),
            ([&call, &malformed_extension, &implicit], Status::MetadataProofIncomplete),
            ([&call, &trailing_extension, &implicit], Status::RuntimeEncodeMismatch),
            ([&call, &extension, &short_implicit], Status::RuntimeEncodeMismatch),
        ];
        for ([case_call, case_extension, case_implicit], expected) in cases {
            expect_rejected(&with(case_call, case_extension, case_implicit), expected);
        }
    }

    #[test]
    fn proof_transaction_rejects_authenticated_disabled_metadata_hash_mode() {
        let row = metadata_proof::EXTERNAL.rows().next().unwrap();
        let [_, _, mut extension, enabled] = vector_values();
        let extension_last = last_index(&extension);
        extension[extension_last] = 0;
        let mut implicit = without_last(&enabled, DIGEST);
        let implicit_last = last_index(&implicit);
        implicit[implicit_last] = 0;
        let values = [tests::field(&row, "proof"), tests::field(&row, "call"), extension, implicit];
        expect_rejected(&values, Status::MetadataHashMismatch);
    }
}

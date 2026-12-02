//! The signing payload, signing message, transaction extension and extrinsic writers, and the
//! mirrors of the header's transaction extension carriers.

use core::ptr::NonNull;

use crypto::secp256k1::ecdsa;
use crypto::{ed25519, sr25519};
use metadata::registry::wire::ViewError;
use runtime::extrinsic::encoding;
use runtime::extrinsic::extensions::{self, Encoded, IdentifiedExtension, IdentifiedExtensions};
use runtime::extrinsic::message::{self, MessageError, PayloadError};
use runtime::extrinsic::signed::{self, Address, BareError, EncodeError, MultiSignature};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::EcdsaSignature;
use crate::crypto::ed25519::Ed25519Signature;
use crate::crypto::sr25519::Sr25519Signature;
use crate::metadata::handle::{self, Metadata};
use crate::metadata::query;
use crate::range::Extent;
use crate::runtime::{RuntimeTransaction, Written};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// The header's `BittensorMetalRuntimeTransactionExtension`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeTransactionExtension {
    /// The extension's identifier.
    pub identifier: Slice,
    /// Its explicit value.
    pub extension: Slice,
    /// Its implicit value.
    pub implicit: Slice,
}

/// The header's `BittensorMetalRuntimeTransactionExtensionSlice`.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RuntimeTransactionExtensionSlice {
    /// The first value; null when `len` is zero.
    pub ptr: *const RuntimeTransactionExtension,
    /// The count of values.
    pub len: usize,
}

const _: () = assert!(
    size_of::<RuntimeTransactionExtension>() == 3 * size_of::<Slice>()
        && size_of::<RuntimeTransactionExtensionSlice>() == 2 * size_of::<usize>(),
    "runtime transaction extension carrier layouts",
);

/// `BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_ED25519`.
pub const SIGNATURE_SCHEME_ED25519: u8 = 0;

/// `BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_SR25519`.
pub const SIGNATURE_SCHEME_SR25519: u8 = 1;

/// `BITTENSOR_METAL_RUNTIME_SIGNATURE_SCHEME_ECDSA`.
pub const SIGNATURE_SCHEME_ECDSA: u8 = 2;

/// The account and the signature bytes of a signed extrinsic a caller lends.
#[derive(Debug, Clone, Copy)]
struct LentSigner {
    /// The account.
    account_id: Option<NonNull<AccountId32>>,
    /// The signature, whose length the export knows.
    signature: Option<NonNull<u8>>,
}

/// The two outputs of the transaction extensions and their written lengths.
#[derive(Debug, Clone, Copy)]
struct ExtensionOutputs {
    /// The explicit values.
    extension: MutSlice,
    /// Their written length.
    extension_written: Option<NonNull<usize>>,
    /// The implicit values.
    implicit: MutSlice,
    /// Their written length.
    implicit_written: Option<NonNull<usize>>,
}

/// The extension values a caller lends, each read as the bytes its slices lend.
#[derive(Debug, Clone, Copy)]
struct LentExtensions<'call> {
    /// The values.
    values: &'call [RuntimeTransactionExtension],
}

impl<'call> IdentifiedExtensions<'call> for LentExtensions<'call> {
    fn count(&self) -> usize {
        self.values.len()
    }

    fn at(&self, index: usize) -> Option<IdentifiedExtension<'call>> {
        let value = self.values.get(index)?;
        // SAFETY: the export admitted every value's slices, read each once already, and the
        // caller lends their bytes for the call.
        let parts = unsafe { lent_value(value) }.ok()?;
        Some(parts)
    }
}

/// Writes the signing payload of a transaction: the call, then its extension and implicit
/// values, once they fit the metadata.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `call`, `extension` and `implicit` lend readable bytes; `out`
/// lends its bytes for writing; `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signing_payload_encode(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    extension: Slice,
    implicit: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        payload_encode(
            metadata,
            &RuntimeTransaction { call, extension, implicit },
            output,
            output_written,
        )
    })
}

/// Writes the signing message of a payload: the payload when it holds at most 256 bytes, its
/// BLAKE2b-256 otherwise.
///
/// # Safety
///
/// `payload` lends readable bytes; `out` lends its bytes for writing; `out_written`, when not
/// null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signing_message_encode(
    payload: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { message_encode(payload, output, out_written) })
}

/// Writes the signing message of a transaction once its call and values fit the metadata.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signing_payload_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_transaction_signing_message_encode(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    extension: Slice,
    implicit: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        transaction_message_encode(
            metadata,
            &RuntimeTransaction { call, extension, implicit },
            output,
            output_written,
        )
    })
}

/// Writes the bare extrinsic of a call.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `call` lends readable bytes; `out` lends its bytes for writing;
/// `out_written`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_bare_extrinsic_encode(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { bare_encode(metadata, call, output, out_written) })
}

/// Writes the extension and implicit values of every transaction extension of the metadata,
/// each taken from the value its identifier names.
///
/// When an output is too small, nothing is written to either, both written lengths receive what
/// the outputs need, and the status is `BITTENSOR_METAL_STATUS_OUTPUT_TOO_SMALL`.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `values` and every slice of each value lend readable memory; the
/// outputs lend their bytes for writing; the written lengths, when not null, are valid for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_transaction_extensions_encode(
    metadata: Option<NonNull<Metadata>>,
    values: RuntimeTransactionExtensionSlice,
    output_extension: MutSlice,
    output_extension_written: Option<NonNull<usize>>,
    output_implicit: MutSlice,
    output_implicit_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        extensions_encode(
            metadata,
            values,
            &ExtensionOutputs {
                extension: output_extension,
                extension_written: output_extension_written,
                implicit: output_implicit,
                implicit_written: output_implicit_written,
            },
        )
    })
}

/// Wraps Ed25519 signature bytes in a [`MultiSignature`].
const fn ed25519_signature(bytes: &[u8; ed25519::SIGNATURE_BYTES]) -> MultiSignature<'_> {
    MultiSignature::Ed25519(bytes)
}

/// Wraps sr25519 signature bytes in a [`MultiSignature`].
const fn sr25519_signature(bytes: &[u8; sr25519::SIGNATURE_BYTES]) -> MultiSignature<'_> {
    MultiSignature::Sr25519(bytes)
}

/// Wraps ECDSA signature bytes in a [`MultiSignature`].
const fn ecdsa_signature(bytes: &[u8; ecdsa::SIGNATURE_BYTES]) -> MultiSignature<'_> {
    MultiSignature::Ecdsa(bytes)
}

/// Writes the signed extrinsic of a call with an Ed25519 signature made elsewhere.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signing_payload_encode`]; `transaction`, when not null and
/// aligned, is readable along with its slices; `account_id` and `signature`, when not null, are
/// readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Ed25519Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged; the signature is 64 bytes.
    Status::from_result(unsafe {
        signed_encode::<{ ed25519::SIGNATURE_BYTES }>(
            metadata,
            transaction,
            LentSigner { account_id, signature: signature.map(NonNull::cast::<u8>) },
            ed25519_signature,
            &Written { output, written: output_written },
        )
    })
}

/// Writes the signed extrinsic of a call with an sr25519 signature made elsewhere.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signed_extrinsic_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signed_extrinsic_sr25519_encode(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Sr25519Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged; the signature is 64 bytes.
    Status::from_result(unsafe {
        signed_encode::<{ sr25519::SIGNATURE_BYTES }>(
            metadata,
            transaction,
            LentSigner { account_id, signature: signature.map(NonNull::cast::<u8>) },
            sr25519_signature,
            &Written { output, written: output_written },
        )
    })
}

/// Writes the signed extrinsic of a call with a recoverable ECDSA signature made elsewhere.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signed_extrinsic_ed25519_encode`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<EcdsaSignature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged; the signature is 65 bytes.
    Status::from_result(unsafe {
        signed_encode::<{ ecdsa::SIGNATURE_BYTES }>(
            metadata,
            transaction,
            LentSigner { account_id, signature: signature.map(NonNull::cast::<u8>) },
            ecdsa_signature,
            &Written { output, written: output_written },
        )
    })
}

/// Writes whether the metadata's extrinsic `MultiAddress` declares a `Raw(Vec<u8>)` variant into
/// `output_has_tag`, and its variant tag byte (or `0` when absent) into `output_tag`.
///
/// # Safety
///
/// `metadata`, when not null and aligned, is a handle `bittensor_metal_metadata_init` wrote,
/// whose bytes are unchanged; `output_has_tag` and `output_tag`, when not null, are valid for
/// writes of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_raw_address_tag(
    metadata: Option<NonNull<Metadata>>,
    output_has_tag: Option<NonNull<u8>>,
    output_tag: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { raw_address_tag(metadata, output_has_tag, output_tag) })
}

/// Writes a signed v4 extrinsic carrying `MultiAddress::Raw(raw_address)`.
///
/// Encodes `transaction` with `signature` under `signature_scheme` (`0 = Ed25519`, `1 = Sr25519`,
/// `2 = Ecdsa`) into `output` and writes the byte length to `output_written`.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signed_extrinsic_ed25519_encode`]; `raw_address` and `signature`
/// lend readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_signed_extrinsic_raw_encode(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    raw_address: Slice,
    signature_scheme: u8,
    signature: Slice,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        signed_raw_encode(
            metadata,
            transaction,
            raw_address,
            signature_scheme,
            signature,
            &Written { output, written: output_written },
        )
    })
}

/// Writes a signing payload.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signing_payload_encode`].
unsafe fn payload_encode(
    metadata: Option<NonNull<Metadata>>,
    parts: &RuntimeTransaction,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output_written = Written { output, written: out_written };
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let lent = parts.checked()?;
    let written = output_written.checked()?;
    let separated =
        query::separate_metadata_slices(&bound, &output_written.extents(), &lent.extents())?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    // SAFETY: the caller guarantees the slices are readable.
    let payload = unsafe { lent.payload() }?;
    let required = match message::write_payload_in_view(&opened, &payload, &mut []) {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(PayloadError::OutputTooSmall { required }) => required,
        Err(failure) => return Err(payload_status(failure).0),
    };
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the output is separated from every buffer, holds `required`, and the caller lends
    // it; zeroing the prefix initializes caller memory before forming `&mut [u8]`.
    let bytes = unsafe { admission::output_zeroed(output, required, separated) }?;
    let length = message::write_payload_in_view(&opened, &payload, bytes);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length.map_err(payload_status)) }
}

/// Writes a signing message.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signing_message_encode`].
unsafe fn message_encode(
    payload: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output_written = Written { output, written: out_written };
    let _: Option<_> = payload.extent().range().map_err(Status::extent)?;
    let written = output_written.checked()?;
    let [out_extent, written_extent] = output_written.extents();
    let separated = admission::separate([out_extent, written_extent], [payload.extent()])?;
    // SAFETY: the caller guarantees the payload is readable.
    let bytes = unsafe { admission::input(payload) }?;
    let required = match message::write(bytes, &mut []) {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(MessageError::OutputTooSmall { required }) => required,
    };
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the output is separated from every buffer, holds `required`, and the caller lends
    // it; zeroing the prefix initializes caller memory before forming `&mut [u8]`.
    let message_output = unsafe { admission::output_zeroed(output, required, separated) }?;
    let length = message::write(bytes, message_output).map_err(
        |MessageError::OutputTooSmall { required: needed }| (Status::OutputTooSmall, needed),
    );
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// Writes a transaction's signing message; arguments are separated before slices are read.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_transaction_signing_message_encode`].
unsafe fn transaction_message_encode(
    metadata: Option<NonNull<Metadata>>,
    parts: &RuntimeTransaction,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output_written = Written { output, written: out_written };
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let separated =
        query::separate_metadata_slices(&bound, &output_written.extents(), &parts.extents())?;
    // SAFETY: the caller guarantees the slices are readable.
    let payload = unsafe { parts.payload() }?;
    let written = admission::admitted(out_written)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let required = match message::write_validated_transaction_in_view(&opened, &payload, &mut []) {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(PayloadError::OutputTooSmall { required }) => required,
        Err(failure) => return Err(payload_status(failure).0),
    };
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the output is separated from every buffer, holds `required`, and the caller lends
    // it; zeroing the prefix initializes caller memory before forming `&mut [u8]`.
    let bytes = unsafe { admission::output_zeroed(output, required, separated) }?;
    let length = message::write_validated_transaction_in_view(&opened, &payload, bytes);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length.map_err(payload_status)) }
}

/// Writes a bare extrinsic.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_bare_extrinsic_encode`].
unsafe fn bare_encode(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    output: MutSlice,
    out_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output_written = Written { output, written: out_written };
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let _: Option<_> = call.extent().range().map_err(Status::extent)?;
    let written = output_written.checked()?;
    let separated =
        query::separate_metadata_slices(&bound, &output_written.extents(), &[call.extent()])?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    // SAFETY: the caller guarantees the call is readable.
    let call_bytes = unsafe { admission::input(call) }?;
    let required = match signed::write_bare_in_view(&opened, call_bytes, &mut []) {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(BareError::OutputTooSmall { required }) => required,
        Err(failure) => return Err(bare_status(failure).0),
    };
    if output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the output is separated from every buffer, holds `required`, and the caller lends
    // it; zeroing the prefix initializes caller memory before forming `&mut [u8]`.
    let bytes = unsafe { admission::output_zeroed(output, required, separated) }?;
    let length = signed::write_bare_in_view(&opened, call_bytes, bytes).map_err(bare_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// Writes the transaction extension values.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_transaction_extensions_encode`].
unsafe fn extensions_encode(
    metadata: Option<NonNull<Metadata>>,
    values: RuntimeTransactionExtensionSlice,
    outputs: &ExtensionOutputs,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    // SAFETY: the caller guarantees the values are readable.
    let lent_values = unsafe { values_of(values) }?;
    let _: Option<_> = outputs.extension.extent().range().map_err(Status::extent)?;
    let _: Option<_> = outputs.implicit.extent().range().map_err(Status::extent)?;
    let extension_written = admission::admitted(outputs.extension_written)?;
    let implicit_written = admission::admitted(outputs.implicit_written)?;
    let writable = [
        outputs.extension.extent(),
        Extent::pointee(outputs.extension_written),
        outputs.implicit.extent(),
        Extent::pointee(outputs.implicit_written),
    ];
    let values_extent = Extent::elements(values.ptr, values.len);
    let mut separated = query::separate_metadata_slices(&bound, &writable, &[values_extent])?;
    for value in lent_values {
        let lent = [value.identifier.extent(), value.extension.extent(), value.implicit.extent()];
        separated = admission::check_borrowed_slices(&writable, &lent, separated)?;
        // SAFETY: the extents are admitted, and the caller lends the bytes for the call.
        let _: IdentifiedExtension<'_> = unsafe { lent_value(value) }?;
    }
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let values_lent = LentExtensions { values: lent_values };
    let required = match extensions::encode_in_view(&opened, &values_lent, &mut [], &mut []) {
        Ok(encoded) => {
            // SAFETY: the out-parameters are admitted and separated from every buffer.
            unsafe { admission::put(extension_written, encoded.extension) };
            // SAFETY: as above.
            unsafe { admission::put(implicit_written, encoded.implicit) };
            return Ok(());
        }
        Err(extensions::EncodeError::OutputTooSmall(required)) => required,
        Err(failure) => return Err(extensions_status(&failure).0),
    };
    if outputs.extension.len < required.extension || outputs.implicit.len < required.implicit {
        // SAFETY: the out-parameters are admitted and separated from every buffer.
        unsafe { admission::put(extension_written, required.extension) };
        // SAFETY: as above.
        unsafe { admission::put(implicit_written, required.implicit) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the outputs are separated from every buffer, hold `required`, and the caller lends
    // them; zeroing each prefix initializes caller memory before forming `&mut [u8]`.
    let extension_bytes =
        unsafe { admission::output_zeroed(outputs.extension, required.extension, separated) }?;
    // SAFETY: as above.
    let implicit_bytes =
        unsafe { admission::output_zeroed(outputs.implicit, required.implicit, separated) }?;
    let (result, reported) =
        match extensions::encode_in_view(&opened, &values_lent, extension_bytes, implicit_bytes) {
            Ok(encoded) => (Ok(()), Some(encoded)),
            Err(failure) => {
                let (status, required_lengths) = extensions_status(&failure);
                (Err(status), required_lengths)
            }
        };
    if let Some(Encoded { extension, implicit }) = reported {
        // SAFETY: the out-parameters are admitted and separated from every buffer.
        unsafe { admission::put(extension_written, extension) };
        // SAFETY: as above.
        unsafe { admission::put(implicit_written, implicit) };
    }
    result
}

/// The values a caller lends, aligned for a value.
///
/// # Safety
///
/// The values, when there are any, are readable for the call.
unsafe fn values_of<'call>(
    values: RuntimeTransactionExtensionSlice,
) -> Result<&'call [RuntimeTransactionExtension], Status> {
    // SAFETY: the caller guarantees the values are readable for the call.
    unsafe { admission::admitted_slice(values.ptr, values.len) }
}

/// The bytes one lent value's slices lend.
///
/// # Safety
///
/// Each slice lends readable bytes that nothing writes for the call.
unsafe fn lent_value<'call>(
    value: &RuntimeTransactionExtension,
) -> Result<IdentifiedExtension<'call>, Status> {
    // SAFETY: the caller guarantees the bytes are readable.
    let identifier = unsafe { admission::input(value.identifier) }?;
    // SAFETY: as above.
    let extension = unsafe { admission::input(value.extension) }?;
    // SAFETY: as above.
    let implicit = unsafe { admission::input(value.implicit) }?;
    Ok(IdentifiedExtension { identifier, extension, implicit })
}

/// Writes a signed extrinsic from an externally produced signature.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signed_extrinsic_ed25519_encode`], with a signature of `N`
/// bytes.
unsafe fn signed_encode<const N: usize>(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    signer: LentSigner,
    multi_signature: fn(&[u8; N]) -> MultiSignature<'_>,
    output_written: &Written,
) -> Result<(), Status> {
    let signature = admission::admitted(signer.signature.map(NonNull::cast::<[u8; N]>))?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let writable = output_written.extents();
    let carrier_lent = [
        Extent::pointee(Some(transaction)),
        Extent::pointee(signer.account_id),
        Extent::pointee(Some(signature)),
    ];
    let separated = query::separate_metadata_slices(&bound, &writable, &carrier_lent)?;
    // SAFETY: `transaction` is admitted aligned, separated from writable buffers, and readable.
    let parts = unsafe { transaction.read() };
    let separated = admission::check_borrowed_slices(&writable, &parts.extents(), separated)?;
    // SAFETY: the caller guarantees the slices are readable.
    let payload = unsafe { parts.payload() }?;
    let account = admission::admitted(signer.account_id)?;
    let written = admission::admitted(output_written.written)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    // SAFETY: the account is admitted, needs no alignment, and the caller guarantees the read.
    let AccountId32 { bytes: account_id } = unsafe { account.as_ref() };
    // SAFETY: as for the account.
    let signature_bytes = unsafe { signature.as_ref() };
    let required = match signed::encode_in_view(
        &opened,
        &payload,
        account_id,
        multi_signature(signature_bytes),
        &mut [],
    ) {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(EncodeError::OutputTooSmall { required }) => required,
        Err(failure) => return Err(signed_status(failure).0),
    };
    if output_written.output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: the output is separated from every buffer, holds `required`, and the caller lends
    // it; zeroing the prefix initializes caller memory before forming `&mut [u8]`.
    let bytes = unsafe { admission::output_zeroed(output_written.output, required, separated) }?;
    let length = signed::encode_in_view(
        &opened,
        &payload,
        account_id,
        multi_signature(signature_bytes),
        bytes,
    )
    .map_err(signed_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// [`bittensor_metal_runtime_raw_address_tag`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_raw_address_tag`].
unsafe fn raw_address_tag(
    metadata: Option<NonNull<Metadata>>,
    output_has_tag: Option<NonNull<u8>>,
    output_tag: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let has_tag = admission::admitted(output_has_tag)?;
    let tag_out = admission::admitted(output_tag)?;
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let writable = [Extent::pointee(Some(has_tag)), Extent::pointee(Some(tag_out))];
    let _ = query::separate_metadata_slices(&bound, &writable, &[])?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let found = encoding::raw_address_tag_in_view(&opened).map_err(crate::runtime::tag_status)?;
    let (present, tag) = match found {
        Some(tag) => (crate::runtime::TRUE, tag),
        None => (crate::runtime::FALSE, 0),
    };
    // SAFETY: both outputs are admitted and separated from each other and from metadata.
    unsafe { admission::put(has_tag, present) };
    // SAFETY: as above.
    unsafe { admission::put(tag_out, tag) };
    Ok(())
}

/// Decodes a `signature_scheme` tag and raw signature slice into a [`MultiSignature`].
fn parse_multi_signature(signature_scheme: u8, bytes: &[u8]) -> Result<MultiSignature<'_>, Status> {
    match signature_scheme {
        SIGNATURE_SCHEME_ED25519 => {
            let exact: &[u8; ed25519::SIGNATURE_BYTES] =
                bytes.as_array().ok_or(Status::InvalidArgument)?;
            Ok(MultiSignature::Ed25519(exact))
        }
        SIGNATURE_SCHEME_SR25519 => {
            let exact: &[u8; sr25519::SIGNATURE_BYTES] =
                bytes.as_array().ok_or(Status::InvalidArgument)?;
            Ok(MultiSignature::Sr25519(exact))
        }
        SIGNATURE_SCHEME_ECDSA => {
            let exact: &[u8; ecdsa::SIGNATURE_BYTES] =
                bytes.as_array().ok_or(Status::InvalidArgument)?;
            Ok(MultiSignature::Ecdsa(exact))
        }
        _ => Err(Status::InvalidArgument),
    }
}

/// [`bittensor_metal_runtime_signed_extrinsic_raw_encode`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_signed_extrinsic_raw_encode`].
unsafe fn signed_raw_encode(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    raw_address: Slice,
    signature_scheme: u8,
    signature: Slice,
    output_written: &Written,
) -> Result<(), Status> {
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let writable = output_written.extents();
    let carrier_lent =
        [Extent::pointee(Some(transaction)), raw_address.extent(), signature.extent()];
    let separated = query::separate_metadata_slices(&bound, &writable, &carrier_lent)?;
    // SAFETY: `transaction` is admitted aligned, separated from writable buffers, and readable.
    let parts = unsafe { transaction.read() };
    let separated = admission::check_borrowed_slices(&writable, &parts.extents(), separated)?;
    // SAFETY: the caller lends `raw_address` readable for the call.
    let raw_bytes = unsafe { admission::input(raw_address) }?;
    // SAFETY: the caller lends `signature` readable for the call.
    let sig_bytes = unsafe { admission::input(signature) }?;
    let multi = parse_multi_signature(signature_scheme, sig_bytes)?;
    // SAFETY: the caller guarantees the transaction slices are readable.
    let payload = unsafe { parts.payload() }?;
    let written = admission::admitted(output_written.written)?;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let address = Address::Raw(raw_bytes);
    let required = match signed::encode_address_in_view(&opened, &payload, address, multi, &mut [])
    {
        Ok(0) => {
            // SAFETY: the out-parameter is admitted and separated from every buffer.
            unsafe { admission::put(written, 0) };
            return Ok(());
        }
        Ok(required) | Err(EncodeError::OutputTooSmall { required }) => required,
        Err(failure) => return Err(signed_status(failure).0),
    };
    if output_written.output.len < required {
        // SAFETY: the out-parameter is admitted and separated from every buffer.
        unsafe { admission::put(written, required) };
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `output` is separated from every buffer, holds `required`, and is zero-initialized
    // before forming `&mut [u8]`.
    let bytes = unsafe { admission::output_zeroed(output_written.output, required, separated) }?;
    let length = signed::encode_address_in_view(&opened, &payload, address, multi, bytes)
        .map_err(signed_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// The status and required length of a payload or message write.
const fn payload_status(failure: PayloadError) -> (Status, usize) {
    match failure {
        PayloadError::InvalidCall(walk) => (crate::runtime::walk_status(walk), 0),
        PayloadError::InvalidSignedExtensions(values) => {
            (crate::runtime::signed_extensions_status(values), 0)
        }
        PayloadError::TooLarge => (Status::InvalidArgument, 0),
        PayloadError::OutputTooSmall { required } => (Status::OutputTooSmall, required),
    }
}

/// The status and required length of a bare extrinsic write.
const fn bare_status(failure: BareError) -> (Status, usize) {
    match failure {
        BareError::InvalidCall(walk) => (crate::runtime::walk_status(walk), 0),
        BareError::InvalidHeader(failure) => (crate::runtime::query_status(failure), 0),
        BareError::UnsupportedExtrinsicVersion => (Status::RuntimeUnsupportedExtrinsicVersion, 0),
        BareError::TooLarge => (Status::InvalidArgument, 0),
        BareError::OutputTooSmall { required } => (Status::OutputTooSmall, required),
    }
}

/// The status and required length of a signed extrinsic write.
const fn signed_status(failure: EncodeError) -> (Status, usize) {
    match failure {
        EncodeError::InvalidSignatureTag(tag) | EncodeError::InvalidAddressTag(tag) => {
            (crate::runtime::tag_status(tag), 0)
        }
        EncodeError::InvalidCall(walk) => (crate::runtime::walk_status(walk), 0),
        EncodeError::InvalidSignedExtensions(values) => {
            (crate::runtime::signed_extensions_status(values), 0)
        }
        EncodeError::TooLarge => (Status::InvalidArgument, 0),
        EncodeError::OutputTooSmall { required } => (Status::OutputTooSmall, required),
    }
}

/// The status of transaction extension values that are not written, with the lengths an
/// output too small needs.
const fn extensions_status(failure: &extensions::EncodeError) -> (Status, Option<Encoded>) {
    match *failure {
        extensions::EncodeError::UnsupportedExtrinsicVersion => {
            (Status::RuntimeUnsupportedExtrinsicVersion, None)
        }
        extensions::EncodeError::UnknownTransactionExtension => {
            (Status::RuntimeUnknownTransactionExtension, None)
        }
        extensions::EncodeError::InvalidValue(walk) => (crate::runtime::walk_status(walk), None),
        extensions::EncodeError::TooLarge => (Status::InvalidArgument, None),
        extensions::EncodeError::InvalidExtension(ViewError::Malformed) => {
            (Status::RuntimeEncodeMismatch, None)
        }
        extensions::EncodeError::OutputTooSmall(required) => {
            (Status::OutputTooSmall, Some(required))
        }
    }
}

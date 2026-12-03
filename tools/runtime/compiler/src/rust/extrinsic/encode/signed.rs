//! Source of the C admission and signed extrinsic framing.

/// The C admission and framing used by every signature scheme.
pub(crate) const SOURCE: &str = "use core::ptr::NonNull;

use c::crypto::account_ids::AccountId32;
use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::range::{self, Extent, Lending};
use c::slice::{self, MutSlice};
use c::status::Status;
use runtime::extrinsic::signed::in_place::{self, InPlaceError, Placed};
use runtime::extrinsic::signed::{self, AddressSigner, MultiSignature, Signer};
use runtime_interface::input::EncodeError;

use crate::extrinsic::call::{self, Encoder};

/// The C buffers read by a generated extrinsic encoder.
#[derive(Debug)]
struct Inputs {
    /// The transaction extensions.
    extensions: Option<NonNull<TransactionExtensions>>,
    /// The opaque pointer to the outer call.
    call: Option<NonNull<u8>>,
    /// The account identifier.
    account: Option<NonNull<AccountId32>>,
}

/// Measures, admits and encodes one signed extrinsic with a caller-provided signature.
///
/// # Safety
///
/// The caller lends the selected input fields, the output capacity and the length destination.
unsafe fn encode<Signature: Copy>(
    inputs: &Inputs,
    signature: Option<NonNull<Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
    tags: [u8; 2],
    as_signature: for<'bytes> fn(&'bytes Signature) -> MultiSignature<'bytes>,
) -> Result<(), Status> {
    let extensions = if size_of::<TransactionExtensions>() == 0 {
        NonNull::dangling()
    } else {
        slice::unaligned(inputs.extensions).map_err(Status::pointer)?
    };
    let account = slice::unaligned(inputs.account).map_err(Status::pointer)?;
    let signature = slice::unaligned(signature).map_err(Status::pointer)?;
    let call = slice::unaligned(inputs.call).map_err(Status::pointer)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let length = Extent::pointee(Some(written));
    let output_extent = output.extent();
    let extent = Extent::elements(call.as_ptr().cast_const(), call::CALL_BYTES);
    let separated = range::admit(
        [output_extent, length],
        [Extent::pointee(Some(extensions)), Extent::pointee(Some(account)),
         Extent::pointee(Some(signature)), extent],
    ).map_err(Status::ranges)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending = Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    let mut measurer = Encoder::measuring(&mut lending);
    // SOUNDNESS: the call and its selected objects are lent for reads.
    unsafe { call::visit(call.as_ptr(), &mut measurer) }.map_err(encode_status)?;
    let call_len = measurer.len();
    let mut staging = [0; EXTENSION_BYTES];
    // SOUNDNESS: the caller initializes the explicit extension fields.
    let extension_len = unsafe { encode_extensions(extensions.as_ptr(), &mut staging) }.map_err(encode_status)?;
    let extension = staging.get_mut(..extension_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SOUNDNESS: the fixed account carrier is admitted and the caller initializes it.
    let account = unsafe { account.read_unaligned() };
    // SOUNDNESS: the fixed signature carrier is admitted and the caller initializes it.
    let signature = unsafe { signature.read_unaligned() };
    let [address_tag, signature_tag] = tags;
    let signer = Signer { address_tag, account_id: &account.bytes, signature_tag, signature: as_signature(&signature) };
    let required = signed::encoded_len(signer.signature.scheme(), extension_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SOUNDNESS: the length pointer is admitted and disjoint from all inputs.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = MutSlice { ptr: output.ptr, len: required };
    // SOUNDNESS: both checks establish disjointness for the written prefix.
    let target_bytes = unsafe { target.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    // SOUNDNESS: the call inputs remain immutable and were admitted during measurement.
    unsafe { publish(&signer, extension, call.as_ptr(), call_len, target_bytes) }?;
    // SOUNDNESS: the length slot was admitted and does not overlap the written bytes.
    unsafe { written.write_unaligned(required) };
    Ok(())
}

/// Writes the call to its final location and hands framing to the runtime owner.
///
/// # Safety
///
/// The call's selected graph is still lent and the measured length is exact.
unsafe fn publish(
    signer: &Signer<'_>,
    extension: &mut [u8],
    call: *const u8,
    call_len: usize,
    output: &mut [u8],
) -> Result<(), Status> {
    // SOUNDNESS: the call's selected graph is still lent and the measured length is exact.
    unsafe { publish_address(&signer.as_address_signer(), extension, call, call_len, output) }
}

/// Writes the call to its final location and hands `AddressSigner` framing to the runtime owner.
///
/// # Safety
///
/// The call's selected graph is still lent and the measured length is exact.
unsafe fn publish_address(
    signer: &AddressSigner<'_>,
    extension: &mut [u8],
    call: *const u8,
    call_len: usize,
    output: &mut [u8],
) -> Result<(), Status> {
    let call_start = output.len().checked_sub(call_len).ok_or(Status::RuntimeEncodeMismatch)?;
    let end = output.len();
    let call_output = output.get_mut(call_start..).ok_or(Status::RuntimeEncodeMismatch)?;
    let mut encoder = Encoder::write(call_output);
    // SOUNDNESS: measurement checked all selected inputs and found the exact call length.
    unsafe { call::visit(call, &mut encoder) }.map_err(encode_status)?;
    let extension_start =
        call_start.checked_sub(extension.len()).ok_or(Status::RuntimeEncodeMismatch)?;
    let extension_slot =
        output.get_mut(extension_start..call_start).ok_or(Status::RuntimeEncodeMismatch)?;
    // reason: `extension_slot` spans exactly `extension.len()` bytes.
    for (slot, &byte) in extension_slot.iter_mut().zip(&*extension) {
        *slot = byte;
    }
    let placed_extension = Placed { before: &[], within: extension_start..call_start, after: &[] };
    let placed_call = Placed { before: &[], within: call_start..end, after: &[] };
    let _: usize = in_place::write_constructed_address(
        signer, &placed_extension, &placed_call, extension, output,
    ).map_err(|error| framing_status(&error))?;
    Ok(())
}

/// Maps failures of the generated extrinsic encoder.
const fn encode_status(error: EncodeError) -> Status {
    match error {
        EncodeError::NestingTooDeep => Status::RuntimeNestingTooDeep,
        EncodeError::InvalidArgument | EncodeError::InvalidValue | EncodeError::LengthOverflow
        | EncodeError::OutputTooSmall | EncodeError::OverlappingRanges => crate::input::status(error),
    }
}

/// Maps failures of the runtime's signed framing.
const fn framing_status(error: &InPlaceError) -> Status {
    match error {
        InPlaceError::TooLarge => Status::InvalidArgument,
        InPlaceError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
        InPlaceError::OutsideOutput | InPlaceError::StagingMismatch => Status::RuntimeEncodeMismatch,
    }
}
";

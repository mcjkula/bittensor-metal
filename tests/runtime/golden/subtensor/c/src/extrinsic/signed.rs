//! The C encoders of signed extrinsics.

use crate::extensions::{
    charge_transaction_payment, check_genesis, check_metadata_hash, check_mortality, check_nonce,
};

pub mod raw_address;
pub mod signing;

use core::ptr::NonNull;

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
        [
            Extent::pointee(Some(extensions)),
            Extent::pointee(Some(account)),
            Extent::pointee(Some(signature)),
            extent,
        ],
    )
    .map_err(Status::ranges)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending =
        Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    let mut measurer = Encoder::measuring(&mut lending);
    // SAFETY: the call and its selected objects are lent for reads.
    unsafe { call::visit(call.as_ptr(), &mut measurer) }.map_err(encode_status)?;
    let call_len = measurer.len();
    let mut staging = [0; EXTENSION_BYTES];
    // SAFETY: the caller initializes the explicit extension fields.
    let extension_len =
        unsafe { encode_extensions(extensions.as_ptr(), &mut staging) }.map_err(encode_status)?;
    let extension = staging.get_mut(..extension_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SAFETY: the fixed account carrier is admitted and the caller initializes it.
    let account = unsafe { account.read_unaligned() };
    // SAFETY: the fixed signature carrier is admitted and the caller initializes it.
    let signature = unsafe { signature.read_unaligned() };
    let [address_tag, signature_tag] = tags;
    let signer = Signer {
        address_tag,
        account_id: &account.bytes,
        signature_tag,
        signature: as_signature(&signature),
    };
    let required = signed::encoded_len(signer.signature.scheme(), extension_len, call_len)
        .ok_or(Status::InvalidArgument)?;
    if output.len < required {
        // SAFETY: the length pointer is admitted and disjoint from all inputs.
        unsafe { written.write_unaligned(required) };
        return Err(Status::OutputTooSmall);
    }
    if lending.reaches([required, 0]) {
        return Err(Status::OverlappingRanges);
    }
    let target = MutSlice { ptr: output.ptr, len: required };
    // SAFETY: both checks establish disjointness for the written prefix.
    let target_bytes =
        unsafe { target.zeroed_prefix(required, separated) }.map_err(Status::extent)?;
    // SAFETY: the call inputs remain immutable and were admitted during measurement.
    unsafe { publish(&signer, extension, call.as_ptr(), call_len, target_bytes) }?;
    // SAFETY: the length slot was admitted and does not overlap the written bytes.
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
    // SAFETY: the call's selected graph is still lent and the measured length is exact.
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
    // SAFETY: measurement checked all selected inputs and found the exact call length.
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
        signer,
        &placed_extension,
        &placed_call,
        extension,
        output,
    )
    .map_err(|error| framing_status(&error))?;
    Ok(())
}

/// Maps failures of the generated extrinsic encoder.
const fn encode_status(error: EncodeError) -> Status {
    match error {
        EncodeError::NestingTooDeep => Status::RuntimeNestingTooDeep,
        EncodeError::InvalidArgument
        | EncodeError::InvalidValue
        | EncodeError::LengthOverflow
        | EncodeError::OutputTooSmall
        | EncodeError::OverlappingRanges => crate::input::status(error),
    }
}

/// Maps failures of the runtime's signed framing.
const fn framing_status(error: &InPlaceError) -> Status {
    match error {
        InPlaceError::TooLarge => Status::InvalidArgument,
        InPlaceError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
        InPlaceError::OutsideOutput | InPlaceError::StagingMismatch => {
            Status::RuntimeEncodeMismatch
        }
    }
}

/// The C transaction extensions in metadata order.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct TransactionExtensions {
    /// The fields of `CheckGenesis`.
    check_genesis: check_genesis::Input,
    /// The fields of `CheckMortality`.
    check_mortality: check_mortality::Input,
    /// The fields of `CheckNonce`.
    check_nonce: check_nonce::Input,
    /// The fields of `ChargeTransactionPayment`.
    charge_transaction_payment: charge_transaction_payment::Input,
    /// The fields of `CheckMetadataHash`.
    check_metadata_hash: check_metadata_hash::Input,
}

const _: () = assert!(
    size_of::<TransactionExtensions>() == 120,
    "the C extension aggregate has the generated layout"
);

/// The maximum encoded size of the explicit extensions.
const EXTENSION_BYTES: usize = 17;

/// Writes only the explicit extensions.
///
/// # Safety
/// The caller initializes the explicit fields and lends them for the call.
unsafe fn encode_extensions(
    input: *const TransactionExtensions,
    output: &mut [u8; EXTENSION_BYTES],
) -> Result<usize, EncodeError> {
    let mut rest = output.as_mut_slice();
    rest = {
        let mut part = [0; 2];
        // SAFETY: the caller initializes the extension carrier.
        let field = unsafe { &raw const (*input).check_mortality };
        // SAFETY: the caller initializes the selected explicit extension.
        let len = unsafe { check_mortality::Input::encode_value(field, &mut part) }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        runtime_interface::input::write_bytes(bytes, rest)?
    };
    rest = {
        let mut part = [0; 5];
        // SAFETY: the caller initializes the extension carrier.
        let field = unsafe { &raw const (*input).check_nonce };
        // SAFETY: the caller initializes the selected explicit extension.
        let len = unsafe { check_nonce::Input::encode_value(field, &mut part) }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        runtime_interface::input::write_bytes(bytes, rest)?
    };
    rest = {
        let mut part = [0; 9];
        // SAFETY: the caller initializes the extension carrier.
        let field = unsafe { &raw const (*input).charge_transaction_payment };
        // SAFETY: the caller initializes the selected explicit extension.
        let len = unsafe { charge_transaction_payment::Input::encode_value(field, &mut part) }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        runtime_interface::input::write_bytes(bytes, rest)?
    };
    rest = {
        let mut part = [0; 1];
        // SAFETY: the caller initializes the extension carrier.
        let field = unsafe { &raw const (*input).check_metadata_hash };
        // SAFETY: the caller initializes the selected explicit extension.
        let len = unsafe { check_metadata_hash::Input::encode_value(field, &mut part) }?;
        let bytes = part.get(..len).ok_or(EncodeError::InvalidValue)?;
        runtime_interface::input::write_bytes(bytes, rest)?
    };
    Ok(EXTENSION_BYTES.saturating_sub(rest.len()))
}

/// Encodes a signed extrinsic using a caller-provided Ed25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ed25519_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_ed25519(extensions, account_id, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic using a caller-provided Ed25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
unsafe fn encode_ed25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, account: account_id };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [0, 0], |value| {
            MultiSignature::Ed25519(&value.bytes)
        })
    }
}

/// Encodes a signed extrinsic using a caller-provided Sr25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_sr25519_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_sr25519(extensions, account_id, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic using a caller-provided Sr25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
unsafe fn encode_sr25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, account: account_id };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [0, 1], |value| {
            MultiSignature::Sr25519(&value.bytes)
        })
    }
}

/// Encodes a signed extrinsic using a caller-provided Ecdsa signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ecdsa_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_ecdsa(extensions, account_id, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic using a caller-provided Ecdsa signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the output and its length slot.
unsafe fn encode_ecdsa(
    extensions: Option<NonNull<TransactionExtensions>>,
    account_id: Option<NonNull<AccountId32>>,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, account: account_id };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [0, 2], |value| {
            MultiSignature::Ecdsa(&value.bytes)
        })
    }
}

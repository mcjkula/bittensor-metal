//! The C encoders of signed extrinsics carrying `MultiAddress::Raw`.

use core::ptr::NonNull;

use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::range::{self, Extent, Lending};
use c::slice::{self, MutSlice, Slice};
use c::status::Status;
use runtime::extrinsic;
use runtime::extrinsic::signed::{Address, AddressSigner, MultiSignature};

use crate::extrinsic::call::{self, Encoder};
use crate::extrinsic::signed::{self, TransactionExtensions};

/// The C buffers read by a generated raw-address extrinsic encoder.
#[derive(Debug)]
struct Inputs {
    /// The transaction extensions.
    extensions: Option<NonNull<TransactionExtensions>>,
    /// The opaque pointer to the outer call.
    call: Option<NonNull<u8>>,
    /// The raw address payload bytes.
    raw_address: Slice,
}

/// Measures, admits and encodes one signed extrinsic carrying `MultiAddress::Raw`.
///
/// # Safety
///
/// The caller lends the selected input fields, the raw address bytes, the output capacity and
/// the length destination.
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
    let signature = slice::unaligned(signature).map_err(Status::pointer)?;
    let call = slice::unaligned(inputs.call).map_err(Status::pointer)?;
    let written = slice::unaligned(output_written).map_err(Status::pointer)?;
    let length = Extent::pointee(Some(written));
    let output_extent = output.extent();
    let call_extent = Extent::elements(call.as_ptr().cast_const(), call::CALL_BYTES);
    let separated = range::admit(
        [output_extent, length],
        [
            Extent::pointee(Some(extensions)),
            inputs.raw_address.extent(),
            Extent::pointee(Some(signature)),
            call_extent,
        ],
    )
    .map_err(Status::ranges)?;
    // SAFETY: the caller lends the raw address bytes and `range::admit` validated its extent.
    let raw_bytes = unsafe { inputs.raw_address.bytes() }.map_err(Status::extent)?;
    let empty = Extent::elements(core::ptr::null::<u8>(), 0);
    let mut lending =
        Lending::new(&[output_extent, empty], &[length, empty]).map_err(Status::extent)?;
    let mut measurer = Encoder::measuring(&mut lending);
    // SAFETY: the call and its selected objects are lent for reads.
    unsafe { call::visit(call.as_ptr(), &mut measurer) }.map_err(signed::encode_status)?;
    let call_len = measurer.len();
    let mut staging = [0; signed::EXTENSION_BYTES];
    // SAFETY: the caller initializes the explicit extension fields.
    let extension_len = unsafe { signed::encode_extensions(extensions.as_ptr(), &mut staging) }
        .map_err(signed::encode_status)?;
    let extension = staging.get_mut(..extension_len).ok_or(Status::RuntimeEncodeMismatch)?;
    // SAFETY: the fixed signature carrier is admitted and the caller initializes it.
    let signature = unsafe { signature.read_unaligned() };
    let [address_tag, signature_tag] = tags;
    let signer = AddressSigner {
        address_tag,
        address: Address::Raw(raw_bytes),
        signature_tag,
        signature: as_signature(&signature),
    };
    let required = extrinsic::signed::encoded_len_with_raw_address(
        raw_bytes.len(),
        signer.signature.scheme(),
        extension_len,
        call_len,
    )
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
    unsafe { signed::publish_address(&signer, extension, call.as_ptr(), call_len, target_bytes) }?;
    // SAFETY: the length slot was admitted and does not overlap the written bytes.
    unsafe { written.write_unaligned(required) };
    Ok(())
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Ed25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ed25519_raw_address_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_ed25519(extensions, raw_address, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Ed25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
unsafe fn encode_ed25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Ed25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, raw_address };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [2, 0], |value| {
            MultiSignature::Ed25519(&value.bytes)
        })
    }
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Sr25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_sr25519_raw_address_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_sr25519(extensions, raw_address, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Sr25519 signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
unsafe fn encode_sr25519(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<Sr25519Signature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, raw_address };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [2, 1], |value| {
            MultiSignature::Sr25519(&value.bytes)
        })
    }
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Ecdsa signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_extrinsic_ecdsa_raw_address_encode(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the C caller lends the buffers under the function contract.
    crate::status::from_result(unsafe {
        encode_ecdsa(extensions, raw_address, signature, call, output, output_written)
    })
}

/// Encodes a signed extrinsic carrying `MultiAddress::Raw` using a caller-provided Ecdsa signature.
///
/// # Safety
/// The caller lends the selected inputs, all objects they reference, the raw address bytes, the output and its length slot.
unsafe fn encode_ecdsa(
    extensions: Option<NonNull<TransactionExtensions>>,
    raw_address: Slice,
    signature: Option<NonNull<EcdsaSignature>>,
    call: Option<NonNull<u8>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let inputs = Inputs { extensions, call, raw_address };
    // SAFETY: the C caller lends the buffers under the function contract.
    unsafe {
        encode(&inputs, signature, output, output_written, [2, 2], |value| {
            MultiSignature::Ecdsa(&value.bytes)
        })
    }
}

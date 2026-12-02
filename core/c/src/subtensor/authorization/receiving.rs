//! The `tao_` and legacy `bth2_` receiving address encoding and decoding exports.
//!
//! Pure descriptor validation and Base64url coding; links zero post-quantum cryptographic code.

use core::ptr::NonNull;

use subtensor::authorization::hashed::{self, DescriptorError};
use subtensor::authorization::pq_descriptor::{self, PqDescriptorError};
use subtensor::authorization::receiving::{self, DecodeError, EncodeError};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::Slice;
use crate::status::Status;
use crate::subtensor::authorization::{HashedDescriptor, PqDescriptor};

/// Encodes a 34-byte Hashed v1 `*descriptor` into its 60-byte ASCII `tao_` receiving address.
///
/// # Safety
///
/// `descriptor`, when not null, is readable; `output`, when not null, is writable for 60 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_receiving_address_encode_hashed(
    descriptor: Option<NonNull<HashedDescriptor>>,
    output: Option<NonNull<[u8; receiving::HASHED_ADDRESS_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_hashed(descriptor, output) })
}

/// Encodes a 66-byte rotating post-quantum `*descriptor` into its 103-byte ASCII `tao_`
/// receiving address. Rejects fixed profiles (`5`, `7`, `9`).
///
/// # Safety
///
/// `descriptor`, when not null, is readable; `output`, when not null, is writable for 103 bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_receiving_address_encode_pq(
    descriptor: Option<NonNull<PqDescriptor>>,
    output: Option<NonNull<[u8; receiving::PQ_ADDRESS_BYTES]>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_pq(descriptor, output) })
}

/// Decodes a 60-byte `tao_` Hashed v1 receiving address into its validated 34-byte descriptor.
///
/// # Safety
///
/// `address` lends readable bytes; `output_descriptor`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_receiving_address_decode_hashed(
    address: Slice,
    output_descriptor: Option<NonNull<HashedDescriptor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode_hashed(address, output_descriptor) })
}

/// Decodes a 103-byte `tao_` or legacy 104-byte `bth2_` rotating post-quantum receiving address
/// into its validated 66-byte descriptor.
///
/// # Safety
///
/// `address` lends readable bytes; `output_descriptor`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_subtensor_receiving_address_decode_pq(
    address: Slice,
    output_descriptor: Option<NonNull<PqDescriptor>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { decode_pq(address, output_descriptor) })
}

/// Maps receiving decode errors to C API statuses.
const fn decode_status(failure: DecodeError) -> Status {
    match failure {
        DecodeError::ChecksumMismatch
        | DecodeError::FixedProfileUnsupported
        | DecodeError::InvalidEncoding
        | DecodeError::InvalidHashedDescriptor(
            DescriptorError::InvalidLength
            | DescriptorError::UnsupportedScheme
            | DescriptorError::UnsupportedVersion
            | DescriptorError::ZeroCommitment,
        )
        | DecodeError::InvalidLength
        | DecodeError::InvalidPqDescriptor(
            PqDescriptorError::InvalidLength
            | PqDescriptorError::LegacyPublicKeyAccount
            | PqDescriptorError::UnsupportedProfile
            | PqDescriptorError::UnsupportedVersion
            | PqDescriptorError::ZeroCommitment,
        )
        | DecodeError::NonCanonical
        | DecodeError::UnsupportedPrefix => Status::CryptoMalformed,
    }
}

/// [`bittensor_metal_subtensor_receiving_address_encode_hashed`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_receiving_address_encode_hashed`].
unsafe fn encode_hashed(
    descriptor: Option<NonNull<HashedDescriptor>>,
    output: Option<NonNull<[u8; receiving::HASHED_ADDRESS_BYTES]>>,
) -> Result<(), Status> {
    let descriptor = admission::admitted(descriptor)?;
    let output = admission::admitted(output)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(descriptor))])?;
    // SAFETY: `descriptor` is admitted and separated from `output`; alignment is 1.
    let HashedDescriptor { bytes } = unsafe { descriptor.as_ref() };
    let parsed = hashed::Descriptor::decode(bytes).map_err(|_err| Status::CryptoMalformed)?;
    let mut encoded = [0_u8; receiving::HASHED_ADDRESS_BYTES];
    receiving::encode_hashed(&parsed, &mut encoded);
    // SAFETY: `output` is admitted and separated from `descriptor`.
    unsafe { admission::put(output, encoded) };
    Ok(())
}

/// [`bittensor_metal_subtensor_receiving_address_encode_pq`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_receiving_address_encode_pq`].
unsafe fn encode_pq(
    descriptor: Option<NonNull<PqDescriptor>>,
    output: Option<NonNull<[u8; receiving::PQ_ADDRESS_BYTES]>>,
) -> Result<(), Status> {
    let descriptor = admission::admitted(descriptor)?;
    let output = admission::admitted(output)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(descriptor))])?;
    // SAFETY: `descriptor` is admitted and separated from `output`; alignment is 1.
    let PqDescriptor { bytes } = unsafe { descriptor.as_ref() };
    let parsed =
        pq_descriptor::PqDescriptor::decode(bytes).map_err(|_err| Status::CryptoMalformed)?;
    let mut encoded = [0_u8; receiving::PQ_ADDRESS_BYTES];
    receiving::encode_pq(&parsed, &mut encoded).map_err(|failure| match failure {
        EncodeError::FixedProfileUnsupported => Status::InvalidArgument,
        EncodeError::OutputTooSmall { required: _ } => Status::OutputTooSmall,
    })?;
    // SAFETY: `output` is admitted and separated from `descriptor`.
    unsafe { admission::put(output, encoded) };
    Ok(())
}

/// [`bittensor_metal_subtensor_receiving_address_decode_hashed`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_receiving_address_decode_hashed`].
unsafe fn decode_hashed(
    address: Slice,
    output_descriptor: Option<NonNull<HashedDescriptor>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_descriptor)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [address.extent()])?;
    // SAFETY: the caller lends `address` readable for the call.
    let bytes = unsafe { admission::input(address) }?;
    let descriptor = receiving::decode_hashed(bytes).map_err(decode_status)?;
    // SAFETY: `output` is admitted and separated from `address`.
    unsafe { admission::put(output, HashedDescriptor { bytes: descriptor.encode() }) };
    Ok(())
}

/// [`bittensor_metal_subtensor_receiving_address_decode_pq`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_subtensor_receiving_address_decode_pq`].
unsafe fn decode_pq(
    address: Slice,
    output_descriptor: Option<NonNull<PqDescriptor>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_descriptor)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [address.extent()])?;
    // SAFETY: the caller lends `address` readable for the call.
    let bytes = unsafe { admission::input(address) }?;
    let descriptor = receiving::decode_pq(bytes).map_err(decode_status)?;
    // SAFETY: `output` is admitted and separated from `address`.
    unsafe { admission::put(output, PqDescriptor { bytes: descriptor.encode() }) };
    Ok(())
}

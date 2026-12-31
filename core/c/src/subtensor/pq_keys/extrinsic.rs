//! `SubtensorSignature` (`3..=8`) signed v4 extrinsic encoding exports.

use core::ptr::NonNull;

use bittensor_subtensor::pq_keys::KeyAlg;
use bittensor_subtensor::pq_keys::signature::{EncodeError, SubtensorSignature};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::ecdsa::H256;
use crate::crypto::mldsa::{MlDsa65PublicKey, MlDsa65Signature};
use crate::crypto::mldsa44::MlDsa44Signature;
use crate::crypto::p384::{P384PublicKey, P384Signature};
use crate::crypto::slhdsa::SlhDsaShake128sSignature;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;
use crate::subtensor::pq_keys::CKeyCommitment;

/// Bytes of a 32-byte Substrate account identifier.
const ACCOUNT_BYTES: usize = 32;

/// Mirror of `BtSubtensorExtrinsicBody` (`extension`, `call`, `account`), zero padding on all ABIs.
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SubtensorExtrinsicBody {
    /// SCALE-encoded transaction extension bytes.
    pub extension: Slice,
    /// SCALE-encoded call bytes.
    pub call: Slice,
    /// Permanent 32-byte account identifier matching `MultiAddress::Id`.
    pub account: AccountId32,
}

const _: () = assert!(
    size_of::<SubtensorExtrinsicBody>() == 2 * size_of::<Slice>() + ACCOUNT_BYTES,
    "SubtensorExtrinsicBody has zero padding on every target ABI",
);

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::PqMlDsa65` (variant `3`).
///
/// # Safety
///
/// `body` and `signature`, when not null, are readable; `output` is writable; `output_written`,
/// when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_mldsa65_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature: Option<NonNull<MlDsa65Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_mldsa65(body, signature, output, output_written) })
}

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::P384Rolling` (variant `4`).
///
/// # Safety
///
/// `body`, `public_key`, `signature`, and `next_hash`, when not null, are readable; `output` is
/// writable; `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_p384_rolling_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<P384PublicKey>>,
    signature: Option<NonNull<P384Signature>>,
    next_hash: Option<NonNull<H256>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_p384_rolling(body, public_key, signature, next_hash, output, output_written)
    })
}

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::PqMlDsa65Reveal` (variant `5`).
///
/// # Safety
///
/// `body`, `public_key`, and `signature`, when not null, are readable; `output` is writable;
/// `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    signature: Option<NonNull<MlDsa65Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_mldsa65_reveal(body, public_key, signature, output, output_written)
    })
}

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::PqSlhDsaShake128s` (variant `6`).
///
/// # Safety
///
/// `body` and `signature`, when not null, are readable; `output` is writable; `output_written`,
/// when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_slhdsa_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature: Option<NonNull<SlhDsaShake128sSignature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_slhdsa(body, signature, output, output_written) })
}

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::P384RollingTransition` (variant `7`).
///
/// # Safety
///
/// `body`, `public_key`, `signature`, and `next_commitment`, when not null, are readable; `output`
/// is writable; `output_written`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_p384_transition_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<P384PublicKey>>,
    signature: Option<NonNull<P384Signature>>,
    next_commitment: Option<NonNull<CKeyCommitment>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        encode_p384_transition(body, public_key, signature, next_commitment, output, output_written)
    })
}

/// Encodes a signed v4 extrinsic carrying `SubtensorSignature::PqMlDsa44` (variant `8`).
///
/// # Safety
///
/// `body` and `signature`, when not null, are readable; `output` is writable; `output_written`,
/// when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_pq_keys_extrinsic_mldsa44_encode(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature: Option<NonNull<MlDsa44Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { encode_mldsa44(body, signature, output, output_written) })
}

/// Admitted extrinsic framing inputs shared across all six `SubtensorSignature` encoders.
struct FramedInputs<'call> {
    /// Permanent 32-byte account identifier.
    account: &'call [u8; ACCOUNT_BYTES],
    /// SCALE-encoded transaction extension bytes.
    extension: &'call [u8],
    /// SCALE-encoded call bytes.
    call: &'call [u8],
}

/// Maps `signature::EncodeError` to C API status codes.
const fn encode_error_status(failure: EncodeError) -> Status {
    match failure {
        EncodeError::BufferTooShort { required: _ } => Status::OutputTooSmall,
        EncodeError::LengthOverflow
        | EncodeError::SignerMismatch
        | EncodeError::InvalidCommitment => Status::InvalidArgument,
    }
}

/// Shared body writer after signature construction and separation checks.
///
/// Validates the signature before publishing `*output_written` or touching `output`.
///
/// # Safety
///
/// `output` and `output_written` are admitted, writable, and separated from every input.
unsafe fn finish_encode<'call>(
    inputs: &FramedInputs<'call>,
    sig: &SubtensorSignature<'call>,
    output: MutSlice,
    output_written: NonNull<usize>,
    separated: Separated,
) -> Result<(), Status> {
    let bound = sig.bind(inputs.account).map_err(encode_error_status)?;
    let required = bound
        .extrinsic_len(inputs.extension.len(), inputs.call.len())
        .ok_or(Status::InvalidArgument)?;
    // SAFETY: `output_written` is admitted and separated from every input.
    unsafe { admission::put(output_written, required) };
    if output.len < required {
        return Err(Status::OutputTooSmall);
    }
    // SAFETY: `output` has at least `required` writable bytes separated from all inputs.
    let target = unsafe { admission::output_zeroed(output, required, separated) }?;
    let written = bound
        .encode_extrinsic(inputs.extension, inputs.call, target)
        .map_err(encode_error_status)?;
    // SAFETY: `output_written` is admitted and separated.
    unsafe { admission::put(output_written, written) };
    Ok(())
}

/// [`bt_subtensor_pq_keys_extrinsic_mldsa65_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_mldsa65_encode`].
unsafe fn encode_mldsa65(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature_ptr: Option<NonNull<MlDsa65Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(signature_ptr)),
        ],
    )?;
    // SAFETY: `signature_ptr` is admitted and separated; alignment is 1.
    let MlDsa65Signature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    let sig =
        SubtensorSignature::PqMlDsa65 { signer: &carrier.account.bytes, signature: sig_bytes };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

/// [`bt_subtensor_pq_keys_extrinsic_p384_rolling_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_p384_rolling_encode`].
unsafe fn encode_p384_rolling(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<P384PublicKey>>,
    signature_ptr: Option<NonNull<P384Signature>>,
    next_hash: Option<NonNull<H256>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let public_key = admission::admitted(public_key)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let next_hash = admission::admitted(next_hash)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(signature_ptr)),
            Extent::pointee(Some(next_hash)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let P384PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let P384Signature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let H256 { bytes: next } = unsafe { next_hash.as_ref() };
    let sig = SubtensorSignature::P384Rolling { public_key: pk, signature: sig_bytes, next };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

/// [`bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_mldsa65_reveal_encode`].
unsafe fn encode_mldsa65_reveal(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    signature_ptr: Option<NonNull<MlDsa65Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let public_key = admission::admitted(public_key)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(signature_ptr)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let MlDsa65Signature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    let sig = SubtensorSignature::PqMlDsa65Reveal {
        signer: &carrier.account.bytes,
        public_key: pk,
        signature: sig_bytes,
    };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

/// [`bt_subtensor_pq_keys_extrinsic_slhdsa_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_slhdsa_encode`].
unsafe fn encode_slhdsa(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature_ptr: Option<NonNull<SlhDsaShake128sSignature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(signature_ptr)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let SlhDsaShake128sSignature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    let sig = SubtensorSignature::PqSlhDsaShake128s {
        signer: &carrier.account.bytes,
        signature: sig_bytes,
    };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

/// [`bt_subtensor_pq_keys_extrinsic_p384_transition_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_p384_transition_encode`].
unsafe fn encode_p384_transition(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    public_key: Option<NonNull<P384PublicKey>>,
    signature_ptr: Option<NonNull<P384Signature>>,
    next_commitment: Option<NonNull<CKeyCommitment>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let public_key = admission::admitted(public_key)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let next_commitment = admission::admitted(next_commitment)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(signature_ptr)),
            Extent::pointee(Some(next_commitment)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let P384PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let P384Signature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    // SAFETY: admitted and separated; alignment is 1.
    let commitment = unsafe { next_commitment.as_ref() };
    let alg = KeyAlg::parse_scale_index(commitment.alg).ok_or(Status::InvalidArgument)?;
    let sig = SubtensorSignature::P384RollingTransition {
        public_key: pk,
        signature: sig_bytes,
        next_alg: alg.protocol_byte(),
        next_hash: &commitment.hash.bytes,
    };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

/// [`bt_subtensor_pq_keys_extrinsic_mldsa44_encode`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_pq_keys_extrinsic_mldsa44_encode`].
unsafe fn encode_mldsa44(
    body: Option<NonNull<SubtensorExtrinsicBody>>,
    signature_ptr: Option<NonNull<MlDsa44Signature>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let body_ptr = admission::admitted_struct(body)?;
    let signature_ptr = admission::admitted(signature_ptr)?;
    let output_written = admission::admitted_struct(output_written)?;
    // SAFETY: `body_ptr` is admitted, aligned, and readable for the call.
    let carrier = unsafe { body_ptr.as_ref() };
    // SAFETY: the caller lends both slices readable for the call.
    let extension = unsafe { admission::input(carrier.extension) }?;
    // SAFETY: as above.
    let call = unsafe { admission::input(carrier.call) }?;
    let separated = admission::separate(
        [output.extent(), Extent::pointee(Some(output_written))],
        [
            Extent::pointee(Some(body_ptr)),
            carrier.extension.extent(),
            carrier.call.extent(),
            Extent::pointee(Some(signature_ptr)),
        ],
    )?;
    // SAFETY: admitted and separated; alignment is 1.
    let MlDsa44Signature { bytes: sig_bytes } = unsafe { signature_ptr.as_ref() };
    let sig =
        SubtensorSignature::PqMlDsa44 { signer: &carrier.account.bytes, signature: sig_bytes };
    let inputs = FramedInputs { account: &carrier.account.bytes, extension, call };
    // SAFETY: `output` and `output_written` are admitted and separated from all inputs.
    unsafe { finish_encode(&inputs, &sig, output, output_written, separated) }
}

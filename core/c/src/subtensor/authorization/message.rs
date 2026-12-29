//! The 138-byte `BTHMSG01` Hashed v1 arbitrary message signing and verification exports.
//!
//! Retains zero post-quantum cryptographic code, and keeps `sr25519` and `Ed25519` entry points
//! separate.

use core::ptr::NonNull;

use bittensor_subtensor::authorization::message::{
    self, EnvelopeRef, MessageSignError, MessageVerifyError,
};

use crate::admission;
use crate::crypto::account_ids::AccountId32;
use crate::crypto::sr25519::Sr25519SigningEntropy;
use crate::range::{Extent, Separated};
use crate::slice::{Scratch, Slice};
use crate::status::Status;
use crate::subtensor::authorization::{self, HashedMessageEnvelope, SubtensorMasterSeed};

/// Writes to `output_len` the scratch byte length required to sign or verify a `message_len`-byte
/// `BTHMSG01` message.
///
/// # Safety
///
/// `output_len`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hashed_message_scratch_len(
    message_len: usize,
    output_len: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { scratch_len(message_len, output_len) })
}

/// Returns the scratch alignment in bytes (`1`) required by `BTHMSG01` hashed-message exports.
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_subtensor_hashed_message_scratch_align() -> usize {
    1
}

/// Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `sr25519` generation 0.
/// Refuses `generation == 0`.
///
/// # Safety
///
/// `master` and `entropy`, when not null, are readable; `message` lends readable bytes; `scratch`
/// describes writable working memory; `output_envelope`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hashed_message_sign_sr25519(
    master: Option<NonNull<SubtensorMasterSeed>>,
    generation: u64,
    message_bytes: Slice,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    scratch: Scratch,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_sr25519(master, generation, message_bytes, entropy, scratch, output_envelope)
    })
}

/// Signs `message` into a 138-byte `BTHMSG01` envelope using Hashed v1 `Ed25519` generation 0.
/// Refuses `generation == 0`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_sign_sr25519`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hashed_message_sign_ed25519(
    master: Option<NonNull<SubtensorMasterSeed>>,
    generation: u64,
    message_bytes: Slice,
    scratch: Scratch,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_ed25519(master, generation, message_bytes, scratch, output_envelope)
    })
}

/// Verifies a 138-byte `BTHMSG01` `sr25519` message `*envelope` against `*expected_account` and
/// `message_bytes`.
///
/// # Safety
///
/// `envelope` and `expected_account`, when not null, are readable; `message_bytes` lends readable
/// bytes; `scratch` describes writable working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hashed_message_verify_sr25519(
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    expected_account: Option<NonNull<AccountId32>>,
    message_bytes: Slice,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        verify_sr25519(envelope, expected_account, message_bytes, scratch)
    })
}

/// Verifies a 138-byte `BTHMSG01` `Ed25519` message `*envelope` against `*expected_account` and
/// `message_bytes`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_verify_sr25519`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_subtensor_hashed_message_verify_ed25519(
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    expected_account: Option<NonNull<AccountId32>>,
    message_bytes: Slice,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        verify_ed25519(envelope, expected_account, message_bytes, scratch)
    })
}

/// [`bt_subtensor_hashed_message_scratch_len`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_scratch_len`].
unsafe fn scratch_len(
    message_len: usize,
    output_len: Option<NonNull<usize>>,
) -> Result<(), Status> {
    let output = admission::admitted(output_len)?;
    let required = message::payload_len(message_len).ok_or(Status::InvalidArgument)?;
    // SAFETY: `output` is admitted and the caller guarantees the write.
    unsafe { admission::put(output, required) };
    Ok(())
}

/// Maps `BTHMSG01` signing errors to C API statuses.
const fn sign_status(failure: MessageSignError) -> Status {
    match failure {
        MessageSignError::GenerationZeroNotRetired | MessageSignError::MessageTooLarge => {
            Status::InvalidArgument
        }
        MessageSignError::InvalidSignature => Status::CryptoMalformed,
        MessageSignError::ScratchTooSmall { required: _ } => Status::InsufficientScratch,
    }
}

/// Maps `BTHMSG01` verification errors to C API statuses.
const fn verify_status(failure: MessageVerifyError) -> Status {
    match failure {
        MessageVerifyError::MessageTooLarge => Status::InvalidArgument,
        MessageVerifyError::ScratchTooSmall { required: _ } => Status::InsufficientScratch,
        MessageVerifyError::AccountMismatch
        | MessageVerifyError::CommitmentMismatch
        | MessageVerifyError::InvalidSignature
        | MessageVerifyError::SchemeMismatch => Status::CryptoVerificationFailed,
    }
}

/// Admits and zero-initializes caller scratch for `message_len` bytes of transcript.
///
/// # Safety
///
/// `scratch` is separated from every other buffer of the call.
unsafe fn prepare_scratch<'call>(
    message_len: usize,
    scratch: Scratch,
    separated: Separated,
) -> Result<&'call mut [u8], Status> {
    let required = message::payload_len(message_len).ok_or(Status::InvalidArgument)?;
    if scratch.len < required {
        return Err(Status::InsufficientScratch);
    }
    // SAFETY: `scratch` is separated and holds at least `required` writable bytes.
    unsafe { admission::output_zeroed(scratch.bytes(), required, separated) }
}

/// [`bt_subtensor_hashed_message_sign_sr25519`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_sign_sr25519`].
unsafe fn sign_sr25519(
    master: Option<NonNull<SubtensorMasterSeed>>,
    generation: u64,
    message_bytes: Slice,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    scratch: Scratch,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
) -> Result<(), Status> {
    let master = admission::admitted(master)?;
    let entropy = admission::admitted(entropy)?;
    let output = admission::admitted(output_envelope)?;
    // SAFETY: the caller lends `message_bytes` readable for the call.
    let message = unsafe { admission::input(message_bytes) }?;
    let separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output))],
        [Extent::pointee(Some(master)), message_bytes.extent(), Extent::pointee(Some(entropy))],
    )?;
    // SAFETY: `scratch` is separated from all inputs and `output`.
    let working = unsafe { prepare_scratch(message.len(), scratch, separated) }?;
    // SAFETY: `master` and `entropy` are admitted and separated.
    let master_seed = unsafe { authorization::lent_master(master) };
    // SAFETY: as above; alignment is 1.
    let Sr25519SigningEntropy { bytes: rnd } = unsafe { entropy.as_ref() };
    let mut encoded = [0_u8; message::ENVELOPE_BYTES];
    message::sign_sr25519(master_seed, generation, message, rnd, working, &mut encoded)
        .map_err(sign_status)?;
    // SAFETY: `output` is admitted and separated; written only on Ok.
    unsafe { admission::put(output, HashedMessageEnvelope { bytes: encoded }) };
    Ok(())
}

/// [`bt_subtensor_hashed_message_sign_ed25519`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_sign_ed25519`].
unsafe fn sign_ed25519(
    master: Option<NonNull<SubtensorMasterSeed>>,
    generation: u64,
    message_bytes: Slice,
    scratch: Scratch,
    output_envelope: Option<NonNull<HashedMessageEnvelope>>,
) -> Result<(), Status> {
    let master = admission::admitted(master)?;
    let output = admission::admitted(output_envelope)?;
    // SAFETY: the caller lends `message_bytes` readable for the call.
    let message = unsafe { admission::input(message_bytes) }?;
    let separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output))],
        [Extent::pointee(Some(master)), message_bytes.extent()],
    )?;
    // SAFETY: `scratch` is separated from all inputs and `output`.
    let working = unsafe { prepare_scratch(message.len(), scratch, separated) }?;
    // SAFETY: `master` is admitted and separated.
    let master_seed = unsafe { authorization::lent_master(master) };
    let mut encoded = [0_u8; message::ENVELOPE_BYTES];
    message::sign_ed25519(master_seed, generation, message, working, &mut encoded)
        .map_err(sign_status)?;
    // SAFETY: `output` is admitted and separated; written only on Ok.
    unsafe { admission::put(output, HashedMessageEnvelope { bytes: encoded }) };
    Ok(())
}

/// [`bt_subtensor_hashed_message_verify_sr25519`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_verify_sr25519`].
unsafe fn verify_sr25519(
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    expected_account: Option<NonNull<AccountId32>>,
    message_bytes: Slice,
    scratch: Scratch,
) -> Result<(), Status> {
    let envelope = admission::admitted(envelope)?;
    let expected = admission::admitted(expected_account)?;
    // SAFETY: the caller lends `message_bytes` readable for the call.
    let message = unsafe { admission::input(message_bytes) }?;
    let separated = admission::separate(
        [scratch.extent()],
        [Extent::pointee(Some(envelope)), Extent::pointee(Some(expected)), message_bytes.extent()],
    )?;
    // SAFETY: `envelope` and `expected` are admitted and separated; alignment is 1.
    let HashedMessageEnvelope { bytes: env_bytes } = unsafe { envelope.as_ref() };
    // SAFETY: as above.
    let AccountId32 { bytes: account } = unsafe { expected.as_ref() };
    let parsed = EnvelopeRef::parse(env_bytes).map_err(|_err| Status::CryptoMalformed)?;
    // SAFETY: `scratch` is separated from every input.
    let working = unsafe { prepare_scratch(message.len(), scratch, separated) }?;
    message::verify_sr25519(&parsed, account, message, working).map_err(verify_status)
}

/// [`bt_subtensor_hashed_message_verify_ed25519`] with `?`.
///
/// # Safety
///
/// As [`bt_subtensor_hashed_message_verify_ed25519`].
unsafe fn verify_ed25519(
    envelope: Option<NonNull<HashedMessageEnvelope>>,
    expected_account: Option<NonNull<AccountId32>>,
    message_bytes: Slice,
    scratch: Scratch,
) -> Result<(), Status> {
    let envelope = admission::admitted(envelope)?;
    let expected = admission::admitted(expected_account)?;
    // SAFETY: the caller lends `message_bytes` readable for the call.
    let message = unsafe { admission::input(message_bytes) }?;
    let separated = admission::separate(
        [scratch.extent()],
        [Extent::pointee(Some(envelope)), Extent::pointee(Some(expected)), message_bytes.extent()],
    )?;
    // SAFETY: `envelope` and `expected` are admitted and separated; alignment is 1.
    let HashedMessageEnvelope { bytes: env_bytes } = unsafe { envelope.as_ref() };
    // SAFETY: as above.
    let AccountId32 { bytes: account } = unsafe { expected.as_ref() };
    let parsed = EnvelopeRef::parse(env_bytes).map_err(|_err| Status::CryptoMalformed)?;
    // SAFETY: `scratch` is separated from every input.
    let working = unsafe { prepare_scratch(message.len(), scratch, separated) }?;
    message::verify_ed25519(&parsed, account, message, working).map_err(verify_status)
}

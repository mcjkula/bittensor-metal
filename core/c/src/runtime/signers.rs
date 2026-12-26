//! The signing exports: each signs a transaction with a key the caller lends in place
//! (SECRET-4) and writes its signed extrinsic.

use core::ptr::NonNull;

use crypto::ed25519::{self, Seed};
use crypto::secp256k1::{PrivateKey, ecdsa};
use crypto::sr25519::{self, Keypair};
use crypto::ss58;
use runtime::extrinsic::message::Payload;
use runtime::extrinsic::sign::{self, SignError};

use crate::admission;
use crate::crypto::ecdsa::EcdsaPrivateKey;
use crate::crypto::ed25519::Ed25519Seed;
use crate::crypto::sr25519::{Sr25519Keypair, Sr25519SigningEntropy};
use crate::metadata::handle::{self, AdmittedMetadata, Metadata};
use crate::metadata::query;
use crate::range::{Extent, Separated};
use crate::runtime::{RuntimeTransaction, Written};
use crate::slice::{self, MutSlice, Slice};
use crate::status::Status;

/// What a signing export reads and writes once its arguments are admitted.
struct Signing<'call> {
    /// The admitted metadata handle.
    bound: AdmittedMetadata,
    /// The transaction.
    payload: Payload<'call>,
    /// The written length.
    written: NonNull<usize>,
    /// The output.
    output: MutSlice,
    /// Evidence that the output and length destination are separated from every other buffer.
    separated: Separated,
}

/// Writes the Ed25519 identity of a complete Substrate signing message.
/// # Errors
/// [`Status::CryptoMalformed`] when the nonce's commitment is the identity.
pub fn ed25519_identity(
    seed: &Ed25519Seed,
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; ed25519::SIGNATURE_BYTES],
) -> Result<(), Status> {
    // SAFETY: both types have the same layout of initialized bytes and need no alignment.
    let secret = unsafe { NonNull::from_ref(seed).cast::<Seed>().as_ref() };
    sign::ed25519_message(secret, message, account, signature)
        .map_err(|_failure| Status::CryptoMalformed)
}

/// Writes the sr25519 identity of a complete Substrate signing message.
/// # Errors
/// [`Status::CryptoMalformed`] when the witness scalar is zero.
pub fn sr25519_identity(
    keypair: &Sr25519Keypair,
    entropy: &Sr25519SigningEntropy,
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; sr25519::SIGNATURE_BYTES],
) -> Result<(), Status> {
    // SAFETY: both types have the same layout of initialized bytes and need no alignment.
    let secret = unsafe { NonNull::from_ref(keypair).cast::<Keypair>().as_ref() };
    sign::sr25519_message(secret, &entropy.bytes, message, account, signature)
        .map_err(|_failure| Status::CryptoMalformed)
}

/// Writes the ECDSA identity of a complete Substrate signing message.
/// # Errors
/// [`Status::CryptoMalformed`] when the key is zero or not below the group order.
pub fn ecdsa_identity(
    private_key: &EcdsaPrivateKey,
    message: &[u8],
    account: &mut [u8; ss58::ACCOUNT_ID_BYTES],
    signature: &mut [u8; ecdsa::SIGNATURE_BYTES],
) -> Result<(), Status> {
    // SAFETY: both types have the same layout of initialized bytes and need no alignment.
    let secret = unsafe { NonNull::from_ref(private_key).cast::<PrivateKey>().as_ref() };
    sign::ecdsa_message(secret, message, account, signature)
        .map_err(|_failure| Status::CryptoMalformed)
}

/// Signs a transaction with an Ed25519 seed and writes its signed extrinsic.
///
/// # Safety
///
/// As [the payload export][payload]; `seed`, when not null, is readable and unchanged for
/// the call.
///
/// [payload]: super::construction::bittensor_metal_runtime_signing_payload_encode
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_ed25519_sign(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    extension: Slice,
    implicit: Slice,
    seed: Option<NonNull<Ed25519Seed>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        seed_signed(
            metadata,
            &RuntimeTransaction { call, extension, implicit },
            seed,
            &Written { output, written: output_written },
        )
    })
}

/// Signs a transaction with an sr25519 keypair and fresh entropy and writes its signed
/// extrinsic. The keypair is used directly without prior keypair validation.
///
/// # Safety
///
/// As [the payload export][payload]; `transaction`, when not null and aligned, is readable along
/// with its slices; `keypair` and `entropy`, when not null, are readable and unchanged for the
/// call.
///
/// [payload]: super::construction::bittensor_metal_runtime_signing_payload_encode
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_sr25519_sign(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    keypair: Option<NonNull<Sr25519Keypair>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        keypair_signed(
            metadata,
            transaction,
            keypair,
            entropy,
            &Written { output, written: output_written },
        )
    })
}

/// Signs a transaction with a secp256k1 private key and writes its signed extrinsic.
///
/// # Safety
///
/// As [the payload export][payload]; `private_key`, when not null, is readable and
/// unchanged for the call.
///
/// [payload]: super::construction::bittensor_metal_runtime_signing_payload_encode
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_runtime_extrinsic_ecdsa_sign(
    metadata: Option<NonNull<Metadata>>,
    call: Slice,
    extension: Slice,
    implicit: Slice,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output: MutSlice,
    output_written: Option<NonNull<usize>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        private_key_signed(
            metadata,
            &RuntimeTransaction { call, extension, implicit },
            private_key,
            &Written { output, written: output_written },
        )
    })
}

/// Signs with an Ed25519 seed.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_ed25519_sign`].
unsafe fn seed_signed(
    metadata: Option<NonNull<Metadata>>,
    parts: &RuntimeTransaction,
    seed: Option<NonNull<Ed25519Seed>>,
    output_written: &Written,
) -> Result<(), Status> {
    let lent_seed = admission::admitted(seed)?;
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted_call =
        unsafe { signing(metadata, parts, [Extent::pointee(seed)], output_written) }?;
    // SAFETY: the seed is admitted, borrowed in place for the call (SECRET-4), and the carrier
    // is its bytes, as `Seed` is (both asserted).
    let signer = unsafe { lent_seed.cast::<Seed>().as_ref() };
    let Signing { bound, payload, written, output, separated } = admitted_call;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let length = sign::ed25519_in_view_with(&opened, &payload, signer, output.len, |needed| {
        if output.len < needed {
            return None;
        }
        // SAFETY: `output` is separated from every other buffer, holds `needed` bytes, and signing
        // has already succeeded; zeroing initializes caller memory before `&mut [u8]`.
        unsafe { admission::output_zeroed(output, needed, separated) }.ok()
    })
    .map_err(failure_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// Signs with an sr25519 keypair.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_sr25519_sign`].
unsafe fn keypair_signed(
    metadata: Option<NonNull<Metadata>>,
    transaction: Option<NonNull<RuntimeTransaction>>,
    keypair: Option<NonNull<Sr25519Keypair>>,
    entropy: Option<NonNull<Sr25519SigningEntropy>>,
    output_written: &Written,
) -> Result<(), Status> {
    let lent_keypair = admission::admitted(keypair)?;
    let lent_entropy = admission::admitted(entropy)?;
    let transaction = slice::aligned(transaction).map_err(Status::pointer)?;
    let writable = output_written.extents();
    let _: Separated = admission::separate(writable, [Extent::pointee(Some(transaction))])?;
    // SAFETY: `transaction` is admitted aligned, separated from writable buffers, and readable.
    let parts = unsafe { transaction.read() };
    let secrets = [Extent::pointee(keypair), Extent::pointee(entropy)];
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted_call = unsafe { signing(metadata, &parts, secrets, output_written) }?;
    // SAFETY: the keypair is admitted, borrowed in place for the call (SECRET-4), and the
    // carrier is its bytes, as `Keypair` is (both asserted).
    let signer = unsafe { lent_keypair.cast::<Keypair>().as_ref() };
    // SAFETY: the entropy is admitted, needs no alignment, and the caller guarantees the read.
    let Sr25519SigningEntropy { bytes: randomness } = unsafe { lent_entropy.as_ref() };
    let Signing { bound, payload, written, output, separated } = admitted_call;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let length =
        sign::sr25519_in_view_with(&opened, &payload, signer, randomness, output.len, |needed| {
            if output.len < needed {
                return None;
            }
            // SAFETY: `output` is separated from every other buffer, holds `needed` bytes, and
            // signing has already succeeded; zeroing initializes caller memory before `&mut [u8]`.
            unsafe { admission::output_zeroed(output, needed, separated) }.ok()
        })
        .map_err(failure_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// Signs with a secp256k1 private key.
///
/// # Safety
///
/// As [`bittensor_metal_runtime_extrinsic_ecdsa_sign`].
unsafe fn private_key_signed(
    metadata: Option<NonNull<Metadata>>,
    parts: &RuntimeTransaction,
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    output_written: &Written,
) -> Result<(), Status> {
    let lent_key = admission::admitted(private_key)?;
    // SAFETY: the caller's guarantees pass on unchanged.
    let admitted_call =
        unsafe { signing(metadata, parts, [Extent::pointee(private_key)], output_written) }?;
    // SAFETY: the key is admitted, borrowed in place for the call (SECRET-4), and the carrier
    // is its bytes, as `PrivateKey` is (both asserted).
    let signer = unsafe { lent_key.cast::<PrivateKey>().as_ref() };
    let Signing { bound, payload, written, output, separated } = admitted_call;
    // SAFETY: the handle is admitted and its bytes stay as init left them.
    let opened = unsafe { bound.view() }?;
    let length = sign::ecdsa_in_view_with(&opened, &payload, signer, output.len, |needed| {
        if output.len < needed {
            return None;
        }
        // SAFETY: `output` is separated from every other buffer, holds `needed` bytes, and signing
        // has already succeeded; zeroing initializes caller memory before `&mut [u8]`.
        unsafe { admission::output_zeroed(output, needed, separated) }.ok()
    })
    .map_err(failure_status);
    // SAFETY: the out-parameter is admitted and separated from every buffer.
    unsafe { crate::runtime::publish_length(written, length) }
}

/// Admits the handle, the secrets and the buffers of a signing export in precedence order after
/// the secrets: the handle, every buffer, then each slice.
///
/// # Safety
///
/// As [the payload export][payload]; each secret extent is readable.
///
/// [payload]: super::construction::bittensor_metal_runtime_signing_payload_encode
unsafe fn signing<'call, const SECRETS: usize>(
    metadata: Option<NonNull<Metadata>>,
    parts: &RuntimeTransaction,
    secrets: [Extent; SECRETS],
    output_written: &Written,
) -> Result<Signing<'call>, Status> {
    // SAFETY: the caller guarantees a handle the init export wrote.
    let bound = unsafe { handle::admit_metadata(metadata) }?;
    let writable = output_written.extents();
    let separated = query::separate_metadata_slices(&bound, &writable, &parts.extents())?;
    let separated = admission::check_borrowed_slices(&writable, &secrets, separated)?;
    // SAFETY: the caller guarantees the slices are readable.
    let payload = unsafe { parts.payload() }?;
    let written = admission::admitted(output_written.written)?;
    Ok(Signing { bound, payload, written, output: output_written.output, separated })
}

/// The status and required length of a signing export; a key that signs nothing is malformed.
const fn failure_status<E: Copy>(failure: SignError<E>) -> (Status, usize) {
    match failure {
        SignError::InvalidSignedExtensions(values) => {
            (crate::runtime::signed_extensions_status(values), 0)
        }
        SignError::InvalidCall(walk) => (crate::runtime::walk_status(walk), 0),
        SignError::TooLarge => (Status::InvalidArgument, 0),
        SignError::InvalidAddressTag(tag) | SignError::InvalidSignatureTag(tag) => {
            (crate::runtime::tag_status(tag), 0)
        }
        SignError::Sign(_) => (Status::CryptoMalformed, 0),
        SignError::OutputTooSmall { required } => (Status::OutputTooSmall, required),
    }
}

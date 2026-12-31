//! The FIPS 205 `SLH-DSA-SHAKE-128s` exports and mirrors of the header's SLH-DSA carriers.
//!
//! Link-isolated from every classical, ML-DSA, P-384, and Falcon export.

use core::fmt;
use core::ptr::NonNull;

use bittensor_crypto::slhdsa::{self, SignError};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::Slice;
use crate::status::Status;

/// A secret 48-byte `SLH-DSA-SHAKE-128s` key-generation seed (`SK.seed || SK.prf || PK.seed`).
#[repr(C)]
pub struct SlhDsaShake128sSeed {
    /// Combined 48-byte seed.
    pub bytes: [u8; slhdsa::SEED_BYTES],
}

impl fmt::Debug for SlhDsaShake128sSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlhDsaShake128sSeed(<redacted>)")
    }
}

/// Secret 16-byte `SLH-DSA-SHAKE-128s` per-signature hedging randomness (`opt_rand`).
#[repr(C)]
pub struct SlhDsaShake128sRandomness {
    /// Hedging randomness `opt_rand`.
    pub bytes: [u8; slhdsa::RND_BYTES],
}

impl fmt::Debug for SlhDsaShake128sRandomness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlhDsaShake128sRandomness(<redacted>)")
    }
}

/// An encoded 32-byte `SLH-DSA-SHAKE-128s` public key (`PK.seed || PK.root`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SlhDsaShake128sPublicKey {
    /// FIPS 205 encoding `PK.seed || PK.root`.
    pub bytes: [u8; slhdsa::PUBLIC_KEY_BYTES],
}

/// A secret 64-byte `SLH-DSA-SHAKE-128s` secret key (`SK.seed || SK.prf || PK.seed || PK.root`).
#[repr(C)]
pub struct SlhDsaShake128sSecretKey {
    /// FIPS 205 secret key encoding.
    pub bytes: [u8; slhdsa::SECRET_KEY_BYTES],
}

impl fmt::Debug for SlhDsaShake128sSecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("SlhDsaShake128sSecretKey(<redacted>)")
    }
}

/// An encoded 7,856-byte `SLH-DSA-SHAKE-128s` signature (`R || SIG_FORS || SIG_HT`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SlhDsaShake128sSignature {
    /// FIPS 205 signature encoding.
    pub bytes: [u8; slhdsa::SIGNATURE_BYTES],
}

const _: () = assert!(
    size_of::<SlhDsaShake128sSeed>() == slhdsa::SEED_BYTES
        && size_of::<SlhDsaShake128sRandomness>() == slhdsa::RND_BYTES
        && size_of::<SlhDsaShake128sPublicKey>() == slhdsa::PUBLIC_KEY_BYTES
        && size_of::<SlhDsaShake128sSecretKey>() == slhdsa::SECRET_KEY_BYTES
        && size_of::<SlhDsaShake128sSignature>() == slhdsa::SIGNATURE_BYTES
        && align_of::<SlhDsaShake128sSeed>() == 1
        && align_of::<SlhDsaShake128sRandomness>() == 1
        && align_of::<SlhDsaShake128sPublicKey>() == 1
        && align_of::<SlhDsaShake128sSecretKey>() == 1
        && align_of::<SlhDsaShake128sSignature>() == 1,
    "SLH-DSA-SHAKE-128s carriers are exact-size byte arrays with alignment 1",
);

/// Derives an `SLH-DSA-SHAKE-128s` key pair from `*seed`.
///
/// # Safety
///
/// `seed`, when not null, is readable; `output_public_key` and `output_secret_key`, when not
/// null, are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_slhdsa_shake128s_keygen(
    seed: Option<NonNull<SlhDsaShake128sSeed>>,
    output_public_key: Option<NonNull<SlhDsaShake128sPublicKey>>,
    output_secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keygen(seed, output_public_key, output_secret_key) })
}

/// Signs `message` deterministically under pure-mode `context` with `*secret_key`.
///
/// # Safety
///
/// `secret_key`, when not null, is readable; `context` and `message` lend readable bytes;
/// `output_signature`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_slhdsa_shake128s_sign_deterministic(
    secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
    context: Slice,
    message: Slice,
    output_signature: Option<NonNull<SlhDsaShake128sSignature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign(secret_key, context, message, None, output_signature) })
}

/// Signs `message` under pure-mode `context` with `*secret_key` and caller hedging `*randomness`.
///
/// # Safety
///
/// `secret_key` and `randomness`, when not null, are readable; `context` and `message` lend
/// readable bytes; `output_signature`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_slhdsa_shake128s_sign_hedged(
    secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<SlhDsaShake128sRandomness>>,
    output_signature: Option<NonNull<SlhDsaShake128sSignature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_hedged(secret_key, context, message, randomness, output_signature)
    })
}

/// Verifies a pure-mode `SLH-DSA-SHAKE-128s` `*signature` over `context` and `message`.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are readable; `context` and `message` lend
/// readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_slhdsa_shake128s_verify(
    signature: Option<NonNull<SlhDsaShake128sSignature>>,
    public_key: Option<NonNull<SlhDsaShake128sPublicKey>>,
    context: Slice,
    message: Slice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, context, message) })
}

/// [`bt_crypto_slhdsa_shake128s_keygen`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_slhdsa_shake128s_keygen`].
unsafe fn keygen(
    seed: Option<NonNull<SlhDsaShake128sSeed>>,
    output_public_key: Option<NonNull<SlhDsaShake128sPublicKey>>,
    output_secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let mut public_key = admission::admitted(output_public_key)?;
    let mut secret_key = admission::admitted(output_secret_key)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(public_key)), Extent::pointee(Some(secret_key))],
        [Extent::pointee(Some(seed))],
    )?;
    // SAFETY: `seed` is admitted and separated from every output; alignment is 1.
    let SlhDsaShake128sSeed { bytes: seed_bytes } = unsafe { seed.as_ref() };
    // SAFETY: `public_key` is admitted, separated, alignment 1, and `keygen_from_seed` is infallible.
    unsafe { public_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: `secret_key` is admitted, separated, alignment 1, and `keygen_from_seed` is infallible.
    unsafe { secret_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: `public_key` is initialized and exclusively lent.
    let public = unsafe { public_key.as_mut() };
    // SAFETY: `secret_key` is initialized and exclusively lent.
    let secret = unsafe { secret_key.as_mut() };
    slhdsa::keygen_from_seed(seed_bytes, &mut public.bytes, &mut secret.bytes);
    Ok(())
}

/// [`bt_crypto_slhdsa_shake128s_sign_hedged`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_slhdsa_shake128s_sign_hedged`].
unsafe fn sign_hedged(
    secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<SlhDsaShake128sRandomness>>,
    output_signature: Option<NonNull<SlhDsaShake128sSignature>>,
) -> Result<(), Status> {
    let randomness = admission::admitted(randomness)?;
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe { sign(secret_key, context, message, Some(randomness), output_signature) }
}

/// Shared signing body for deterministic and hedged `SLH-DSA-SHAKE-128s` signing.
///
/// # Safety
///
/// `secret_key` and `randomness`, when present, are readable; `context` and `message` lend
/// readable bytes; `output_signature`, when not null, is writable.
unsafe fn sign(
    secret_key: Option<NonNull<SlhDsaShake128sSecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<SlhDsaShake128sRandomness>>,
    output_signature: Option<NonNull<SlhDsaShake128sSignature>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let mut output_signature = admission::admitted(output_signature)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_signature))],
        [
            Extent::pointee(Some(secret_key)),
            context.extent(),
            message.extent(),
            Extent::pointee(randomness),
        ],
    )?;
    if context_bytes.len() > slhdsa::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `secret_key` is admitted and separated from `output_signature`; alignment is 1.
    let SlhDsaShake128sSecretKey { bytes: sk } = unsafe { secret_key.as_ref() };
    // SAFETY: `output_signature` is admitted, separated, alignment 1, and context length is already
    // validated so signing below cannot fail.
    unsafe { output_signature.as_ptr().write_bytes(0, 1) };
    // SAFETY: `output_signature` is initialized and exclusively lent.
    let output = unsafe { output_signature.as_mut() };
    let result = match randomness {
        Some(rnd_ptr) => {
            // SAFETY: `rnd_ptr` is admitted and separated from `output_signature`; alignment is 1.
            let SlhDsaShake128sRandomness { bytes: rnd } = unsafe { rnd_ptr.as_ref() };
            slhdsa::sign_hedged(sk, context_bytes, message_bytes, *rnd, &mut output.bytes)
        }
        None => slhdsa::sign_deterministic(sk, context_bytes, message_bytes, &mut output.bytes),
    };
    result.map_err(|SignError::ContextTooLong| Status::InvalidArgument)
}

/// [`bt_crypto_slhdsa_shake128s_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_slhdsa_shake128s_verify`].
unsafe fn verify(
    signature: Option<NonNull<SlhDsaShake128sSignature>>,
    public_key: Option<NonNull<SlhDsaShake128sPublicKey>>,
    context: Slice,
    message: Slice,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    if context_bytes.len() > slhdsa::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `public_key` is admitted; alignment is 1.
    let SlhDsaShake128sPublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted; alignment is 1.
    let SlhDsaShake128sSignature { bytes: sig } = unsafe { signature.as_ref() };
    if slhdsa::verify(pk, context_bytes, message_bytes, sig) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::boxed::Box;
    use alloc::format;
    use core::mem;

    use super::*;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    fn slhdsa_secret_carriers_redact_debug() {
        let seed = SlhDsaShake128sSeed { bytes: [0x11; slhdsa::SEED_BYTES] };
        let rnd = SlhDsaShake128sRandomness { bytes: [0x22; slhdsa::RND_BYTES] };
        let sk = SlhDsaShake128sSecretKey { bytes: [0x33; slhdsa::SECRET_KEY_BYTES] };
        assert_eq!(format!("{seed:?}"), "SlhDsaShake128sSeed(<redacted>)");
        assert_eq!(format!("{rnd:?}"), "SlhDsaShake128sRandomness(<redacted>)");
        assert_eq!(format!("{sk:?}"), "SlhDsaShake128sSecretKey(<redacted>)");
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn slhdsa_round_trip_uninit_outputs_and_rejections() {
        let seed = SlhDsaShake128sSeed { bytes: [0x77; slhdsa::SEED_BYTES] };
        let mut pk_uninit = mem::MaybeUninit::<SlhDsaShake128sPublicKey>::uninit();
        let mut sk_uninit = mem::MaybeUninit::<SlhDsaShake128sSecretKey>::uninit();
        // SAFETY: uninitialized outputs are separated from `seed`.
        let kg_status = unsafe {
            bt_crypto_slhdsa_shake128s_keygen(
                Some(NonNull::from(&seed)),
                NonNull::new(pk_uninit.as_mut_ptr()),
                NonNull::new(sk_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(kg_status, Status::Ok);
        // SAFETY: initialized by `keygen`.
        let pk = unsafe { pk_uninit.assume_init() };
        // SAFETY: initialized by `keygen`.
        let sk = unsafe { sk_uninit.assume_init() };

        let context = b"bittensor/pq-keys/v1/transaction";
        let message = b"release-607-slhdsa";
        let mut sig_uninit = Box::new(mem::MaybeUninit::<SlhDsaShake128sSignature>::uninit());
        // SAFETY: all inputs and outputs are distinct.
        let sign_status = unsafe {
            bt_crypto_slhdsa_shake128s_sign_deterministic(
                Some(NonNull::from(&sk)),
                lent(context),
                lent(message),
                NonNull::new(sig_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(sign_status, Status::Ok);
        // SAFETY: initialized by `sign_deterministic`.
        let mut sig = unsafe { sig_uninit.assume_init() };

        // SAFETY: inputs are readable.
        let ver_status = unsafe {
            bt_crypto_slhdsa_shake128s_verify(
                Some(NonNull::from(&*sig)),
                Some(NonNull::from(&pk)),
                lent(context),
                lent(message),
            )
        };
        assert_eq!(ver_status, Status::Ok);

        sig.bytes[0] ^= 1;
        // SAFETY: inputs are readable.
        let bad_status = unsafe {
            bt_crypto_slhdsa_shake128s_verify(
                Some(NonNull::from(&*sig)),
                Some(NonNull::from(&pk)),
                lent(context),
                lent(message),
            )
        };
        assert_eq!(bad_status, Status::CryptoVerificationFailed);

        let long_ctx = [0_u8; slhdsa::MAX_CONTEXT_BYTES + 1];
        // SAFETY: oversized context is rejected without writing output.
        let long_status = unsafe {
            bt_crypto_slhdsa_shake128s_sign_deterministic(
                Some(NonNull::from(&sk)),
                lent(&long_ctx),
                lent(message),
                Some(NonNull::from(&mut *sig)),
            )
        };
        assert_eq!(long_status, Status::InvalidArgument);
    }
}

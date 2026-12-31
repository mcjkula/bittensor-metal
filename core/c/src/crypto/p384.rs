//! NIST P-384 (`secp384r1`) ECDSA exports and mirrors of the header's P-384 carriers.
//!
//! Link-isolated from every classical, ML-DSA, SLH-DSA, and Falcon export.

use core::fmt;
use core::ptr::NonNull;

use bittensor_crypto::p384::{self, PrivateKey, PrivateKeyError};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::Slice;
use crate::status::Status;

/// A secret 48-byte big-endian P-384 private key scalar (`BtP384PrivateKey`).
#[repr(C)]
pub struct P384PrivateKey {
    /// Big-endian scalar bytes in `[1, n - 1]`.
    pub bytes: [u8; p384::PRIVATE_KEY_BYTES],
}

impl fmt::Debug for P384PrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("P384PrivateKey(<redacted>)")
    }
}

/// A 49-byte compressed SEC1 P-384 public key (`BtP384PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct P384PublicKey {
    /// Compressed SEC1 encoding (`0x02`/`0x03` || 48-byte big-endian `x`).
    pub bytes: [u8; p384::PUBLIC_KEY_BYTES],
}

/// A 96-byte canonical low-S P-384 ECDSA signature (`BtP384Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct P384Signature {
    /// Big-endian `r[48] || s[48]` with `1 <= s <= (n - 1) / 2`.
    pub bytes: [u8; p384::SIGNATURE_BYTES],
}

/// A 48-byte SHA-384 prehash digest (`BtP384Prehash`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct P384Prehash {
    /// Big-endian 48-byte digest.
    pub bytes: [u8; p384::PREHASH_BYTES],
}

const _: () = assert!(
    size_of::<P384PrivateKey>() == p384::PRIVATE_KEY_BYTES
        && size_of::<P384PublicKey>() == p384::PUBLIC_KEY_BYTES
        && size_of::<P384Signature>() == p384::SIGNATURE_BYTES
        && size_of::<P384Prehash>() == p384::PREHASH_BYTES
        && align_of::<P384PrivateKey>() == 1
        && align_of::<P384PublicKey>() == 1
        && align_of::<P384Signature>() == 1
        && align_of::<P384Prehash>() == 1,
    "P-384 carriers are exact-size byte arrays with alignment 1",
);

/// Derives the 49-byte compressed SEC1 public key of `*private_key`.
///
/// # Safety
///
/// `private_key`, when not null, is readable; `output_public_key`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_public_key_derive(
    private_key: Option<NonNull<P384PrivateKey>>,
    output_public_key: Option<NonNull<P384PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_derive(private_key, output_public_key) })
}

/// Validates whether `*public_key` is a valid 49-byte compressed SEC1 P-384 curve point.
///
/// # Safety
///
/// `public_key`, when not null, is readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_public_key_validate(
    public_key: Option<NonNull<P384PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_validate(public_key) })
}

/// Signs a 48-byte SHA-384 `*prehash` deterministically (RFC 6979 HMAC-SHA-384, canonical low-S).
///
/// # Safety
///
/// `private_key` and `prehash`, when not null, are readable; `output_signature`, when not null,
/// is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_sign_prehash(
    private_key: Option<NonNull<P384PrivateKey>>,
    prehash: Option<NonNull<P384Prehash>>,
    output_signature: Option<NonNull<P384Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign_prehash(private_key, prehash, output_signature) })
}

/// Hashes `message` with SHA-384 and signs the digest deterministically (RFC 6979, low-S).
///
/// # Safety
///
/// `private_key`, when not null, is readable; `message` lends readable bytes; `output_signature`,
/// when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_sign_message(
    private_key: Option<NonNull<P384PrivateKey>>,
    message: Slice,
    output_signature: Option<NonNull<P384Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign_message(private_key, message, output_signature) })
}

/// Verifies a canonical low-S P-384 `*signature` over a 48-byte `*prehash` under `*public_key`.
///
/// # Safety
///
/// `signature`, `public_key`, and `prehash`, when not null, are readable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_verify_prehash(
    signature: Option<NonNull<P384Signature>>,
    public_key: Option<NonNull<P384PublicKey>>,
    prehash: Option<NonNull<P384Prehash>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_prehash(signature, public_key, prehash) })
}

/// Hashes `message` with SHA-384 and verifies a canonical low-S P-384 `*signature`.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are readable; `message` lends readable bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_p384_verify_message(
    signature: Option<NonNull<P384Signature>>,
    public_key: Option<NonNull<P384PublicKey>>,
    message: Slice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_message(signature, public_key, message) })
}

/// [`bt_crypto_p384_public_key_derive`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_public_key_derive`].
unsafe fn public_key_derive(
    private_key: Option<NonNull<P384PrivateKey>>,
    output_public_key: Option<NonNull<P384PublicKey>>,
) -> Result<(), Status> {
    let private_key = admission::admitted(private_key)?;
    let output_public_key = admission::admitted(output_public_key)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_public_key))],
        [Extent::pointee(Some(private_key))],
    )?;
    // SAFETY: `private_key` is admitted and separated from `output_public_key`; alignment is 1.
    let P384PrivateKey { bytes: key_bytes } = unsafe { private_key.as_ref() };
    let mut secret = PrivateKey::ZERO;
    secret.fill(key_bytes);
    let derived = p384::public_key_derive(&secret)
        .map_err(|PrivateKeyError::InvalidPrivateKey| Status::CryptoMalformed)?;
    // SAFETY: `output_public_key` is admitted and separated from `private_key`.
    unsafe { admission::put(output_public_key, P384PublicKey { bytes: derived }) };
    Ok(())
}

/// [`bt_crypto_p384_public_key_validate`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_public_key_validate`].
unsafe fn public_key_validate(public_key: Option<NonNull<P384PublicKey>>) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    // SAFETY: `public_key` is admitted; alignment is 1.
    let P384PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    if p384::validate_public_key(pk) { Ok(()) } else { Err(Status::CryptoMalformed) }
}

/// [`bt_crypto_p384_sign_prehash`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_sign_prehash`].
unsafe fn sign_prehash(
    private_key: Option<NonNull<P384PrivateKey>>,
    prehash: Option<NonNull<P384Prehash>>,
    output_signature: Option<NonNull<P384Signature>>,
) -> Result<(), Status> {
    let private_key = admission::admitted(private_key)?;
    let prehash = admission::admitted(prehash)?;
    let output_signature = admission::admitted(output_signature)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_signature))],
        [Extent::pointee(Some(private_key)), Extent::pointee(Some(prehash))],
    )?;
    // SAFETY: `private_key` is admitted and separated from output; alignment is 1.
    let P384PrivateKey { bytes: key_bytes } = unsafe { private_key.as_ref() };
    // SAFETY: `prehash` is admitted and separated from output; alignment is 1.
    let P384Prehash { bytes: digest } = unsafe { prehash.as_ref() };
    let mut secret = PrivateKey::ZERO;
    secret.fill(key_bytes);
    let mut signature = [0_u8; p384::SIGNATURE_BYTES];
    p384::sign_prehash(&secret, digest, &mut signature)
        .map_err(|PrivateKeyError::InvalidPrivateKey| Status::CryptoMalformed)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_signature, P384Signature { bytes: signature }) };
    Ok(())
}

/// [`bt_crypto_p384_sign_message`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_sign_message`].
unsafe fn sign_message(
    private_key: Option<NonNull<P384PrivateKey>>,
    message: Slice,
    output_signature: Option<NonNull<P384Signature>>,
) -> Result<(), Status> {
    let private_key = admission::admitted(private_key)?;
    let output_signature = admission::admitted(output_signature)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_signature))],
        [Extent::pointee(Some(private_key)), message.extent()],
    )?;
    // SAFETY: `private_key` is admitted and separated from output; alignment is 1.
    let P384PrivateKey { bytes: key_bytes } = unsafe { private_key.as_ref() };
    let mut secret = PrivateKey::ZERO;
    secret.fill(key_bytes);
    let mut signature = [0_u8; p384::SIGNATURE_BYTES];
    p384::sign_message(&secret, message_bytes, &mut signature)
        .map_err(|PrivateKeyError::InvalidPrivateKey| Status::CryptoMalformed)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_signature, P384Signature { bytes: signature }) };
    Ok(())
}

/// [`bt_crypto_p384_verify_prehash`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_verify_prehash`].
unsafe fn verify_prehash(
    signature: Option<NonNull<P384Signature>>,
    public_key: Option<NonNull<P384PublicKey>>,
    prehash: Option<NonNull<P384Prehash>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    let prehash = admission::admitted(prehash)?;
    // SAFETY: all three inputs are admitted; alignment is 1.
    let P384Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: as above.
    let P384PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let P384Prehash { bytes: digest } = unsafe { prehash.as_ref() };
    if p384::verify_prehash(pk, digest, sig) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

/// [`bt_crypto_p384_verify_message`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_p384_verify_message`].
unsafe fn verify_message(
    signature: Option<NonNull<P384Signature>>,
    public_key: Option<NonNull<P384PublicKey>>,
    message: Slice,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    // SAFETY: inputs are admitted; alignment is 1.
    let P384Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: as above.
    let P384PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    if p384::verify_message(pk, message_bytes, sig) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::mem;

    use super::*;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    fn p384_secret_carrier_redacts_debug() {
        let key = P384PrivateKey { bytes: [0x11; p384::PRIVATE_KEY_BYTES] };
        assert_eq!(format!("{key:?}"), "P384PrivateKey(<redacted>)");
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn p384_round_trip_uninit_outputs_and_rejections() {
        let mut key_bytes = [0_u8; p384::PRIVATE_KEY_BYTES];
        key_bytes[47] = 9;
        let private_key = P384PrivateKey { bytes: key_bytes };
        let mut pk_uninit = mem::MaybeUninit::<P384PublicKey>::uninit();
        // SAFETY: uninitialized output is separated from `private_key`.
        let derive_status = unsafe {
            bt_crypto_p384_public_key_derive(
                Some(NonNull::from(&private_key)),
                NonNull::new(pk_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(derive_status, Status::Ok);
        // SAFETY: initialized by `public_key_derive`.
        let pk = unsafe { pk_uninit.assume_init() };

        assert_eq!(
            // SAFETY: `pk` is readable.
            unsafe { bt_crypto_p384_public_key_validate(Some(NonNull::from(&pk))) },
            Status::Ok
        );

        let message = b"release-607-p384";
        let mut sig_uninit = mem::MaybeUninit::<P384Signature>::uninit();
        // SAFETY: inputs and output are distinct.
        let sign_status = unsafe {
            bt_crypto_p384_sign_message(
                Some(NonNull::from(&private_key)),
                lent(message),
                NonNull::new(sig_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(sign_status, Status::Ok);
        // SAFETY: initialized by `sign_message`.
        let mut sig = unsafe { sig_uninit.assume_init() };

        assert_eq!(
            // SAFETY: inputs are readable.
            unsafe {
                bt_crypto_p384_verify_message(
                    Some(NonNull::from(&sig)),
                    Some(NonNull::from(&pk)),
                    lent(message),
                )
            },
            Status::Ok
        );

        let prehash = P384Prehash { bytes: [0xAB; p384::PREHASH_BYTES] };
        let mut prehash_sig_uninit = mem::MaybeUninit::<P384Signature>::uninit();
        // SAFETY: inputs and output are distinct.
        let prehash_sign_status = unsafe {
            bt_crypto_p384_sign_prehash(
                Some(NonNull::from(&private_key)),
                Some(NonNull::from(&prehash)),
                NonNull::new(prehash_sig_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(prehash_sign_status, Status::Ok);
        // SAFETY: initialized by `sign_prehash`.
        let prehash_sig = unsafe { prehash_sig_uninit.assume_init() };
        assert_eq!(
            // SAFETY: inputs are readable.
            unsafe {
                bt_crypto_p384_verify_prehash(
                    Some(NonNull::from(&prehash_sig)),
                    Some(NonNull::from(&pk)),
                    Some(NonNull::from(&prehash)),
                )
            },
            Status::Ok
        );

        sig.bytes[0] ^= 1;
        assert_eq!(
            // SAFETY: inputs are readable; tampered signature fails verification.
            unsafe {
                bt_crypto_p384_verify_message(
                    Some(NonNull::from(&sig)),
                    Some(NonNull::from(&pk)),
                    lent(message),
                )
            },
            Status::CryptoVerificationFailed
        );

        let zero_key = P384PrivateKey { bytes: [0; p384::PRIVATE_KEY_BYTES] };
        let mut pk_out = pk;
        assert_eq!(
            // SAFETY: inputs and output are distinct; zero key is rejected without writing.
            unsafe {
                bt_crypto_p384_public_key_derive(
                    Some(NonNull::from(&zero_key)),
                    Some(NonNull::from(&mut pk_out)),
                )
            },
            Status::CryptoMalformed
        );
    }
}

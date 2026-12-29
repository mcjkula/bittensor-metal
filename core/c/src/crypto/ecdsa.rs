//! The secp256k1 ECDSA public-key derivation, signing, and verification exports, and the mirrors
//! of the header's ECDSA carriers.

use core::fmt;
use core::ptr::NonNull;

use bittensor_crypto::secp256k1::ecdsa::{self, SignError, Signature, VerifyError};
use bittensor_crypto::secp256k1::scalar::PrivateKeyError;
use bittensor_crypto::secp256k1::{self, PrivateKey, group};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::status::Status;

/// A secret secp256k1 private key (`BtEcdsaPrivateKey`).
#[repr(C)]
pub struct EcdsaPrivateKey {
    /// The big-endian secret scalar.
    pub bytes: [u8; secp256k1::PRIVATE_KEY_BYTES],
}

impl fmt::Debug for EcdsaPrivateKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("EcdsaPrivateKey(<redacted>)")
    }
}

/// A 32-byte hash (`BtH256`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct H256 {
    /// The hash.
    pub bytes: [u8; ecdsa::MESSAGE_HASH_BYTES],
}

/// A compressed 33-byte SEC1 secp256k1 public key (`BtEcdsaPublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct EcdsaPublicKey {
    /// Leading parity byte (`0x02` or `0x03`) followed by the 32-byte x-coordinate.
    pub bytes: [u8; group::COMPRESSED_BYTES],
}

/// A recoverable signature: big-endian r and s, then the recovery id (`BtEcdsaSignature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct EcdsaSignature {
    /// r, s and the recovery id.
    pub bytes: [u8; ecdsa::SIGNATURE_BYTES],
}

const _: () = assert!(
    size_of::<EcdsaPrivateKey>() == secp256k1::PRIVATE_KEY_BYTES
        && size_of::<EcdsaPublicKey>() == group::COMPRESSED_BYTES
        && size_of::<H256>() == ecdsa::MESSAGE_HASH_BYTES
        && size_of::<EcdsaSignature>() == ecdsa::SIGNATURE_BYTES
        && align_of::<EcdsaPrivateKey>() == 1
        && align_of::<EcdsaPublicKey>() == 1
        && align_of::<H256>() == 1
        && align_of::<EcdsaSignature>() == 1
        && size_of::<PrivateKey>() == size_of::<EcdsaPrivateKey>()
        && align_of::<PrivateKey>() == align_of::<EcdsaPrivateKey>(),
    "ECDSA carriers are byte arrays with alignment 1 matching PrivateKey",
);

/// Writes to `out_public_key` the compressed 33-byte SEC1 public key of `*private_key`.
///
/// # Safety
///
/// `private_key`, when not null, is valid for a read; `out_public_key`, when not null, for a
/// write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_ecdsa_public_key_derive(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_public_key: Option<NonNull<EcdsaPublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_derive(private_key, out_public_key) })
}

/// [`bt_crypto_ecdsa_public_key_derive`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_ecdsa_public_key_derive`].
unsafe fn public_key_derive(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    out_public_key: Option<NonNull<EcdsaPublicKey>>,
) -> Result<(), Status> {
    let key = admission::admitted(private_key)?;
    let output = admission::admitted(out_public_key)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(key))])?;
    // SAFETY: `PrivateKey` is `#[repr(transparent)]` over `[u8; PRIVATE_KEY_BYTES]` with
    // alignment 1, matching `EcdsaPrivateKey` (asserted above); the caller guarantees the reads.
    let signer = unsafe { key.cast::<PrivateKey>().as_ref() };
    let bytes = ecdsa::public_key_derive(signer).map_err(private_key_status)?;
    // SAFETY: the pointer is admitted, separated from `key`, and the caller guarantees the write.
    unsafe { admission::put(output, EcdsaPublicKey { bytes }) };
    Ok(())
}

/// Writes to `out_signature` the RFC 6979 signature of `*private_key` on `*message_hash`, with
/// any recovery id up to 3.
///
/// # Safety
///
/// `private_key` and `message_hash`, when not null, are valid for a read; `out_signature`, when
/// not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_ecdsa_sign(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    message_hash: Option<NonNull<H256>>,
    out_signature: Option<NonNull<EcdsaSignature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign(private_key, message_hash, out_signature) })
}

/// [`bt_crypto_ecdsa_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_ecdsa_sign`].
unsafe fn sign(
    private_key: Option<NonNull<EcdsaPrivateKey>>,
    message_hash: Option<NonNull<H256>>,
    out_signature: Option<NonNull<EcdsaSignature>>,
) -> Result<(), Status> {
    let key = admission::admitted(private_key)?;
    let hash = admission::admitted(message_hash)?;
    let output = admission::admitted(out_signature)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(key)), Extent::pointee(Some(hash))],
    )?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `H256` has alignment 1.
    let H256 { bytes: digest } = unsafe { hash.as_ref() };
    // SAFETY: the pointer is admitted, and the caller guarantees the read.
    let signature = unsafe { sign_lent(key, digest) }.map_err(sign_status)?;
    let bytes = signature.encode();
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write.
    unsafe { admission::put(output, EcdsaSignature { bytes }) };
    Ok(())
}

/// Verifies a recoverable low-S `*signature` on `*message_hash` under compressed `*public_key`.
///
/// Returns `Ok` when valid, `CryptoMalformed` when inputs are not well formed, and
/// `CryptoVerificationFailed` when well formed but invalid.
///
/// # Safety
///
/// `signature`, `public_key`, and `message_hash`, when not null, are valid for reads.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_ecdsa_verify(
    signature: Option<NonNull<EcdsaSignature>>,
    public_key: Option<NonNull<EcdsaPublicKey>>,
    message_hash: Option<NonNull<H256>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, message_hash) })
}

/// [`bt_crypto_ecdsa_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_ecdsa_verify`].
unsafe fn verify(
    signature: Option<NonNull<EcdsaSignature>>,
    public_key: Option<NonNull<EcdsaPublicKey>>,
    message_hash: Option<NonNull<H256>>,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    let message_hash = admission::admitted(message_hash)?;
    // SAFETY: the pointers are admitted and readable; alignment is 1.
    let EcdsaSignature { bytes: sig_bytes } = unsafe { signature.as_ref() };
    // SAFETY: as above.
    let EcdsaPublicKey { bytes: pk_bytes } = unsafe { public_key.as_ref() };
    // SAFETY: as above.
    let H256 { bytes: hash_bytes } = unsafe { message_hash.as_ref() };
    let verified = ecdsa::verify(sig_bytes, pk_bytes, hash_bytes).map_err(verify_status)?;
    if verified { Ok(()) } else { Err(Status::CryptoVerificationFailed) }
}

/// Signs `digest` with the private key the caller lends, borrowed in place without copying secret
/// bytes to the stack.
///
/// # Safety
///
/// `pointer` is valid for reads of the private key for the call, and nothing writes it meanwhile.
unsafe fn sign_lent(
    pointer: NonNull<EcdsaPrivateKey>,
    digest: &[u8; ecdsa::MESSAGE_HASH_BYTES],
) -> Result<Signature, SignError> {
    // SAFETY: `PrivateKey` is `#[repr(transparent)]` over `[u8; PRIVATE_KEY_BYTES]` with
    // alignment 1, matching `EcdsaPrivateKey` (asserted above); the caller guarantees the reads.
    let signer = unsafe { pointer.cast::<PrivateKey>().as_ref() };
    secp256k1::sign(signer, digest)
}

/// The status for a private key that names no public key.
const fn private_key_status(failure: PrivateKeyError) -> Status {
    match failure {
        PrivateKeyError::InvalidPrivateKey => Status::CryptoMalformed,
    }
}

/// The status for a private key that signs nothing.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::InvalidPrivateKey => Status::CryptoMalformed,
    }
}

/// The status for a signature or public key that is not well formed.
const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::InvalidPublicKey(_)
        | VerifyError::InvalidSignature
        | VerifyError::NonCanonical => Status::CryptoMalformed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    /// The status of the export on `key` and `hash`, and the signature it leaves.
    fn sign_with(key: &EcdsaPrivateKey, hash: &H256) -> (Status, [u8; ecdsa::SIGNATURE_BYTES]) {
        let mut output = EcdsaSignature { bytes: [MARKER; ecdsa::SIGNATURE_BYTES] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status = unsafe {
            bt_crypto_ecdsa_sign(
                Some(NonNull::from(key)),
                Some(NonNull::from(hash)),
                Some(NonNull::from(&mut output)),
            )
        };
        (status, output.bytes)
    }

    #[test]
    fn the_signature_and_public_key_round_trip_through_exports() {
        let key = EcdsaPrivateKey { bytes: [0x42; secp256k1::PRIVATE_KEY_BYTES] };
        let hash = H256 { bytes: [7; ecdsa::MESSAGE_HASH_BYTES] };
        let mut signer = PrivateKey::ZERO;
        signer.fill(&key.bytes);
        let expected_sig = secp256k1::sign(&signer, &hash.bytes).unwrap().encode();
        let expected_pk = ecdsa::public_key_derive(&signer).unwrap();
        drop(signer);
        let mut public = EcdsaPublicKey { bytes: [MARKER; group::COMPRESSED_BYTES] };
        // SAFETY: carriers are valid and distinct.
        let derived = unsafe {
            bt_crypto_ecdsa_public_key_derive(
                Some(NonNull::from(&key)),
                Some(NonNull::from(&mut public)),
            )
        };
        assert_eq!((derived, public.bytes), (Status::Ok, expected_pk));
        assert_eq!(sign_with(&key, &hash), (Status::Ok, expected_sig));
        let mut sig = EcdsaSignature { bytes: expected_sig };
        // SAFETY: all inputs are readable.
        let ok = unsafe {
            bt_crypto_ecdsa_verify(
                Some(NonNull::from(&sig)),
                Some(NonNull::from(&public)),
                Some(NonNull::from(&hash)),
            )
        };
        assert_eq!(ok, Status::Ok);
        let wrong_hash = H256 { bytes: [8; ecdsa::MESSAGE_HASH_BYTES] };
        // SAFETY: all inputs are readable.
        let wrong = unsafe {
            bt_crypto_ecdsa_verify(
                Some(NonNull::from(&sig)),
                Some(NonNull::from(&public)),
                Some(NonNull::from(&wrong_hash)),
            )
        };
        assert_eq!(wrong, Status::CryptoVerificationFailed);
        sig.bytes[64] = 4;
        // SAFETY: invalid recovery id is reported as malformed.
        let malformed = unsafe {
            bt_crypto_ecdsa_verify(
                Some(NonNull::from(&sig)),
                Some(NonNull::from(&public)),
                Some(NonNull::from(&hash)),
            )
        };
        assert_eq!(malformed, Status::CryptoMalformed);
    }

    #[test]
    fn invalid_private_keys_are_malformed_before_publication() {
        let hash = H256 { bytes: [7; ecdsa::MESSAGE_HASH_BYTES] };
        for bytes in [[0; secp256k1::PRIVATE_KEY_BYTES], [0xFF; secp256k1::PRIVATE_KEY_BYTES]] {
            let key = EcdsaPrivateKey { bytes };
            let mut public = EcdsaPublicKey { bytes: [MARKER; group::COMPRESSED_BYTES] };
            // SAFETY: carriers are valid and distinct.
            let derived = unsafe {
                bt_crypto_ecdsa_public_key_derive(
                    Some(NonNull::from(&key)),
                    Some(NonNull::from(&mut public)),
                )
            };
            assert_eq!(
                (derived, public.bytes),
                (Status::CryptoMalformed, [MARKER; group::COMPRESSED_BYTES])
            );
            assert_eq!(
                sign_with(&key, &hash),
                (Status::CryptoMalformed, [MARKER; ecdsa::SIGNATURE_BYTES])
            );
        }
    }

    #[test]
    fn null_and_overlapping_pointers_are_rejected_before_writes() {
        let key = EcdsaPrivateKey { bytes: [1; secp256k1::PRIVATE_KEY_BYTES] };
        let mut output = EcdsaSignature { bytes: [MARKER; ecdsa::SIGNATURE_BYTES] };
        // SAFETY: the null hash is rejected before any access.
        let missing = unsafe {
            bt_crypto_ecdsa_sign(Some(NonNull::from(&key)), None, Some(NonNull::from(&mut output)))
        };
        assert_eq!(
            (missing, output.bytes),
            (Status::InvalidArgument, [MARKER; ecdsa::SIGNATURE_BYTES])
        );
        // SAFETY: null pointers are rejected before any access.
        let derive_null =
            unsafe { bt_crypto_ecdsa_public_key_derive(Some(NonNull::from(&key)), None) };
        assert_eq!(derive_null, Status::InvalidArgument);
        // SAFETY: null pointers are rejected before any access.
        let verify_null = unsafe { bt_crypto_ecdsa_verify(None, None, None) };
        assert_eq!(verify_null, Status::InvalidArgument);
        let mut storage = [MARKER; 128];
        let base = NonNull::from(&mut storage).cast::<u8>();
        // SAFETY: the output overlaps both inputs; the overlap is rejected before any write.
        let overlapping = unsafe {
            bt_crypto_ecdsa_sign(Some(base.cast()), Some(base.cast()), Some(base.cast()))
        };
        assert_eq!(overlapping, Status::OverlappingRanges);
        // SAFETY: the output overlaps the input; rejected before any write.
        let pk_overlap =
            unsafe { bt_crypto_ecdsa_public_key_derive(Some(base.cast()), Some(base.cast())) };
        assert_eq!(pk_overlap, Status::OverlappingRanges);
        assert_eq!(storage, [MARKER; 128]);
    }
}

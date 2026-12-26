//! The ed25519 seed, derivation, signing and verification exports, and the mirrors of the
//! header's ed25519 carriers.

use core::fmt;
use core::ptr::NonNull;

use crypto::ed25519::{self, PublicKey, Seed, SignError, Signature, VerifyError};
use crypto::suri::{self, HardPathError, SeedUriError, UriError};
use zeroize::Zeroizing;

use crate::admission;
use crate::crypto::sr25519::ChainCode;
use crate::range::{Extent, Separated};
use crate::slice::Slice;
use crate::status::Status;

/// A secret ed25519 seed (`BittensorMetalEd25519Seed`).
#[repr(C)]
pub struct Ed25519Seed {
    /// The secret bytes.
    pub bytes: [u8; ed25519::SEED_BYTES],
}

impl fmt::Debug for Ed25519Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Ed25519Seed(<redacted>)")
    }
}

/// A compressed Edwards public key (`BittensorMetalEd25519PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Ed25519PublicKey {
    /// The encoded point.
    pub bytes: [u8; ed25519::PUBLIC_KEY_BYTES],
}

/// An ed25519 signature (`BittensorMetalEd25519Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Ed25519Signature {
    /// R and S.
    pub bytes: [u8; ed25519::SIGNATURE_BYTES],
}

const _: () = assert!(
    size_of::<Ed25519Seed>() == ed25519::SEED_BYTES
        && size_of::<Ed25519PublicKey>() == ed25519::PUBLIC_KEY_BYTES
        && size_of::<Ed25519Signature>() == ed25519::SIGNATURE_BYTES
        && align_of::<Ed25519Seed>() == 1
        && align_of::<Ed25519PublicKey>() == 1
        && align_of::<Ed25519Signature>() == 1
        && size_of::<Seed>() == size_of::<Ed25519Seed>()
        && align_of::<Seed>() == align_of::<Ed25519Seed>(),
    "ed25519 carriers are byte arrays with alignment 1 matching Seed",
);

/// Borrows the seed a caller lends as a [`Seed`] in place without copying secret bytes to the
/// stack.
///
/// # Safety
///
/// `pointer` is valid for reads of the seed for `'call`, and nothing writes it meanwhile.
const unsafe fn lent_seed<'call>(pointer: NonNull<Ed25519Seed>) -> &'call Seed {
    // SAFETY: `Seed` is `#[repr(transparent)]` over `[u8; SEED_BYTES]` with alignment 1, matching
    // `Ed25519Seed` (asserted above); the caller guarantees the reads for `'call`.
    unsafe { pointer.cast::<Seed>().as_ref() }
}

/// Writes `seed` to the caller's seed.
///
/// # Safety
///
/// `pointer` is valid for a write of the seed and separated from every borrowed buffer.
const unsafe fn publish(seed: &Seed, pointer: NonNull<Ed25519Seed>) {
    // SAFETY: the caller guarantees the write; `copy_bytes` copies directly without staging a
    // by-value secret copy on the stack.
    unsafe { admission::copy_bytes(pointer, seed.expose_secret()) };
}

/// The status for a path that derives no seed.
const fn path_status(failure: HardPathError) -> Status {
    match failure {
        HardPathError::MalformedJunction | HardPathError::TooLong => Status::InvalidArgument,
        HardPathError::UnexpectedSoftJunction => Status::CryptoSoftKeyInPath,
    }
}

/// The status for a URI that gives no seed.
const fn uri_status(failure: SeedUriError) -> Status {
    match failure {
        SeedUriError::InvalidPath(path) => path_status(path),
        SeedUriError::InvalidRoot(
            UriError::MissingPhrase
            | UriError::InvalidPassword
            | UriError::InvalidHex
            | UriError::InvalidMnemonic(_)
            | UriError::InvalidPath(_),
        ) => Status::InvalidArgument,
    }
}

/// Writes to `out_public_key` the public key of `*seed`.
///
/// # Safety
///
/// `seed`, when not null, is valid for a read; `out_public_key`, when not null, for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_public_key_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    out_public_key: Option<NonNull<Ed25519PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_derive(seed, out_public_key) })
}

/// [`bittensor_metal_crypto_ed25519_public_key_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_public_key_derive`].
unsafe fn public_key_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    out_public_key: Option<NonNull<Ed25519PublicKey>>,
) -> Result<(), Status> {
    let lent = admission::admitted(seed)?;
    let output = admission::admitted(out_public_key)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(lent))])?;
    // SAFETY: the pointer is admitted and separated from the output; the caller guarantees reads.
    let signer = unsafe { lent_seed(lent) };
    let PublicKey { bytes } = signer.public_key();
    // SAFETY: the pointer is admitted, separated from the seed, and the caller guarantees the
    // write.
    unsafe { admission::put(output, Ed25519PublicKey { bytes }) };
    Ok(())
}

/// Writes to `out_seed` the hard child of `*seed` at `*chain_code`.
///
/// # Safety
///
/// `seed` and `chain_code`, when not null, are valid for a read; `out_seed`, when not null, for
/// a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_hard_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    chain_code: Option<NonNull<ChainCode>>,
    out_seed: Option<NonNull<Ed25519Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { hard_derive(seed, chain_code, out_seed) })
}

/// [`bittensor_metal_crypto_ed25519_hard_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_hard_derive`].
unsafe fn hard_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    chain_code: Option<NonNull<ChainCode>>,
    out_seed: Option<NonNull<Ed25519Seed>>,
) -> Result<(), Status> {
    let lent = admission::admitted(seed)?;
    let code = admission::admitted(chain_code)?;
    let mut output = admission::admitted(out_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(lent)), Extent::pointee(Some(code))],
    )?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; the carrier needs no
    // alignment.
    let Ed25519Seed { bytes: parent } = unsafe { lent.as_ref() };
    // SAFETY: the pointer is admitted, and the caller guarantees the read; the carrier needs no
    // alignment.
    let ChainCode { bytes: code_bytes } = unsafe { code.as_ref() };
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write; the derivation is infallible, so zeroing initializes caller storage before `&mut`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: the carrier is now initialized, exclusively lent, and needs no alignment.
    let Ed25519Seed { bytes: child } = unsafe { output.as_mut() };
    // The derivation cannot fail and reads only separated inputs, so the child is written in place.
    Seed::derive_hard_into(parent, code_bytes, child);
    Ok(())
}

/// Writes to `out_seed` the ed25519 seed of the Substrate secret URI `uri`.
///
/// # Safety
///
/// `uri` describes readable caller memory; `out_seed`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_seed_from_uri(
    uri: Slice,
    out_seed: Option<NonNull<Ed25519Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { seed_from_uri(uri, out_seed) })
}

/// [`bittensor_metal_crypto_ed25519_seed_from_uri`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_seed_from_uri`].
unsafe fn seed_from_uri(uri: Slice, out_seed: Option<NonNull<Ed25519Seed>>) -> Result<(), Status> {
    let output = admission::admitted(out_seed)?;
    let _: Separated = admission::separate([Extent::pointee(Some(output))], [uri.extent()])?;
    // SAFETY: the caller guarantees `uri` is valid for the call.
    let text = unsafe { admission::input(uri) }?;
    let mut seed = Seed::ZERO;
    suri::seed_from_uri(text, &mut seed).map_err(uri_status)?;
    // SAFETY: the pointer is admitted, separated from the URI, and the caller guarantees the
    // write.
    unsafe { publish(&seed, output) };
    Ok(())
}

/// Writes to `out_seed` the seed the hard path `path` derives from `*seed`.
///
/// # Safety
///
/// `seed`, when not null, is valid for a read; `path` describes readable caller memory;
/// `out_seed`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_path_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    path: Slice,
    out_seed: Option<NonNull<Ed25519Seed>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { path_derive(seed, path, out_seed) })
}

/// [`bittensor_metal_crypto_ed25519_path_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_path_derive`].
unsafe fn path_derive(
    seed: Option<NonNull<Ed25519Seed>>,
    path: Slice,
    out_seed: Option<NonNull<Ed25519Seed>>,
) -> Result<(), Status> {
    let lent = admission::admitted(seed)?;
    let output = admission::admitted(out_seed)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(lent)), path.extent()],
    )?;
    // SAFETY: the caller guarantees `path` is valid for the call.
    let text = unsafe { admission::input(path) }?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; the carrier needs no
    // alignment.
    let Ed25519Seed { bytes: parent } = unsafe { lent.as_ref() };
    let mut child = Zeroizing::new([0_u8; ed25519::SEED_BYTES]);
    suri::derive_seed_path_into(parent, text, &mut child).map_err(path_status)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write; `copy_bytes` avoids staging a by-value secret copy on the stack.
    unsafe { admission::copy_bytes(output, &child) };
    Ok(())
}

/// Writes to `out_signature` the signature of `*seed` on `message`.
///
/// # Safety
///
/// `seed`, when not null, is valid for a read; `message` describes readable caller memory;
/// `out_signature`, when not null, is valid for a write.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_sign(
    seed: Option<NonNull<Ed25519Seed>>,
    message: Slice,
    out_signature: Option<NonNull<Ed25519Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign(seed, message, out_signature) })
}

/// [`bittensor_metal_crypto_ed25519_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_sign`].
unsafe fn sign(
    seed: Option<NonNull<Ed25519Seed>>,
    message: Slice,
    out_signature: Option<NonNull<Ed25519Signature>>,
) -> Result<(), Status> {
    let lent = admission::admitted(seed)?;
    let output = admission::admitted(out_signature)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output))],
        [Extent::pointee(Some(lent)), message.extent()],
    )?;
    // SAFETY: the caller guarantees `message` is valid for the call.
    let bytes = unsafe { admission::input(message) }?;
    // SAFETY: the pointer is admitted and separated from the output; the caller guarantees reads.
    let signer = unsafe { lent_seed(lent) };
    let Signature { bytes: signature } = signer.sign(bytes).map_err(sign_status)?;
    // SAFETY: the pointer is admitted, separated from the inputs, and the caller guarantees the
    // write.
    unsafe { admission::put(output, Ed25519Signature { bytes: signature }) };
    Ok(())
}

/// The status for a signature that cannot be made.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::UnexpectedIdentity => Status::CryptoMalformed,
    }
}

/// Verifies `*signature` on `message` under `*public_key`: `Ok` when it holds,
/// `CryptoVerificationFailed` when it is well formed and does not.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are valid for a read; `message` describes
/// readable caller memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_verify(
    signature: Option<NonNull<Ed25519Signature>>,
    public_key: Option<NonNull<Ed25519PublicKey>>,
    message: Slice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, message) })
}

/// [`bittensor_metal_crypto_ed25519_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_verify`].
unsafe fn verify(
    signature: Option<NonNull<Ed25519Signature>>,
    public_key: Option<NonNull<Ed25519PublicKey>>,
    message: Slice,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    // SAFETY: the caller guarantees `message` is valid for the call.
    let bytes = unsafe { admission::input(message) }?;
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `Ed25519Signature` has
    // alignment 1.
    let Ed25519Signature { bytes: signature_bytes } = unsafe { signature.as_ref() };
    // SAFETY: the pointer is admitted, and the caller guarantees the read; `Ed25519PublicKey` has
    // alignment 1.
    let Ed25519PublicKey { bytes: public_bytes } = unsafe { public_key.as_ref() };
    let verified = ed25519::verify(
        &Signature { bytes: *signature_bytes },
        &PublicKey { bytes: *public_bytes },
        bytes,
    )
    .map_err(verify_status)?;
    if verified { Ok(()) } else { Err(Status::CryptoVerificationFailed) }
}

/// The status for a signature or public key that is not well formed.
const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::InvalidCommitment
        | VerifyError::InvalidPublicKey
        | VerifyError::NonCanonical => Status::CryptoMalformed,
    }
}

/// Writes to `output_is_small_order` whether `*public_key` is one of the 14 small-order
/// Edwards25519 encodings (`BITTENSOR_METAL_TRUE` or `BITTENSOR_METAL_FALSE`).
///
/// # Safety
///
/// `public_key`, when not null, is valid for a read; `output_is_small_order`, when not null, for
/// a write of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_ed25519_is_small_order_encoding(
    public_key: Option<NonNull<Ed25519PublicKey>>,
    output_is_small_order: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { is_small_order_encoding(public_key, output_is_small_order) })
}

/// [`bittensor_metal_crypto_ed25519_is_small_order_encoding`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_ed25519_is_small_order_encoding`].
unsafe fn is_small_order_encoding(
    public_key: Option<NonNull<Ed25519PublicKey>>,
    output_is_small_order: Option<NonNull<u8>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let output = admission::admitted(output_is_small_order)?;
    let _: Separated =
        admission::separate([Extent::pointee(Some(output))], [Extent::pointee(Some(public_key))])?;
    // SAFETY: `public_key` is admitted and separated from `output`; alignment is 1.
    let Ed25519PublicKey { bytes } = unsafe { public_key.as_ref() };
    let flag = u8::from(ed25519::is_small_order_encoding(bytes));
    // SAFETY: `output` is admitted and separated from `public_key`.
    unsafe { admission::put(output, flag) };
    Ok(())
}

#[cfg(test)]
mod tests {
    use core::ptr;

    use super::*;
    use crate::crypto::words::tests;

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    /// The development phrase of Substrate.
    const DEVELOPMENT: &[u8] =
        b"bottom drive obey lake curtain smoke basket hold race lonely fit walk";

    /// The message the tests sign.
    const MESSAGE: &[u8] = b"bittensor";

    /// The slice that lends `bytes`.
    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    /// The status of the URI export on `uri`, and the seed it leaves.
    fn from_uri(uri: Slice) -> (Status, [u8; ed25519::SEED_BYTES]) {
        let mut output = Ed25519Seed { bytes: [MARKER; ed25519::SEED_BYTES] };
        // SAFETY: the URI is readable or rejected, and the output is valid for a write.
        let status = unsafe {
            bittensor_metal_crypto_ed25519_seed_from_uri(uri, Some(NonNull::from(&mut output)))
        };
        (status, output.bytes)
    }

    /// The status of the path export from `parent` along `path`, and the seed it leaves.
    fn along(parent: &Ed25519Seed, path: &[u8]) -> (Status, [u8; ed25519::SEED_BYTES]) {
        let mut output = Ed25519Seed { bytes: [MARKER; ed25519::SEED_BYTES] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status = unsafe {
            bittensor_metal_crypto_ed25519_path_derive(
                Some(NonNull::from(parent)),
                lent(path),
                Some(NonNull::from(&mut output)),
            )
        };
        (status, output.bytes)
    }

    /// The status of the verification export.
    fn verify_with(signature: &Ed25519Signature, public: &Ed25519PublicKey) -> Status {
        // SAFETY: every carrier is valid and only read.
        unsafe {
            bittensor_metal_crypto_ed25519_verify(
                Some(NonNull::from(signature)),
                Some(NonNull::from(public)),
                lent(MESSAGE),
            )
        }
    }

    #[test]
    fn exports_match_the_crate() {
        let lent_seed = Ed25519Seed { bytes: [7; ed25519::SEED_BYTES] };
        let mut expected = Seed::ZERO;
        expected.fill(&[7; ed25519::SEED_BYTES]);
        let mut public = Ed25519PublicKey { bytes: [MARKER; ed25519::PUBLIC_KEY_BYTES] };
        // SAFETY: both carriers are valid and distinct.
        let status_1 = unsafe {
            bittensor_metal_crypto_ed25519_public_key_derive(
                Some(NonNull::from(&lent_seed)),
                Some(NonNull::from(&mut public)),
            )
        };
        assert_eq!((status_1, public.bytes), (Status::Ok, expected.public_key().bytes));

        let mut signature = Ed25519Signature { bytes: [MARKER; ed25519::SIGNATURE_BYTES] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status_2 = unsafe {
            bittensor_metal_crypto_ed25519_sign(
                Some(NonNull::from(&lent_seed)),
                lent(MESSAGE),
                Some(NonNull::from(&mut signature)),
            )
        };
        assert_eq!(
            (status_2, signature.bytes),
            (Status::Ok, expected.sign(MESSAGE).unwrap().bytes)
        );
        assert_eq!(verify_with(&signature, &public), Status::Ok);
        signature.bytes[0] ^= 1;
        assert_eq!(verify_with(&signature, &public), Status::CryptoVerificationFailed);

        let code = ChainCode { bytes: [3; 32] };
        let mut child = Ed25519Seed { bytes: [MARKER; ed25519::SEED_BYTES] };
        // SAFETY: every carrier is valid, and the buffers are distinct.
        let status_3 = unsafe {
            bittensor_metal_crypto_ed25519_hard_derive(
                Some(NonNull::from(&lent_seed)),
                Some(NonNull::from(&code)),
                Some(NonNull::from(&mut child)),
            )
        };
        let mut reference = Seed::ZERO;
        expected.derive_hard(&[3; 32], &mut reference);
        drop(expected);
        assert_eq!((status_3, &child.bytes), (Status::Ok, reference.expose_secret()));
    }

    #[test]
    fn uris_and_paths_derive_the_crate_seed() {
        let (status, root) = from_uri(lent(DEVELOPMENT));
        let expected = tests::development_root();
        assert_eq!((status, root), (Status::Ok, expected));
        let parent = Ed25519Seed { bytes: root };
        let (path_status_1, child) = along(&parent, b"//Alice");
        let mut reference = [0_u8; ed25519::SEED_BYTES];
        suri::derive_seed_path_into(&expected, b"//Alice", &mut reference).unwrap();
        assert_eq!((path_status_1, child), (Status::Ok, reference));
    }

    #[test]
    fn empty_and_soft_uris_are_rejected_before_publication() {
        assert_eq!(
            from_uri(Slice { ptr: ptr::null(), len: 0 }),
            (Status::InvalidArgument, [MARKER; 32])
        );
        assert_eq!(
            from_uri(Slice { ptr: ptr::null(), len: 1 }),
            (Status::InvalidArgument, [MARKER; 32])
        );
        let soft =
            b"0x0000000000000000000000000000000000000000000000000000000000000000//Alice/soft";
        assert_eq!(from_uri(lent(soft)), (Status::CryptoSoftKeyInPath, [MARKER; 32]));
        assert_eq!(from_uri(lent(b"0x00")), (Status::InvalidArgument, [MARKER; 32]));
        let parent = Ed25519Seed { bytes: [1; ed25519::SEED_BYTES] };
        assert_eq!(along(&parent, b"/soft"), (Status::CryptoSoftKeyInPath, [MARKER; 32]));
        assert_eq!(along(&parent, b"Alice"), (Status::InvalidArgument, [MARKER; 32]));
        assert_eq!(along(&parent, b"//"), (Status::InvalidArgument, [MARKER; 32]));
        assert_eq!(along(&parent, b""), (Status::Ok, [1; 32]));
    }

    #[test]
    fn verification_rejects_malformed_inputs() {
        let public = Ed25519PublicKey { bytes: [MARKER; ed25519::PUBLIC_KEY_BYTES] };
        let mut signature = Ed25519Signature { bytes: [0; ed25519::SIGNATURE_BYTES] };
        signature.bytes[ed25519::SIGNATURE_BYTES - 1] = 0xFF;
        assert_eq!(verify_with(&signature, &public), Status::CryptoMalformed);
        // SAFETY: the null pointer is rejected before any read.
        let status = unsafe {
            bittensor_metal_crypto_ed25519_verify(None, Some(NonNull::from(&public)), lent(MESSAGE))
        };
        assert_eq!(status, Status::InvalidArgument);
        // SAFETY: the null message is rejected before any read.
        let missing = unsafe {
            bittensor_metal_crypto_ed25519_verify(
                Some(NonNull::from(&signature)),
                Some(NonNull::from(&public)),
                Slice { ptr: ptr::null(), len: 1 },
            )
        };
        assert_eq!(missing, Status::InvalidArgument);
    }

    #[test]
    fn every_export_rejects_overlap_before_writes() {
        let mut storage = [MARKER; 256];
        let base = NonNull::from(&mut storage).cast::<u8>();
        let bytes = Slice { ptr: base.as_ptr().cast_const(), len: 32 };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_1 = unsafe {
            bittensor_metal_crypto_ed25519_public_key_derive(Some(base.cast()), Some(base.cast()))
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_2 = unsafe {
            bittensor_metal_crypto_ed25519_hard_derive(
                Some(base.cast()),
                Some(base.cast()),
                Some(base.cast()),
            )
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_3 =
            unsafe { bittensor_metal_crypto_ed25519_seed_from_uri(bytes, Some(base.cast())) };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_4 = unsafe {
            bittensor_metal_crypto_ed25519_path_derive(Some(base.cast()), bytes, Some(base.cast()))
        };
        // SAFETY: the output overlaps an input; the overlap is rejected before any write.
        let status_5 = unsafe {
            bittensor_metal_crypto_ed25519_sign(Some(base.cast()), bytes, Some(base.cast()))
        };
        for status in [status_1, status_2, status_3, status_4, status_5] {
            assert_eq!(status, Status::OverlappingRanges);
        }
        assert_eq!(storage, [MARKER; 256]);
    }

    #[test]
    fn null_pointers_are_invalid_before_writes() {
        let lent_seed = Ed25519Seed { bytes: [7; ed25519::SEED_BYTES] };
        let mut output = Ed25519Seed { bytes: [MARKER; ed25519::SEED_BYTES] };
        // SAFETY: the null chain code is rejected before any access.
        let status_1 = unsafe {
            bittensor_metal_crypto_ed25519_hard_derive(
                Some(NonNull::from(&lent_seed)),
                None,
                Some(NonNull::from(&mut output)),
            )
        };
        // SAFETY: the null output is rejected before any access.
        let status_2 = unsafe {
            bittensor_metal_crypto_ed25519_public_key_derive(Some(NonNull::from(&lent_seed)), None)
        };
        // SAFETY: the null seed is rejected before any access.
        let status_3 = unsafe { bittensor_metal_crypto_ed25519_sign(None, lent(MESSAGE), None) };
        for status in [status_1, status_2, status_3] {
            assert_eq!(status, Status::InvalidArgument);
        }
        assert_eq!(output.bytes, [MARKER; ed25519::SEED_BYTES]);
    }
}

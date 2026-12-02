//! The original padded Falcon-512 and Falcon-1024 exports and carrier mirrors.
//!
//! Link-isolated from every classical and ML-DSA-65 export, with Falcon-512 and Falcon-1024 kept
//! strictly separate so linking one retains zero code of the other.

use core::fmt;
use core::ptr::NonNull;

use crypto::falcon::{
    self, KeygenError, KeygenScratch512, KeygenScratch1024, SecretKey512, SecretKey1024,
    SecretKeyError, SignError, SignScratch512, SignScratch1024, VerifyError, VerifyScratch512,
    VerifyScratch1024,
};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{Scratch, Slice};
use crate::status::Status;

/// Bytes of scratch for Falcon-512 key generation (`26,624`).
pub const KEYGEN_512_SCRATCH_BYTES: usize = size_of::<KeygenScratch512>();

/// Alignment of scratch for Falcon-512 key generation (`8`).
pub const KEYGEN_512_SCRATCH_ALIGNMENT: usize = align_of::<KeygenScratch512>();

/// Bytes of scratch for Falcon-512 signing and public-key derivation (`40,960`).
pub const SIGN_512_SCRATCH_BYTES: usize = size_of::<SignScratch512>();

/// Alignment of scratch for Falcon-512 signing and public-key derivation (`8`).
pub const SIGN_512_SCRATCH_ALIGNMENT: usize = align_of::<SignScratch512>();

/// Bytes of scratch for Falcon-512 verification (`2,048`).
pub const VERIFY_512_SCRATCH_BYTES: usize = size_of::<VerifyScratch512>();

/// Alignment of scratch for Falcon-512 verification (`2`).
pub const VERIFY_512_SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch512>();

/// Bytes of scratch for Falcon-1024 key generation (`53,248`).
pub const KEYGEN_1024_SCRATCH_BYTES: usize = size_of::<KeygenScratch1024>();

/// Alignment of scratch for Falcon-1024 key generation (`8`).
pub const KEYGEN_1024_SCRATCH_ALIGNMENT: usize = align_of::<KeygenScratch1024>();

/// Bytes of scratch for Falcon-1024 signing and public-key derivation (`81,920`).
pub const SIGN_1024_SCRATCH_BYTES: usize = size_of::<SignScratch1024>();

/// Alignment of scratch for Falcon-1024 signing and public-key derivation (`8`).
pub const SIGN_1024_SCRATCH_ALIGNMENT: usize = align_of::<SignScratch1024>();

/// Bytes of scratch for Falcon-1024 verification (`4,096`).
pub const VERIFY_1024_SCRATCH_BYTES: usize = size_of::<VerifyScratch1024>();

/// Alignment of scratch for Falcon-1024 verification (`2`).
pub const VERIFY_1024_SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch1024>();

/// A secret 32-byte Falcon key-generation seed (`BittensorMetalFalconSeed`).
#[repr(C)]
pub struct FalconSeed {
    /// The secret seed bytes.
    pub bytes: [u8; falcon::SEED_BYTES],
}

impl fmt::Debug for FalconSeed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("FalconSeed(<redacted>)")
    }
}

/// An encoded 897-byte Falcon-512 public key (`BittensorMetalFalcon512PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon512PublicKey {
    /// Wire encoding `0x09 || modq(h)`.
    pub bytes: [u8; falcon::PUBLIC_KEY_BYTES_512],
}

/// A secret 1,281-byte Falcon-512 secret key (`BittensorMetalFalcon512SecretKey`).
#[repr(C)]
pub struct Falcon512SecretKey {
    /// Wire encoding `0x59 || trim6(f) || trim6(g) || trim8(F)`.
    pub bytes: [u8; falcon::SECRET_KEY_BYTES_512],
}

impl fmt::Debug for Falcon512SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Falcon512SecretKey(<redacted>)")
    }
}

/// An encoded 666-byte padded Falcon-512 signature (`BittensorMetalFalcon512Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon512Signature {
    /// Wire encoding `0x39 || nonce[40] || comp(s2)`.
    pub bytes: [u8; falcon::SIGNATURE_BYTES_512],
}

/// An encoded 1,793-byte Falcon-1024 public key (`BittensorMetalFalcon1024PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon1024PublicKey {
    /// Wire encoding `0x0A || modq(h)`.
    pub bytes: [u8; falcon::PUBLIC_KEY_BYTES_1024],
}

/// A secret 2,305-byte Falcon-1024 secret key (`BittensorMetalFalcon1024SecretKey`).
#[repr(C)]
pub struct Falcon1024SecretKey {
    /// Wire encoding `0x5A || trim5(f) || trim5(g) || trim8(F)`.
    pub bytes: [u8; falcon::SECRET_KEY_BYTES_1024],
}

impl fmt::Debug for Falcon1024SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Falcon1024SecretKey(<redacted>)")
    }
}

/// An encoded 1,280-byte padded Falcon-1024 signature (`BittensorMetalFalcon1024Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Falcon1024Signature {
    /// Wire encoding `0x3A || nonce[40] || comp(s2)`.
    pub bytes: [u8; falcon::SIGNATURE_BYTES_1024],
}

const _: () = assert!(
    size_of::<FalconSeed>() == falcon::SEED_BYTES
        && size_of::<Falcon512PublicKey>() == falcon::PUBLIC_KEY_BYTES_512
        && size_of::<Falcon512SecretKey>() == falcon::SECRET_KEY_BYTES_512
        && size_of::<Falcon512Signature>() == falcon::SIGNATURE_BYTES_512
        && size_of::<Falcon1024PublicKey>() == falcon::PUBLIC_KEY_BYTES_1024
        && size_of::<Falcon1024SecretKey>() == falcon::SECRET_KEY_BYTES_1024
        && size_of::<Falcon1024Signature>() == falcon::SIGNATURE_BYTES_1024
        && size_of::<SecretKey512>() == size_of::<Falcon512SecretKey>()
        && size_of::<SecretKey1024>() == size_of::<Falcon1024SecretKey>()
        && align_of::<FalconSeed>() == 1
        && align_of::<Falcon512PublicKey>() == 1
        && align_of::<Falcon512SecretKey>() == 1
        && align_of::<Falcon512Signature>() == 1
        && align_of::<Falcon1024PublicKey>() == 1
        && align_of::<Falcon1024SecretKey>() == 1
        && align_of::<Falcon1024Signature>() == 1,
    "Falcon carriers match wire sizes with alignment 1",
);

/// Returns the Falcon-512 key-generation scratch size in bytes (`26,624`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_keygen_scratch_len() -> usize {
    KEYGEN_512_SCRATCH_BYTES
}

/// Returns the Falcon-512 key-generation scratch alignment in bytes (`8`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_keygen_scratch_align() -> usize {
    KEYGEN_512_SCRATCH_ALIGNMENT
}

/// Returns the Falcon-512 signing and public-key scratch size in bytes (`40,960`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_sign_scratch_len() -> usize {
    SIGN_512_SCRATCH_BYTES
}

/// Returns the Falcon-512 signing and public-key scratch alignment in bytes (`8`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_sign_scratch_align() -> usize {
    SIGN_512_SCRATCH_ALIGNMENT
}

/// Returns the Falcon-512 verification scratch size in bytes (`2,048`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_verify_scratch_len() -> usize {
    VERIFY_512_SCRATCH_BYTES
}

/// Returns the Falcon-512 verification scratch alignment in bytes (`2`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon512_verify_scratch_align() -> usize {
    VERIFY_512_SCRATCH_ALIGNMENT
}

/// Returns the Falcon-1024 key-generation scratch size in bytes (`53,248`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_keygen_scratch_len() -> usize {
    KEYGEN_1024_SCRATCH_BYTES
}

/// Returns the Falcon-1024 key-generation scratch alignment in bytes (`8`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_keygen_scratch_align() -> usize {
    KEYGEN_1024_SCRATCH_ALIGNMENT
}

/// Returns the Falcon-1024 signing and public-key scratch size in bytes (`81,920`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_sign_scratch_len() -> usize {
    SIGN_1024_SCRATCH_BYTES
}

/// Returns the Falcon-1024 signing and public-key scratch alignment in bytes (`8`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_sign_scratch_align() -> usize {
    SIGN_1024_SCRATCH_ALIGNMENT
}

/// Returns the Falcon-1024 verification scratch size in bytes (`4,096`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_verify_scratch_len() -> usize {
    VERIFY_1024_SCRATCH_BYTES
}

/// Returns the Falcon-1024 verification scratch alignment in bytes (`2`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_falcon1024_verify_scratch_align() -> usize {
    VERIFY_1024_SCRATCH_ALIGNMENT
}

/// Derives a deterministic Falcon-512 key pair from `*seed`, using `scratch`, which is wiped.
///
/// # Safety
///
/// `seed`, when not null, is readable; `scratch` describes writable working memory;
/// `output_public_key` and `output_secret_key`, when not null, are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon512_keygen(
    seed: Option<NonNull<FalconSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
    output_secret_key: Option<NonNull<Falcon512SecretKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keygen_512(seed, scratch, output_public_key, output_secret_key) })
}

/// Validates `*secret_key` and derives the Falcon-512 public key into `output_public_key`.
///
/// # Safety
///
/// `secret_key`, when not null, is readable; `scratch` describes writable working memory;
/// `output_public_key`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon512_public_key(
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_512(secret_key, scratch, output_public_key) })
}

/// Signs `message` with Falcon-512 using `*secret_key` and `entropy`, writing `output_signature`.
///
/// # Safety
///
/// `secret_key`, when not null, is readable; `message` and `entropy` lend readable bytes;
/// `scratch` describes writable working memory; `output_signature`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon512_sign(
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    message: Slice,
    entropy: Slice,
    scratch: Scratch,
    output_signature: Option<NonNull<Falcon512Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_512(secret_key, message, entropy, scratch, output_signature)
    })
}

/// Verifies an original padded Falcon-512 `*signature` over `message` under `*public_key`.
///
/// # Safety
///
/// `public_key` and `signature`, when not null, are readable; `message` lends readable bytes;
/// `scratch` describes writable working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon512_verify(
    public_key: Option<NonNull<Falcon512PublicKey>>,
    message: Slice,
    signature: Option<NonNull<Falcon512Signature>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_512(public_key, message, signature, scratch) })
}

/// Derives a deterministic Falcon-1024 key pair from `*seed`, using `scratch`, which is wiped.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_keygen`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon1024_keygen(
    seed: Option<NonNull<FalconSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_secret_key: Option<NonNull<Falcon1024SecretKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keygen_1024(seed, scratch, output_public_key, output_secret_key) })
}

/// Validates `*secret_key` and derives the Falcon-1024 public key into `output_public_key`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_public_key`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon1024_public_key(
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { public_key_1024(secret_key, scratch, output_public_key) })
}

/// Signs `message` with Falcon-1024 using `*secret_key` and `entropy`, writing `output_signature`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_sign`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon1024_sign(
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    message: Slice,
    entropy: Slice,
    scratch: Scratch,
    output_signature: Option<NonNull<Falcon1024Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign_1024(secret_key, message, entropy, scratch, output_signature)
    })
}

/// Verifies an original padded Falcon-1024 `*signature` over `message` under `*public_key`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_verify`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_falcon1024_verify(
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    message: Slice,
    signature: Option<NonNull<Falcon1024Signature>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_1024(public_key, message, signature, scratch) })
}

/// Admits a Falcon-512 signing scratch buffer.
pub(crate) fn admit_sign_512_scratch(scratch: Scratch) -> Result<NonNull<SignScratch512>, Status> {
    let bytes = scratch.admit::<SIGN_512_SCRATCH_BYTES>(SIGN_512_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits a Falcon-512 verification scratch buffer.
pub(crate) fn admit_verify_512_scratch(
    scratch: Scratch,
) -> Result<NonNull<VerifyScratch512>, Status> {
    let bytes = scratch.admit::<VERIFY_512_SCRATCH_BYTES>(VERIFY_512_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits a Falcon-1024 signing scratch buffer.
pub(crate) fn admit_sign_1024_scratch(
    scratch: Scratch,
) -> Result<NonNull<SignScratch1024>, Status> {
    let bytes = scratch.admit::<SIGN_1024_SCRATCH_BYTES>(SIGN_1024_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits a Falcon-1024 verification scratch buffer.
pub(crate) fn admit_verify_1024_scratch(
    scratch: Scratch,
) -> Result<NonNull<VerifyScratch1024>, Status> {
    let bytes = scratch.admit::<VERIFY_1024_SCRATCH_BYTES>(VERIFY_1024_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Borrows a caller's Falcon-512 secret key in place as [`SecretKey512`].
///
/// # Safety
///
/// `pointer` is admitted, readable for `'call`, and separated from every writable buffer.
pub(crate) const unsafe fn lent_secret_512<'call>(
    pointer: NonNull<Falcon512SecretKey>,
) -> &'call SecretKey512 {
    // SAFETY: `SecretKey512` is `#[repr(transparent)]` over `[u8; 1_281]` (asserted above).
    unsafe { pointer.cast::<SecretKey512>().as_ref() }
}

/// Borrows a caller's Falcon-1024 secret key in place as [`SecretKey1024`].
///
/// # Safety
///
/// `pointer` is admitted, readable for `'call`, and separated from every writable buffer.
pub(crate) const unsafe fn lent_secret_1024<'call>(
    pointer: NonNull<Falcon1024SecretKey>,
) -> &'call SecretKey1024 {
    // SAFETY: `SecretKey1024` is `#[repr(transparent)]` over `[u8; 2_305]` (asserted above).
    unsafe { pointer.cast::<SecretKey1024>().as_ref() }
}

/// Maps Falcon verification errors to C API statuses.
pub(crate) const fn verify_status(failure: VerifyError) -> Status {
    match failure {
        VerifyError::InvalidPublicKey | VerifyError::InvalidSignature => Status::CryptoMalformed,
        VerifyError::NormExceeded => Status::CryptoVerificationFailed,
    }
}

/// Maps Falcon signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::AttemptLimitExceeded
        | SignError::InvalidSecretKey
        | SignError::SelfCheckMismatch => Status::CryptoMalformed,
    }
}

/// [`bittensor_metal_crypto_falcon512_keygen`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_keygen`].
unsafe fn keygen_512(
    seed: Option<NonNull<FalconSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
    output_secret_key: Option<NonNull<Falcon512SecretKey>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let output_public = admission::admitted(output_public_key)?;
    let output_secret = admission::admitted(output_secret_key)?;
    let mut working = scratch
        .admit::<KEYGEN_512_SCRATCH_BYTES>(KEYGEN_512_SCRATCH_ALIGNMENT)?
        .cast::<KeygenScratch512>();
    let _: Separated = admission::separate(
        [
            scratch.extent(),
            Extent::pointee(Some(output_public)),
            Extent::pointee(Some(output_secret)),
        ],
        [Extent::pointee(Some(seed))],
    )?;
    // SAFETY: `seed` is admitted and separated from every writable buffer; alignment is 1.
    let FalconSeed { bytes: seed_bytes } = unsafe { seed.as_ref() };
    // SAFETY: `working` is admitted at `KeygenScratch512`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    let mut secret = SecretKey512::ZERO;
    falcon::keygen_512_from_seed(seed_bytes, working, &mut public, &mut secret)
        .map_err(|KeygenError::AttemptLimitExceeded| Status::CryptoMalformed)?;
    // SAFETY: outputs are admitted and separated; written only after keygen succeeds.
    unsafe { admission::put(output_public, Falcon512PublicKey { bytes: public }) };
    // SAFETY: as above; `secret` wipes itself on drop.
    unsafe { admission::put(output_secret, Falcon512SecretKey { bytes: *secret.expose_secret() }) };
    Ok(())
}

/// [`bittensor_metal_crypto_falcon512_public_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_public_key`].
unsafe fn public_key_512(
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon512PublicKey>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let output_public = admission::admitted(output_public_key)?;
    let mut working = admit_sign_512_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_public))],
        [Extent::pointee(Some(secret_key))],
    )?;
    // SAFETY: `secret_key` is admitted and separated from writable buffers.
    let secret = unsafe { lent_secret_512(secret_key) };
    // SAFETY: `working` is admitted at `SignScratch512`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_512];
    falcon::public_key_512(secret, working, &mut public)
        .map_err(|SecretKeyError::InvalidEncoding| Status::CryptoMalformed)?;
    // SAFETY: `output_public` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_public, Falcon512PublicKey { bytes: public }) };
    Ok(())
}

/// [`bittensor_metal_crypto_falcon512_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_sign`].
unsafe fn sign_512(
    secret_key: Option<NonNull<Falcon512SecretKey>>,
    message: Slice,
    entropy: Slice,
    scratch: Scratch,
    output_signature: Option<NonNull<Falcon512Signature>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let output_signature = admission::admitted(output_signature)?;
    let mut working = admit_sign_512_scratch(scratch)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    // SAFETY: the caller lends `entropy` readable for the call.
    let entropy_bytes = unsafe { admission::input(entropy) }?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_signature))],
        [Extent::pointee(Some(secret_key)), message.extent(), entropy.extent()],
    )?;
    // SAFETY: `secret_key` is admitted and separated from writable buffers.
    let secret = unsafe { lent_secret_512(secret_key) };
    // SAFETY: `working` is admitted at `SignScratch512`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut signature = [0_u8; falcon::SIGNATURE_BYTES_512];
    falcon::sign_512_original(secret, message_bytes, entropy_bytes, working, &mut signature)
        .map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_signature, Falcon512Signature { bytes: signature }) };
    Ok(())
}

/// [`bittensor_metal_crypto_falcon512_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon512_verify`].
unsafe fn verify_512(
    public_key: Option<NonNull<Falcon512PublicKey>>,
    message: Slice,
    signature: Option<NonNull<Falcon512Signature>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let signature = admission::admitted(signature)?;
    let mut working = admit_verify_512_scratch(scratch)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [Extent::pointee(Some(public_key)), message.extent(), Extent::pointee(Some(signature))],
    )?;
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let Falcon512PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let Falcon512Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch512`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    falcon::verify_512_original(pk, message_bytes, sig, working).map_err(verify_status)
}

/// [`bittensor_metal_crypto_falcon1024_keygen`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon1024_keygen`].
unsafe fn keygen_1024(
    seed: Option<NonNull<FalconSeed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
    output_secret_key: Option<NonNull<Falcon1024SecretKey>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let output_public = admission::admitted(output_public_key)?;
    let output_secret = admission::admitted(output_secret_key)?;
    let mut working = scratch
        .admit::<KEYGEN_1024_SCRATCH_BYTES>(KEYGEN_1024_SCRATCH_ALIGNMENT)?
        .cast::<KeygenScratch1024>();
    let _: Separated = admission::separate(
        [
            scratch.extent(),
            Extent::pointee(Some(output_public)),
            Extent::pointee(Some(output_secret)),
        ],
        [Extent::pointee(Some(seed))],
    )?;
    // SAFETY: `seed` is admitted and separated from every writable buffer; alignment is 1.
    let FalconSeed { bytes: seed_bytes } = unsafe { seed.as_ref() };
    // SAFETY: `working` is admitted at `KeygenScratch1024`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    let mut secret = SecretKey1024::ZERO;
    falcon::keygen_1024_from_seed(seed_bytes, working, &mut public, &mut secret)
        .map_err(|KeygenError::AttemptLimitExceeded| Status::CryptoMalformed)?;
    // SAFETY: outputs are admitted and separated; written only after keygen succeeds.
    unsafe { admission::put(output_public, Falcon1024PublicKey { bytes: public }) };
    // SAFETY: as above; `secret` wipes itself on drop.
    unsafe {
        admission::put(output_secret, Falcon1024SecretKey { bytes: *secret.expose_secret() });
    }
    Ok(())
}

/// [`bittensor_metal_crypto_falcon1024_public_key`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon1024_public_key`].
unsafe fn public_key_1024(
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<Falcon1024PublicKey>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let output_public = admission::admitted(output_public_key)?;
    let mut working = admit_sign_1024_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_public))],
        [Extent::pointee(Some(secret_key))],
    )?;
    // SAFETY: `secret_key` is admitted and separated from writable buffers.
    let secret = unsafe { lent_secret_1024(secret_key) };
    // SAFETY: `working` is admitted at `SignScratch1024`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut public = [0_u8; falcon::PUBLIC_KEY_BYTES_1024];
    falcon::public_key_1024(secret, working, &mut public)
        .map_err(|SecretKeyError::InvalidEncoding| Status::CryptoMalformed)?;
    // SAFETY: `output_public` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_public, Falcon1024PublicKey { bytes: public }) };
    Ok(())
}

/// [`bittensor_metal_crypto_falcon1024_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon1024_sign`].
unsafe fn sign_1024(
    secret_key: Option<NonNull<Falcon1024SecretKey>>,
    message: Slice,
    entropy: Slice,
    scratch: Scratch,
    output_signature: Option<NonNull<Falcon1024Signature>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let output_signature = admission::admitted(output_signature)?;
    let mut working = admit_sign_1024_scratch(scratch)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    // SAFETY: the caller lends `entropy` readable for the call.
    let entropy_bytes = unsafe { admission::input(entropy) }?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_signature))],
        [Extent::pointee(Some(secret_key)), message.extent(), entropy.extent()],
    )?;
    // SAFETY: `secret_key` is admitted and separated from writable buffers.
    let secret = unsafe { lent_secret_1024(secret_key) };
    // SAFETY: `working` is admitted at `SignScratch1024`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut signature = [0_u8; falcon::SIGNATURE_BYTES_1024];
    falcon::sign_1024_original(secret, message_bytes, entropy_bytes, working, &mut signature)
        .map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::put(output_signature, Falcon1024Signature { bytes: signature }) };
    Ok(())
}

/// [`bittensor_metal_crypto_falcon1024_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_falcon1024_verify`].
unsafe fn verify_1024(
    public_key: Option<NonNull<Falcon1024PublicKey>>,
    message: Slice,
    signature: Option<NonNull<Falcon1024Signature>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let signature = admission::admitted(signature)?;
    let mut working = admit_verify_1024_scratch(scratch)?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [Extent::pointee(Some(public_key)), message.extent(), Extent::pointee(Some(signature))],
    )?;
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let Falcon1024PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let Falcon1024Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch1024`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    falcon::verify_1024_original(pk, message_bytes, sig, working).map_err(verify_status)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::boxed::Box;
    use alloc::{format, vec};
    use core::mem;

    use super::*;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    fn falcon_secret_carriers_redact_debug_and_scratch_getters_match() {
        let seed = FalconSeed { bytes: [0x11; falcon::SEED_BYTES] };
        let sk512 = Box::new(Falcon512SecretKey { bytes: [0x22; falcon::SECRET_KEY_BYTES_512] });
        let sk1024 = Box::new(Falcon1024SecretKey { bytes: [0x33; falcon::SECRET_KEY_BYTES_1024] });
        assert_eq!(format!("{seed:?}"), "FalconSeed(<redacted>)");
        assert_eq!(format!("{sk512:?}"), "Falcon512SecretKey(<redacted>)");
        assert_eq!(format!("{sk1024:?}"), "Falcon1024SecretKey(<redacted>)");
        assert_eq!(bittensor_metal_crypto_falcon512_keygen_scratch_len(), 26_624);
        assert_eq!(bittensor_metal_crypto_falcon512_keygen_scratch_align(), 8);
        assert_eq!(bittensor_metal_crypto_falcon512_sign_scratch_len(), 40_960);
        assert_eq!(bittensor_metal_crypto_falcon512_sign_scratch_align(), 8);
        assert_eq!(bittensor_metal_crypto_falcon512_verify_scratch_len(), 2_048);
        assert_eq!(bittensor_metal_crypto_falcon512_verify_scratch_align(), 2);
        assert_eq!(bittensor_metal_crypto_falcon1024_keygen_scratch_len(), 53_248);
        assert_eq!(bittensor_metal_crypto_falcon1024_keygen_scratch_align(), 8);
        assert_eq!(bittensor_metal_crypto_falcon1024_sign_scratch_len(), 81_920);
        assert_eq!(bittensor_metal_crypto_falcon1024_sign_scratch_align(), 8);
        assert_eq!(bittensor_metal_crypto_falcon1024_verify_scratch_len(), 4_096);
        assert_eq!(bittensor_metal_crypto_falcon1024_verify_scratch_align(), 2);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn falcon512_round_trip_and_uninit_outputs() {
        let seed = FalconSeed { bytes: [0x17; falcon::SEED_BYTES] };
        let mut kg_scratch = vec![mem::MaybeUninit::<u64>::uninit(); KEYGEN_512_SCRATCH_BYTES / 8];
        let mut pk_uninit = Box::new(mem::MaybeUninit::<Falcon512PublicKey>::uninit());
        let mut sk_uninit = Box::new(mem::MaybeUninit::<Falcon512SecretKey>::uninit());
        // SAFETY: uninitialized buffers are separated from `seed`.
        let kg_status = unsafe {
            bittensor_metal_crypto_falcon512_keygen(
                Some(NonNull::from(&seed)),
                Scratch { ptr: kg_scratch.as_mut_ptr().cast(), len: KEYGEN_512_SCRATCH_BYTES },
                NonNull::new(pk_uninit.as_mut_ptr()),
                NonNull::new(sk_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(kg_status, Status::Ok);
        // SAFETY: initialized by `keygen`.
        let pk = unsafe { pk_uninit.assume_init() };
        // SAFETY: initialized by `keygen`.
        let sk = unsafe { sk_uninit.assume_init() };

        let mut sign_scratch = vec![mem::MaybeUninit::<u64>::uninit(); SIGN_512_SCRATCH_BYTES / 8];
        let mut derived_pk = Box::new(mem::MaybeUninit::<Falcon512PublicKey>::uninit());
        // SAFETY: buffers are distinct.
        let pk_status = unsafe {
            bittensor_metal_crypto_falcon512_public_key(
                Some(NonNull::from(&*sk)),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_512_SCRATCH_BYTES },
                NonNull::new(derived_pk.as_mut_ptr()),
            )
        };
        assert_eq!(pk_status, Status::Ok);
        // SAFETY: initialized by `public_key`.
        assert_eq!(unsafe { derived_pk.assume_init() }.bytes, pk.bytes);

        let message = b"falcon-512-message";
        let entropy = b"falcon-512-entropy";
        let mut sig_uninit = Box::new(mem::MaybeUninit::<Falcon512Signature>::uninit());
        // SAFETY: buffers are distinct.
        let sign_status = unsafe {
            bittensor_metal_crypto_falcon512_sign(
                Some(NonNull::from(&*sk)),
                lent(message),
                lent(entropy),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_512_SCRATCH_BYTES },
                NonNull::new(sig_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(sign_status, Status::Ok);
        // SAFETY: initialized by `sign`.
        let sig = unsafe { sig_uninit.assume_init() };

        let mut ver_scratch = vec![mem::MaybeUninit::<u16>::uninit(); VERIFY_512_SCRATCH_BYTES / 2];
        // SAFETY: buffers are distinct.
        let ver_status = unsafe {
            bittensor_metal_crypto_falcon512_verify(
                Some(NonNull::from(&*pk)),
                lent(message),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: ver_scratch.as_mut_ptr().cast(), len: VERIFY_512_SCRATCH_BYTES },
            )
        };
        assert_eq!(ver_status, Status::Ok);
    }

    #[test]
    fn falcon1024_round_trip_and_rejections() {
        let seed = FalconSeed { bytes: [0x29; falcon::SEED_BYTES] };
        let mut kg_scratch = vec![0_u64; KEYGEN_1024_SCRATCH_BYTES / 8];
        let mut pk = Box::new(Falcon1024PublicKey { bytes: [0; falcon::PUBLIC_KEY_BYTES_1024] });
        let mut sk = Box::new(Falcon1024SecretKey { bytes: [0; falcon::SECRET_KEY_BYTES_1024] });
        // SAFETY: buffers are distinct.
        let kg_status = unsafe {
            bittensor_metal_crypto_falcon1024_keygen(
                Some(NonNull::from(&seed)),
                Scratch { ptr: kg_scratch.as_mut_ptr().cast(), len: KEYGEN_1024_SCRATCH_BYTES },
                Some(NonNull::from(&mut *pk)),
                Some(NonNull::from(&mut *sk)),
            )
        };
        assert_eq!(kg_status, Status::Ok);

        let mut sign_scratch = vec![0_u64; SIGN_1024_SCRATCH_BYTES / 8];
        let mut derived_pk =
            Box::new(Falcon1024PublicKey { bytes: [0; falcon::PUBLIC_KEY_BYTES_1024] });
        // SAFETY: buffers are distinct.
        let pk_status = unsafe {
            bittensor_metal_crypto_falcon1024_public_key(
                Some(NonNull::from(&*sk)),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_1024_SCRATCH_BYTES },
                Some(NonNull::from(&mut *derived_pk)),
            )
        };
        assert_eq!(pk_status, Status::Ok);
        assert_eq!(derived_pk.bytes, pk.bytes);

        let message = b"falcon-1024-message";
        let entropy = b"falcon-1024-entropy";
        let mut sig = Box::new(Falcon1024Signature { bytes: [0; falcon::SIGNATURE_BYTES_1024] });
        // SAFETY: buffers are distinct.
        let sign_status = unsafe {
            bittensor_metal_crypto_falcon1024_sign(
                Some(NonNull::from(&*sk)),
                lent(message),
                lent(entropy),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_1024_SCRATCH_BYTES },
                Some(NonNull::from(&mut *sig)),
            )
        };
        assert_eq!(sign_status, Status::Ok);

        let mut ver_scratch = vec![0_u16; VERIFY_1024_SCRATCH_BYTES / 2];
        // SAFETY: buffers are distinct.
        let ver_status = unsafe {
            bittensor_metal_crypto_falcon1024_verify(
                Some(NonNull::from(&*pk)),
                lent(message),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: ver_scratch.as_mut_ptr().cast(), len: VERIFY_1024_SCRATCH_BYTES },
            )
        };
        assert_eq!(ver_status, Status::Ok);

        // Wrong message fails norm check.
        // SAFETY: buffers are distinct.
        let wrong_status = unsafe {
            bittensor_metal_crypto_falcon1024_verify(
                Some(NonNull::from(&*pk)),
                lent(b"wrong-message"),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: ver_scratch.as_mut_ptr().cast(), len: VERIFY_1024_SCRATCH_BYTES },
            )
        };
        assert_eq!(wrong_status, Status::CryptoVerificationFailed);
    }
}

//! The FIPS 204 ML-DSA-65 exports and the mirrors of the header's ML-DSA-65 carriers.
//!
//! Link-isolated from every classical and Falcon export.

use core::fmt;
use core::ptr::NonNull;

use crypto::mldsa::{self, ContextError, KeygenScratch, SignError, SignScratch, VerifyScratch};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{Scratch, Slice};
use crate::status::Status;

/// Bytes of scratch for ML-DSA-65 key generation.
pub const KEYGEN_SCRATCH_BYTES: usize = size_of::<KeygenScratch>();

/// Alignment of scratch for ML-DSA-65 key generation.
pub const KEYGEN_SCRATCH_ALIGNMENT: usize = align_of::<KeygenScratch>();

/// Bytes of scratch for ML-DSA-65 signing.
pub const SIGN_SCRATCH_BYTES: usize = size_of::<SignScratch>();

/// Alignment of scratch for ML-DSA-65 signing.
pub const SIGN_SCRATCH_ALIGNMENT: usize = align_of::<SignScratch>();

/// Bytes of scratch for ML-DSA-65 verification.
pub const VERIFY_SCRATCH_BYTES: usize = size_of::<VerifyScratch>();

/// Alignment of scratch for ML-DSA-65 verification.
pub const VERIFY_SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch>();

/// A secret 32-byte ML-DSA-65 key-generation seed (`BittensorMetalMlDsa65Seed`).
#[repr(C)]
pub struct MlDsa65Seed {
    /// The secret seed `xi`.
    pub bytes: [u8; mldsa::SEED_BYTES],
}

impl fmt::Debug for MlDsa65Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa65Seed(<redacted>)")
    }
}

/// Secret 32-byte per-signature hedging randomness (`BittensorMetalMlDsa65Randomness`).
#[repr(C)]
pub struct MlDsa65Randomness {
    /// Hedging randomness `rnd` (all zeros for deterministic signing).
    pub bytes: [u8; mldsa::RND_BYTES],
}

impl fmt::Debug for MlDsa65Randomness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa65Randomness(<redacted>)")
    }
}

/// An encoded 1,952-byte ML-DSA-65 public key (`BittensorMetalMlDsa65PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa65PublicKey {
    /// The FIPS 204 encoding `rho || t1`.
    pub bytes: [u8; mldsa::PUBLIC_KEY_BYTES],
}

/// A secret 4,032-byte ML-DSA-65 secret key (`BittensorMetalMlDsa65SecretKey`).
#[repr(C)]
pub struct MlDsa65SecretKey {
    /// The FIPS 204 encoding `rho || K || tr || s1 || s2 || t0`.
    pub bytes: [u8; mldsa::SECRET_KEY_BYTES],
}

impl fmt::Debug for MlDsa65SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa65SecretKey(<redacted>)")
    }
}

/// An encoded 3,309-byte ML-DSA-65 signature (`BittensorMetalMlDsa65Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa65Signature {
    /// The FIPS 204 encoding `c_tilde || z || h`.
    pub bytes: [u8; mldsa::SIGNATURE_BYTES],
}

/// A 64-byte ML-DSA-65 public-key digest `tr` (`BittensorMetalMlDsa65Tr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa65Tr {
    /// `SHAKE256(pk, 64)`.
    pub bytes: [u8; mldsa::TR_BYTES],
}

/// A 64-byte ML-DSA-65 message representative `mu` (`BittensorMetalMlDsa65Mu`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa65Mu {
    /// `SHAKE256(tr || [0x00, |ctx|] || ctx || message, 64)`.
    pub bytes: [u8; mldsa::MU_BYTES],
}

const _: () = assert!(
    size_of::<MlDsa65Seed>() == mldsa::SEED_BYTES
        && size_of::<MlDsa65Randomness>() == mldsa::RND_BYTES
        && size_of::<MlDsa65PublicKey>() == mldsa::PUBLIC_KEY_BYTES
        && size_of::<MlDsa65SecretKey>() == mldsa::SECRET_KEY_BYTES
        && size_of::<MlDsa65Signature>() == mldsa::SIGNATURE_BYTES
        && size_of::<MlDsa65Tr>() == mldsa::TR_BYTES
        && size_of::<MlDsa65Mu>() == mldsa::MU_BYTES
        && align_of::<MlDsa65Seed>() == 1
        && align_of::<MlDsa65Randomness>() == 1
        && align_of::<MlDsa65PublicKey>() == 1
        && align_of::<MlDsa65SecretKey>() == 1
        && align_of::<MlDsa65Signature>() == 1
        && align_of::<MlDsa65Tr>() == 1
        && align_of::<MlDsa65Mu>() == 1,
    "ML-DSA-65 carriers are exact-size byte arrays with alignment 1",
);

/// Returns the ML-DSA-65 key-generation scratch size in bytes (`6,144`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_keygen_scratch_len() -> usize {
    KEYGEN_SCRATCH_BYTES
}

/// Returns the ML-DSA-65 key-generation scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_keygen_scratch_align() -> usize {
    KEYGEN_SCRATCH_ALIGNMENT
}

/// Returns the ML-DSA-65 signing scratch size in bytes (`8,192`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_sign_scratch_len() -> usize {
    SIGN_SCRATCH_BYTES
}

/// Returns the ML-DSA-65 signing scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_sign_scratch_align() -> usize {
    SIGN_SCRATCH_ALIGNMENT
}

/// Returns the ML-DSA-65 verification scratch size in bytes (`7,168`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_verify_scratch_len() -> usize {
    VERIFY_SCRATCH_BYTES
}

/// Returns the ML-DSA-65 verification scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor_metal.h returns usize
pub const extern "C" fn bittensor_metal_crypto_mldsa65_verify_scratch_align() -> usize {
    VERIFY_SCRATCH_ALIGNMENT
}

/// Derives an ML-DSA-65 key pair from `*seed`, using `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `seed`, when not null, is readable; `scratch` describes writable working memory;
/// `output_public_key` and `output_secret_key`, when not null, are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_keygen(
    seed: Option<NonNull<MlDsa65Seed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa65SecretKey>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { keygen(seed, scratch, output_public_key, output_secret_key) })
}

/// Computes `tr = SHAKE256(public_key, 64)` into `output_tr`.
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_tr`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_compute_tr(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_tr: Option<NonNull<MlDsa65Tr>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compute_tr(public_key, output_tr) })
}

/// Computes the FIPS 204 pure-mode message representative `mu` into `output_mu`.
///
/// # Safety
///
/// `tr`, when not null, is readable; `context` and `message` lend readable bytes; `output_mu`,
/// when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_compute_mu(
    tr: Option<NonNull<MlDsa65Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa65Mu>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compute_mu(tr, context, message, output_mu) })
}

/// Signs `message` under pure-mode `context` with `*secret_key` and `*randomness` into
/// `output_signature`, using `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `secret_key` and `randomness`, when not null, are readable; `context` and `message` lend
/// readable bytes; `scratch` describes writable working memory; `output_signature`, when not
/// null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_sign(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa65Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe {
        sign(secret_key, context, message, randomness, scratch, output_signature)
    })
}

/// Signs a precomputed 64-byte message representative `*mu` with `*secret_key` and `*randomness`
/// into `output_signature`, using `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `secret_key`, `mu`, and `randomness`, when not null, are readable; `scratch` describes
/// writable working memory; `output_signature`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_sign_mu(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    mu: Option<NonNull<MlDsa65Mu>>,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa65Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign_mu(secret_key, mu, randomness, scratch, output_signature) })
}

/// Verifies a pure-mode ML-DSA-65 `*signature` over `context` and `message` under `*public_key`
/// with Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `public_key` and `signature`, when not null, are readable; `context` and `message` lend
/// readable bytes; `scratch` describes writable working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_verify(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    context: Slice,
    message: Slice,
    signature: Option<NonNull<MlDsa65Signature>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(public_key, context, message, signature, scratch) })
}

/// Verifies an ML-DSA-65 `*signature` over a precomputed `*mu` under `*public_key` with
/// Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `public_key`, `mu`, and `signature`, when not null, are readable; `scratch` describes writable
/// working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_mldsa65_verify_mu(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    mu: Option<NonNull<MlDsa65Mu>>,
    signature: Option<NonNull<MlDsa65Signature>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_mu(public_key, mu, signature, scratch) })
}

/// Admits an ML-DSA-65 signing scratch buffer.
pub(crate) fn admit_sign_scratch(scratch: Scratch) -> Result<NonNull<SignScratch>, Status> {
    let bytes = scratch.admit::<SIGN_SCRATCH_BYTES>(SIGN_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits an ML-DSA-65 verification scratch buffer.
pub(crate) fn admit_verify_scratch(scratch: Scratch) -> Result<NonNull<VerifyScratch>, Status> {
    let bytes = scratch.admit::<VERIFY_SCRATCH_BYTES>(VERIFY_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits an ML-DSA-65 key-generation scratch buffer.
fn admit_keygen_scratch(scratch: Scratch) -> Result<NonNull<KeygenScratch>, Status> {
    let bytes = scratch.admit::<KEYGEN_SCRATCH_BYTES>(KEYGEN_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Maps ML-DSA-65 signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::ContextTooLong => Status::InvalidArgument,
        SignError::InvalidSecretKey | SignError::RejectionLimitExceeded => Status::CryptoMalformed,
    }
}

/// [`bittensor_metal_crypto_mldsa65_keygen`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_keygen`].
unsafe fn keygen(
    seed: Option<NonNull<MlDsa65Seed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa65SecretKey>>,
) -> Result<(), Status> {
    let seed = admission::admitted(seed)?;
    let mut public_key = admission::admitted(output_public_key)?;
    let mut secret_key = admission::admitted(output_secret_key)?;
    let mut working = admit_keygen_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(public_key)), Extent::pointee(Some(secret_key))],
        [Extent::pointee(Some(seed))],
    )?;
    // SAFETY: `seed` is admitted and separated from every output; alignment is 1.
    let MlDsa65Seed { bytes: seed_bytes } = unsafe { seed.as_ref() };
    // SAFETY: `working` is admitted at `KeygenScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `public_key` and `secret_key` are admitted, separated, alignment 1, and
    // `keygen_from_seed` is infallible; zeroing initializes caller memory before `&mut`.
    unsafe { public_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: as above.
    unsafe { secret_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: both outputs are initialized and exclusively lent.
    let public = unsafe { public_key.as_mut() };
    // SAFETY: as above.
    let secret = unsafe { secret_key.as_mut() };
    mldsa::keygen_from_seed(seed_bytes, working, &mut public.bytes, &mut secret.bytes);
    Ok(())
}

/// [`bittensor_metal_crypto_mldsa65_compute_tr`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_compute_tr`].
unsafe fn compute_tr(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    output_tr: Option<NonNull<MlDsa65Tr>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let output_tr = admission::admitted(output_tr)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_tr))],
        [Extent::pointee(Some(public_key))],
    )?;
    // SAFETY: `public_key` is admitted and separated from `output_tr`; alignment is 1.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let mut digest = [0_u8; mldsa::TR_BYTES];
    mldsa::compute_tr(pk, &mut digest);
    // SAFETY: `output_tr` is admitted and separated from `public_key`.
    unsafe { admission::put(output_tr, MlDsa65Tr { bytes: digest }) };
    Ok(())
}

/// [`bittensor_metal_crypto_mldsa65_compute_mu`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_compute_mu`].
unsafe fn compute_mu(
    tr: Option<NonNull<MlDsa65Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa65Mu>>,
) -> Result<(), Status> {
    let tr = admission::admitted(tr)?;
    let output_mu = admission::admitted(output_mu)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_mu))],
        [Extent::pointee(Some(tr)), context.extent(), message.extent()],
    )?;
    // SAFETY: `tr` is admitted and separated from `output_mu`; alignment is 1.
    let MlDsa65Tr { bytes: tr_bytes } = unsafe { tr.as_ref() };
    let mut digest = [0_u8; mldsa::MU_BYTES];
    mldsa::compute_mu(tr_bytes, context_bytes, message_bytes, &mut digest)
        .map_err(|ContextError::TooLong| Status::InvalidArgument)?;
    // SAFETY: `output_mu` is admitted and separated from every input.
    unsafe { admission::put(output_mu, MlDsa65Mu { bytes: digest }) };
    Ok(())
}

/// [`bittensor_metal_crypto_mldsa65_sign`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_sign`].
unsafe fn sign(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa65Signature>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let randomness = admission::admitted(randomness)?;
    let output_signature = admission::admitted(output_signature)?;
    let mut working = admit_sign_scratch(scratch)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_signature))],
        [
            Extent::pointee(Some(secret_key)),
            context.extent(),
            message.extent(),
            Extent::pointee(Some(randomness)),
        ],
    )?;
    if context_bytes.len() > mldsa::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `secret_key` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa65SecretKey { bytes: sk } = unsafe { secret_key.as_ref() };
    // SAFETY: `randomness` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa65Randomness { bytes: rnd } = unsafe { randomness.as_ref() };
    // SAFETY: `working` is admitted at `SignScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut signature = [0_u8; mldsa::SIGNATURE_BYTES];
    mldsa::sign_with_context(sk, context_bytes, message_bytes, rnd, working, &mut signature)
        .map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated from every input; written only on Ok.
    unsafe { admission::copy_bytes(output_signature, &signature) };
    Ok(())
}

/// [`bittensor_metal_crypto_mldsa65_sign_mu`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_sign_mu`].
unsafe fn sign_mu(
    secret_key: Option<NonNull<MlDsa65SecretKey>>,
    mu: Option<NonNull<MlDsa65Mu>>,
    randomness: Option<NonNull<MlDsa65Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa65Signature>>,
) -> Result<(), Status> {
    let secret_key = admission::admitted(secret_key)?;
    let mu = admission::admitted(mu)?;
    let randomness = admission::admitted(randomness)?;
    let output_signature = admission::admitted(output_signature)?;
    let mut working = admit_sign_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent(), Extent::pointee(Some(output_signature))],
        [
            Extent::pointee(Some(secret_key)),
            Extent::pointee(Some(mu)),
            Extent::pointee(Some(randomness)),
        ],
    )?;
    // SAFETY: `secret_key` is admitted and separated; alignment is 1.
    let MlDsa65SecretKey { bytes: sk } = unsafe { secret_key.as_ref() };
    // SAFETY: `mu` is admitted and separated; alignment is 1.
    let MlDsa65Mu { bytes: mu_bytes } = unsafe { mu.as_ref() };
    // SAFETY: `randomness` is admitted and separated; alignment is 1.
    let MlDsa65Randomness { bytes: rnd } = unsafe { randomness.as_ref() };
    // SAFETY: `working` is admitted at `SignScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut signature = [0_u8; mldsa::SIGNATURE_BYTES];
    mldsa::sign_mu(sk, mu_bytes, rnd, working, &mut signature).map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::copy_bytes(output_signature, &signature) };
    Ok(())
}

/// [`bittensor_metal_crypto_mldsa65_verify`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_verify`].
unsafe fn verify(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    context: Slice,
    message: Slice,
    signature: Option<NonNull<MlDsa65Signature>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let signature = admission::admitted(signature)?;
    let mut working = admit_verify_scratch(scratch)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [
            Extent::pointee(Some(public_key)),
            context.extent(),
            message.extent(),
            Extent::pointee(Some(signature)),
        ],
    )?;
    if context_bytes.len() > mldsa::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa65Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if mldsa::verify(pk, context_bytes, message_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

/// [`bittensor_metal_crypto_mldsa65_verify_mu`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_mldsa65_verify_mu`].
unsafe fn verify_mu(
    public_key: Option<NonNull<MlDsa65PublicKey>>,
    mu: Option<NonNull<MlDsa65Mu>>,
    signature: Option<NonNull<MlDsa65Signature>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let mu = admission::admitted(mu)?;
    let signature = admission::admitted(signature)?;
    let mut working = admit_verify_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(mu)),
            Extent::pointee(Some(signature)),
        ],
    )?;
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa65PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `mu` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa65Mu { bytes: mu_bytes } = unsafe { mu.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa65Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if mldsa::verify_mu(pk, mu_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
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
    fn mldsa65_secret_carriers_redact_debug_and_scratch_getters_match() {
        let seed = MlDsa65Seed { bytes: [0x11; mldsa::SEED_BYTES] };
        let rnd = MlDsa65Randomness { bytes: [0x22; mldsa::RND_BYTES] };
        let sk = Box::new(MlDsa65SecretKey { bytes: [0x33; mldsa::SECRET_KEY_BYTES] });
        assert_eq!(format!("{seed:?}"), "MlDsa65Seed(<redacted>)");
        assert_eq!(format!("{rnd:?}"), "MlDsa65Randomness(<redacted>)");
        assert_eq!(format!("{sk:?}"), "MlDsa65SecretKey(<redacted>)");
        assert_eq!(bittensor_metal_crypto_mldsa65_keygen_scratch_len(), 6_144);
        assert_eq!(bittensor_metal_crypto_mldsa65_keygen_scratch_align(), 4);
        assert_eq!(bittensor_metal_crypto_mldsa65_sign_scratch_len(), 8_192);
        assert_eq!(bittensor_metal_crypto_mldsa65_sign_scratch_align(), 4);
        assert_eq!(bittensor_metal_crypto_mldsa65_verify_scratch_len(), 7_168);
        assert_eq!(bittensor_metal_crypto_mldsa65_verify_scratch_align(), 4);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn mldsa65_round_trip_and_uninit_outputs_and_rejections() {
        let seed = MlDsa65Seed { bytes: [0x42; mldsa::SEED_BYTES] };
        let rnd = MlDsa65Randomness { bytes: [0_u8; mldsa::RND_BYTES] };
        let mut kg_scratch = vec![mem::MaybeUninit::<u32>::uninit(); KEYGEN_SCRATCH_BYTES / 4];
        let mut pk_uninit = Box::new(mem::MaybeUninit::<MlDsa65PublicKey>::uninit());
        let mut sk_uninit = Box::new(mem::MaybeUninit::<MlDsa65SecretKey>::uninit());
        // SAFETY: uninitialized buffers are separated from `seed`.
        let kg_status = unsafe {
            bittensor_metal_crypto_mldsa65_keygen(
                Some(NonNull::from(&seed)),
                Scratch { ptr: kg_scratch.as_mut_ptr().cast(), len: KEYGEN_SCRATCH_BYTES },
                NonNull::new(pk_uninit.as_mut_ptr()),
                NonNull::new(sk_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(kg_status, Status::Ok);
        // SAFETY: initialized by `keygen`.
        let pk = unsafe { pk_uninit.assume_init() };
        // SAFETY: initialized by `keygen`.
        let sk = unsafe { sk_uninit.assume_init() };

        let mut tr_uninit = mem::MaybeUninit::<MlDsa65Tr>::uninit();
        // SAFETY: `tr_uninit` is writable and separated from `pk`.
        let tr_status = unsafe {
            bittensor_metal_crypto_mldsa65_compute_tr(
                Some(NonNull::from(&*pk)),
                NonNull::new(tr_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(tr_status, Status::Ok);
        // SAFETY: initialized by `compute_tr`.
        let tr = unsafe { tr_uninit.assume_init() };

        let context = b"bittensor/ms/v2/tx";
        let message = b"release-499-mldsa";
        let mut mu_uninit = mem::MaybeUninit::<MlDsa65Mu>::uninit();
        // SAFETY: `mu_uninit` is writable and separated from inputs.
        let mu_status = unsafe {
            bittensor_metal_crypto_mldsa65_compute_mu(
                Some(NonNull::from(&tr)),
                lent(context),
                lent(message),
                NonNull::new(mu_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(mu_status, Status::Ok);
        // SAFETY: initialized by `compute_mu`.
        let mu = unsafe { mu_uninit.assume_init() };

        let mut sign_scratch = vec![mem::MaybeUninit::<u32>::uninit(); SIGN_SCRATCH_BYTES / 4];
        let mut sig_uninit = Box::new(mem::MaybeUninit::<MlDsa65Signature>::uninit());
        // SAFETY: all inputs and outputs are distinct.
        let sign_status = unsafe {
            bittensor_metal_crypto_mldsa65_sign(
                Some(NonNull::from(&*sk)),
                lent(context),
                lent(message),
                Some(NonNull::from(&rnd)),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_SCRATCH_BYTES },
                NonNull::new(sig_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(sign_status, Status::Ok);
        // SAFETY: initialized by `sign`.
        let mut sig = unsafe { sig_uninit.assume_init() };

        let mut sig_mu_uninit = Box::new(mem::MaybeUninit::<MlDsa65Signature>::uninit());
        // SAFETY: all inputs and outputs are distinct.
        let sign_mu_status = unsafe {
            bittensor_metal_crypto_mldsa65_sign_mu(
                Some(NonNull::from(&*sk)),
                Some(NonNull::from(&mu)),
                Some(NonNull::from(&rnd)),
                Scratch { ptr: sign_scratch.as_mut_ptr().cast(), len: SIGN_SCRATCH_BYTES },
                NonNull::new(sig_mu_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(sign_mu_status, Status::Ok);
        // SAFETY: initialized by `sign_mu`.
        let sig_mu = unsafe { sig_mu_uninit.assume_init() };
        assert_eq!(sig.bytes, sig_mu.bytes);
        verify_mldsa65_and_rejections(&pk, &mu, context, message, &mut sig);
    }

    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller scratch under Miri")]
    fn verify_mldsa65_and_rejections(
        pk: &MlDsa65PublicKey,
        mu: &MlDsa65Mu,
        context: &[u8],
        message: &[u8],
        sig: &mut MlDsa65Signature,
    ) {
        let mut verify_scratch = vec![mem::MaybeUninit::<u32>::uninit(); VERIFY_SCRATCH_BYTES / 4];
        // SAFETY: all inputs and scratch are distinct.
        let ver_status = unsafe {
            bittensor_metal_crypto_mldsa65_verify(
                Some(NonNull::from(pk)),
                lent(context),
                lent(message),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
            )
        };
        assert_eq!(ver_status, Status::Ok);

        // SAFETY: all inputs and scratch are distinct.
        let ver_mu_status = unsafe {
            bittensor_metal_crypto_mldsa65_verify_mu(
                Some(NonNull::from(pk)),
                Some(NonNull::from(mu)),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
            )
        };
        assert_eq!(ver_mu_status, Status::Ok);

        let mut aligned_buf = vec![0_u32; VERIFY_SCRATCH_BYTES / 4 + 1];
        let misaligned = aligned_buf.as_mut_ptr().cast::<u8>().wrapping_add(1);
        // SAFETY: misaligned scratch is rejected before any access.
        let mis_status = unsafe {
            bittensor_metal_crypto_mldsa65_verify_mu(
                Some(NonNull::from(pk)),
                Some(NonNull::from(mu)),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: misaligned, len: VERIFY_SCRATCH_BYTES },
            )
        };
        assert_eq!(mis_status, Status::MisalignedBuffer);

        // SAFETY: short scratch is rejected before any access.
        let short_status = unsafe {
            bittensor_metal_crypto_mldsa65_verify_mu(
                Some(NonNull::from(pk)),
                Some(NonNull::from(mu)),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: aligned_buf.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES - 1 },
            )
        };
        assert_eq!(short_status, Status::InsufficientScratch);

        sig.bytes[0] ^= 1;
        // SAFETY: tampered signature fails verification.
        let bad_status = unsafe {
            bittensor_metal_crypto_mldsa65_verify(
                Some(NonNull::from(pk)),
                lent(context),
                lent(message),
                Some(NonNull::from(&*sig)),
                Scratch { ptr: verify_scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
            )
        };
        assert_eq!(bad_status, Status::CryptoVerificationFailed);
    }
}

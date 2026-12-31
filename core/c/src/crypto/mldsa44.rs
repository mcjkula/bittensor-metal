//! The FIPS 204 ML-DSA-44 exports and the mirrors of the header's ML-DSA-44 carriers.
//!
//! Link-isolated from every classical, ML-DSA-65, SLH-DSA, P-384, and Falcon export.

use core::fmt;
use core::ptr::NonNull;

use bittensor_crypto::mldsa::ml44::{self, KeygenScratch, SignScratch, VerifyScratch};
use bittensor_crypto::mldsa::{ContextError, SignError};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{Scratch, Slice};
use crate::status::Status;

#[cfg(test)]
mod tests;

/// Bytes of scratch for ML-DSA-44 key generation (`5,120`).
pub const KEYGEN_SCRATCH_BYTES: usize = size_of::<KeygenScratch>();

/// Alignment of scratch for ML-DSA-44 key generation (`4`).
pub const KEYGEN_SCRATCH_ALIGNMENT: usize = align_of::<KeygenScratch>();

/// Bytes of scratch for ML-DSA-44 signing (`6,144`).
pub const SIGN_SCRATCH_BYTES: usize = size_of::<SignScratch>();

/// Alignment of scratch for ML-DSA-44 signing (`4`).
pub const SIGN_SCRATCH_ALIGNMENT: usize = align_of::<SignScratch>();

/// Bytes of scratch for ML-DSA-44 verification (`6,144`).
pub const VERIFY_SCRATCH_BYTES: usize = size_of::<VerifyScratch>();

/// Alignment of scratch for ML-DSA-44 verification (`4`).
pub const VERIFY_SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch>();

/// A secret 32-byte ML-DSA-44 key-generation seed (`BtMlDsa44Seed`).
#[repr(C)]
pub struct MlDsa44Seed {
    /// The secret seed `xi`.
    pub bytes: [u8; ml44::SEED_BYTES],
}

impl fmt::Debug for MlDsa44Seed {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa44Seed(<redacted>)")
    }
}

/// Secret 32-byte per-signature hedging randomness (`BtMlDsa44Randomness`).
#[repr(C)]
pub struct MlDsa44Randomness {
    /// Hedging randomness `rnd` (all zeros for deterministic signing).
    pub bytes: [u8; ml44::RND_BYTES],
}

impl fmt::Debug for MlDsa44Randomness {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa44Randomness(<redacted>)")
    }
}

/// An encoded 1,312-byte ML-DSA-44 public key (`BtMlDsa44PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa44PublicKey {
    /// The FIPS 204 encoding `rho || t1`.
    pub bytes: [u8; ml44::PUBLIC_KEY_BYTES],
}

/// A secret 2,560-byte ML-DSA-44 secret key (`BtMlDsa44SecretKey`).
#[repr(C)]
pub struct MlDsa44SecretKey {
    /// The FIPS 204 encoding `rho || K || tr || s1 || s2 || t0`.
    pub bytes: [u8; ml44::SECRET_KEY_BYTES],
}

impl fmt::Debug for MlDsa44SecretKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("MlDsa44SecretKey(<redacted>)")
    }
}

/// An encoded 2,420-byte ML-DSA-44 signature (`BtMlDsa44Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa44Signature {
    /// The FIPS 204 encoding `c_tilde || z || h`.
    pub bytes: [u8; ml44::SIGNATURE_BYTES],
}

/// A 64-byte ML-DSA-44 public-key digest `tr` (`BtMlDsa44Tr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa44Tr {
    /// `SHAKE256(pk, 64)`.
    pub bytes: [u8; ml44::TR_BYTES],
}

/// A 64-byte ML-DSA-44 message representative `mu` (`BtMlDsa44Mu`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa44Mu {
    /// `SHAKE256(tr || [0x00, |ctx|] || ctx || message, 64)`.
    pub bytes: [u8; ml44::MU_BYTES],
}

const _: () = assert!(
    size_of::<MlDsa44Seed>() == ml44::SEED_BYTES
        && size_of::<MlDsa44Randomness>() == ml44::RND_BYTES
        && size_of::<MlDsa44PublicKey>() == ml44::PUBLIC_KEY_BYTES
        && size_of::<MlDsa44SecretKey>() == ml44::SECRET_KEY_BYTES
        && size_of::<MlDsa44Signature>() == ml44::SIGNATURE_BYTES
        && size_of::<MlDsa44Tr>() == ml44::TR_BYTES
        && size_of::<MlDsa44Mu>() == ml44::MU_BYTES
        && align_of::<MlDsa44Seed>() == 1
        && align_of::<MlDsa44Randomness>() == 1
        && align_of::<MlDsa44PublicKey>() == 1
        && align_of::<MlDsa44SecretKey>() == 1
        && align_of::<MlDsa44Signature>() == 1
        && align_of::<MlDsa44Tr>() == 1
        && align_of::<MlDsa44Mu>() == 1,
    "ML-DSA-44 carriers are exact-size byte arrays with alignment 1",
);

/// Returns the ML-DSA-44 key-generation scratch size in bytes (`5,120`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_keygen_scratch_len() -> usize {
    KEYGEN_SCRATCH_BYTES
}

/// Returns the ML-DSA-44 key-generation scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_keygen_scratch_align() -> usize {
    KEYGEN_SCRATCH_ALIGNMENT
}

/// Returns the ML-DSA-44 signing scratch size in bytes (`6,144`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_sign_scratch_len() -> usize {
    SIGN_SCRATCH_BYTES
}

/// Returns the ML-DSA-44 signing scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_sign_scratch_align() -> usize {
    SIGN_SCRATCH_ALIGNMENT
}

/// Returns the ML-DSA-44 verification scratch size in bytes (`6,144`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_verify_scratch_len() -> usize {
    VERIFY_SCRATCH_BYTES
}

/// Returns the ML-DSA-44 verification scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa44_verify_scratch_align() -> usize {
    VERIFY_SCRATCH_ALIGNMENT
}

/// Derives an ML-DSA-44 key pair from `*seed`, using `scratch` as working memory, which is wiped.
///
/// # Safety
///
/// `seed`, when not null, is readable; `scratch` describes writable working memory;
/// `output_public_key` and `output_secret_key`, when not null, are writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa44_keygen(
    seed: Option<NonNull<MlDsa44Seed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa44PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa44SecretKey>>,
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
pub unsafe extern "C" fn bt_crypto_mldsa44_compute_tr(
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    output_tr: Option<NonNull<MlDsa44Tr>>,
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
pub unsafe extern "C" fn bt_crypto_mldsa44_compute_mu(
    tr: Option<NonNull<MlDsa44Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa44Mu>>,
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
pub unsafe extern "C" fn bt_crypto_mldsa44_sign(
    secret_key: Option<NonNull<MlDsa44SecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<MlDsa44Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa44Signature>>,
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
pub unsafe extern "C" fn bt_crypto_mldsa44_sign_mu(
    secret_key: Option<NonNull<MlDsa44SecretKey>>,
    mu: Option<NonNull<MlDsa44Mu>>,
    randomness: Option<NonNull<MlDsa44Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa44Signature>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { sign_mu(secret_key, mu, randomness, scratch, output_signature) })
}

/// Verifies a pure-mode ML-DSA-44 `*signature` over `context` and `message` under `*public_key`
/// with Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are readable; `context` and `message` lend
/// readable bytes; `scratch` describes writable working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa44_verify(
    signature: Option<NonNull<MlDsa44Signature>>,
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    context: Slice,
    message: Slice,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, context, message, scratch) })
}

/// Verifies an ML-DSA-44 `*signature` over a precomputed `*mu` under `*public_key` with
/// Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `signature`, `public_key`, and `mu`, when not null, are readable; `scratch` describes writable
/// working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa44_verify_mu(
    signature: Option<NonNull<MlDsa44Signature>>,
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    mu: Option<NonNull<MlDsa44Mu>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_mu(signature, public_key, mu, scratch) })
}

/// Admits an ML-DSA-44 signing scratch buffer.
pub(crate) fn admit_sign_scratch(scratch: Scratch) -> Result<NonNull<SignScratch>, Status> {
    let bytes = scratch.admit::<SIGN_SCRATCH_BYTES>(SIGN_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits an ML-DSA-44 verification scratch buffer.
pub(crate) fn admit_verify_scratch(scratch: Scratch) -> Result<NonNull<VerifyScratch>, Status> {
    let bytes = scratch.admit::<VERIFY_SCRATCH_BYTES>(VERIFY_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Admits an ML-DSA-44 key-generation scratch buffer.
pub(crate) fn admit_keygen_scratch(scratch: Scratch) -> Result<NonNull<KeygenScratch>, Status> {
    let bytes = scratch.admit::<KEYGEN_SCRATCH_BYTES>(KEYGEN_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// Maps ML-DSA-44 signing errors to C API statuses.
const fn sign_status(failure: SignError) -> Status {
    match failure {
        SignError::ContextTooLong => Status::InvalidArgument,
        SignError::InvalidSecretKey | SignError::RejectionLimitExceeded => Status::CryptoMalformed,
    }
}

/// [`bt_crypto_mldsa44_keygen`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_keygen`].
unsafe fn keygen(
    seed: Option<NonNull<MlDsa44Seed>>,
    scratch: Scratch,
    output_public_key: Option<NonNull<MlDsa44PublicKey>>,
    output_secret_key: Option<NonNull<MlDsa44SecretKey>>,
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
    let MlDsa44Seed { bytes: seed_bytes } = unsafe { seed.as_ref() };
    // SAFETY: `working` is admitted at `KeygenScratch`'s alignment and separated.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    // SAFETY: `public_key` is admitted, separated, alignment 1, and `keygen_from_seed` is infallible.
    unsafe { public_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: `secret_key` is admitted, separated, alignment 1, and `keygen_from_seed` is infallible.
    unsafe { secret_key.as_ptr().write_bytes(0, 1) };
    // SAFETY: `public_key` is initialized and exclusively lent.
    let public = unsafe { public_key.as_mut() };
    // SAFETY: `secret_key` is initialized and exclusively lent.
    let secret = unsafe { secret_key.as_mut() };
    ml44::keygen_from_seed(seed_bytes, working, &mut public.bytes, &mut secret.bytes);
    Ok(())
}

/// [`bt_crypto_mldsa44_compute_tr`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_compute_tr`].
unsafe fn compute_tr(
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    output_tr: Option<NonNull<MlDsa44Tr>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let output_tr = admission::admitted(output_tr)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_tr))],
        [Extent::pointee(Some(public_key))],
    )?;
    // SAFETY: `public_key` is admitted and separated from `output_tr`; alignment is 1.
    let MlDsa44PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let mut digest = [0_u8; ml44::TR_BYTES];
    ml44::compute_tr(pk, &mut digest);
    // SAFETY: `output_tr` is admitted and separated from `public_key`.
    unsafe { admission::put(output_tr, MlDsa44Tr { bytes: digest }) };
    Ok(())
}

/// [`bt_crypto_mldsa44_compute_mu`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_compute_mu`].
unsafe fn compute_mu(
    tr: Option<NonNull<MlDsa44Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa44Mu>>,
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
    let MlDsa44Tr { bytes: tr_bytes } = unsafe { tr.as_ref() };
    let mut digest = [0_u8; ml44::MU_BYTES];
    ml44::compute_mu(tr_bytes, context_bytes, message_bytes, &mut digest)
        .map_err(|ContextError::TooLong| Status::InvalidArgument)?;
    // SAFETY: `output_mu` is admitted and separated from every input.
    unsafe { admission::put(output_mu, MlDsa44Mu { bytes: digest }) };
    Ok(())
}

/// [`bt_crypto_mldsa44_sign`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_sign`].
unsafe fn sign(
    secret_key: Option<NonNull<MlDsa44SecretKey>>,
    context: Slice,
    message: Slice,
    randomness: Option<NonNull<MlDsa44Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa44Signature>>,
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
    // SAFETY: `working` is admitted at `SignScratch`'s alignment and separated.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if context_bytes.len() > ml44::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `secret_key` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa44SecretKey { bytes: sk } = unsafe { secret_key.as_ref() };
    // SAFETY: `randomness` is admitted and separated from writable buffers; alignment is 1.
    let MlDsa44Randomness { bytes: rnd } = unsafe { randomness.as_ref() };
    let mut signature = [0_u8; ml44::SIGNATURE_BYTES];
    ml44::sign_with_context(sk, context_bytes, message_bytes, rnd, working, &mut signature)
        .map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated from every input; written only on Ok.
    unsafe { admission::copy_bytes(output_signature, &signature) };
    Ok(())
}

/// [`bt_crypto_mldsa44_sign_mu`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_sign_mu`].
unsafe fn sign_mu(
    secret_key: Option<NonNull<MlDsa44SecretKey>>,
    mu: Option<NonNull<MlDsa44Mu>>,
    randomness: Option<NonNull<MlDsa44Randomness>>,
    scratch: Scratch,
    output_signature: Option<NonNull<MlDsa44Signature>>,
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
    let MlDsa44SecretKey { bytes: sk } = unsafe { secret_key.as_ref() };
    // SAFETY: `mu` is admitted and separated; alignment is 1.
    let MlDsa44Mu { bytes: mu_bytes } = unsafe { mu.as_ref() };
    // SAFETY: `randomness` is admitted and separated; alignment is 1.
    let MlDsa44Randomness { bytes: rnd } = unsafe { randomness.as_ref() };
    // SAFETY: `working` is admitted at `SignScratch`'s alignment and separated.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    let mut signature = [0_u8; ml44::SIGNATURE_BYTES];
    ml44::sign_mu(sk, mu_bytes, rnd, working, &mut signature).map_err(sign_status)?;
    // SAFETY: `output_signature` is admitted and separated; written only on Ok.
    unsafe { admission::copy_bytes(output_signature, &signature) };
    Ok(())
}

/// [`bt_crypto_mldsa44_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_verify`].
unsafe fn verify(
    signature: Option<NonNull<MlDsa44Signature>>,
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    context: Slice,
    message: Slice,
    scratch: Scratch,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    let mut working = admit_verify_scratch(scratch)?;
    // SAFETY: the caller lends `context` readable for the call.
    let context_bytes = unsafe { admission::input(context) }?;
    // SAFETY: the caller lends `message` readable for the call.
    let message_bytes = unsafe { admission::input(message) }?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [
            Extent::pointee(Some(signature)),
            Extent::pointee(Some(public_key)),
            context.extent(),
            message.extent(),
        ],
    )?;
    if context_bytes.len() > ml44::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa44PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa44Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if ml44::verify(pk, context_bytes, message_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

/// [`bt_crypto_mldsa44_verify_mu`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa44_verify_mu`].
unsafe fn verify_mu(
    signature: Option<NonNull<MlDsa44Signature>>,
    public_key: Option<NonNull<MlDsa44PublicKey>>,
    mu: Option<NonNull<MlDsa44Mu>>,
    scratch: Scratch,
) -> Result<(), Status> {
    let signature = admission::admitted(signature)?;
    let public_key = admission::admitted(public_key)?;
    let mu = admission::admitted(mu)?;
    let mut working = admit_verify_scratch(scratch)?;
    let _: Separated = admission::separate(
        [scratch.extent()],
        [
            Extent::pointee(Some(signature)),
            Extent::pointee(Some(public_key)),
            Extent::pointee(Some(mu)),
        ],
    )?;
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa44PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `mu` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa44Mu { bytes: mu_bytes } = unsafe { mu.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa44Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if ml44::verify_mu(pk, mu_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

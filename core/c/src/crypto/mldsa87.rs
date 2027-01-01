//! The FIPS 204 ML-DSA-87 verification exports and the mirrors of the header's ML-DSA-87 carriers.
//!
//! Link-isolated from every classical, ML-DSA-44, ML-DSA-65, SLH-DSA, P-384, and Falcon export.

use core::ptr::NonNull;

use bittensor_crypto::mldsa::ContextError;
use bittensor_crypto::mldsa::ml87::{self, VerifyScratch};

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{Scratch, Slice};
use crate::status::Status;

/// Bytes of scratch for ML-DSA-87 verification (`9,216`).
pub const VERIFY_SCRATCH_BYTES: usize = size_of::<VerifyScratch>();

/// Alignment of scratch for ML-DSA-87 verification (`4`).
pub const VERIFY_SCRATCH_ALIGNMENT: usize = align_of::<VerifyScratch>();

/// An encoded 2,592-byte ML-DSA-87 public key (`BtMlDsa87PublicKey`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa87PublicKey {
    /// The FIPS 204 encoding `rho || t1`.
    pub bytes: [u8; ml87::PUBLIC_KEY_BYTES],
}

/// An encoded 4,627-byte ML-DSA-87 signature (`BtMlDsa87Signature`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa87Signature {
    /// The FIPS 204 encoding `c_tilde || z || h`.
    pub bytes: [u8; ml87::SIGNATURE_BYTES],
}

/// A 64-byte ML-DSA-87 public-key digest `tr` (`BtMlDsa87Tr`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa87Tr {
    /// `SHAKE256(pk, 64)`.
    pub bytes: [u8; ml87::TR_BYTES],
}

/// A 64-byte ML-DSA-87 message representative `mu` (`BtMlDsa87Mu`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct MlDsa87Mu {
    /// `SHAKE256(tr || [0x00, |ctx|] || ctx || message, 64)`.
    pub bytes: [u8; ml87::MU_BYTES],
}

const _: () = assert!(
    size_of::<MlDsa87PublicKey>() == ml87::PUBLIC_KEY_BYTES
        && size_of::<MlDsa87Signature>() == ml87::SIGNATURE_BYTES
        && size_of::<MlDsa87Tr>() == ml87::TR_BYTES
        && size_of::<MlDsa87Mu>() == ml87::MU_BYTES
        && align_of::<MlDsa87PublicKey>() == 1
        && align_of::<MlDsa87Signature>() == 1
        && align_of::<MlDsa87Tr>() == 1
        && align_of::<MlDsa87Mu>() == 1,
    "ML-DSA-87 carriers are exact-size byte arrays with alignment 1",
);

/// Returns the ML-DSA-87 verification scratch size in bytes (`9,216`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-size getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa87_verify_scratch_len() -> usize {
    VERIFY_SCRATCH_BYTES
}

/// Returns the ML-DSA-87 verification scratch alignment in bytes (`4`).
#[unsafe(no_mangle)]
// plainstyle-allow(export-shape): C ABI constant-alignment getter declared in include/bittensor.h returns usize
pub const extern "C" fn bt_crypto_mldsa87_verify_scratch_align() -> usize {
    VERIFY_SCRATCH_ALIGNMENT
}

/// Computes `tr = SHAKE256(public_key, 64)` into `output_tr`.
///
/// # Safety
///
/// `public_key`, when not null, is readable; `output_tr`, when not null, is writable.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa87_compute_tr(
    public_key: Option<NonNull<MlDsa87PublicKey>>,
    output_tr: Option<NonNull<MlDsa87Tr>>,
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
pub unsafe extern "C" fn bt_crypto_mldsa87_compute_mu(
    tr: Option<NonNull<MlDsa87Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa87Mu>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { compute_mu(tr, context, message, output_mu) })
}

/// Verifies a pure-mode ML-DSA-87 `*signature` over `context` and `message` under `*public_key`
/// with Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `signature` and `public_key`, when not null, are readable; `context` and `message` lend
/// readable bytes; `scratch` describes writable working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa87_verify(
    signature: Option<NonNull<MlDsa87Signature>>,
    public_key: Option<NonNull<MlDsa87PublicKey>>,
    context: Slice,
    message: Slice,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify(signature, public_key, context, message, scratch) })
}

/// Verifies an ML-DSA-87 `*signature` over a precomputed `*mu` under `*public_key` with
/// Subtensor consensus bounded rejection sampling.
///
/// # Safety
///
/// `signature`, `public_key`, and `mu`, when not null, are readable; `scratch` describes writable
/// working memory.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bt_crypto_mldsa87_verify_mu(
    signature: Option<NonNull<MlDsa87Signature>>,
    public_key: Option<NonNull<MlDsa87PublicKey>>,
    mu: Option<NonNull<MlDsa87Mu>>,
    scratch: Scratch,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { verify_mu(signature, public_key, mu, scratch) })
}

/// Admits an ML-DSA-87 verification scratch buffer.
fn admit_verify_scratch(scratch: Scratch) -> Result<NonNull<VerifyScratch>, Status> {
    let bytes = scratch.admit::<VERIFY_SCRATCH_BYTES>(VERIFY_SCRATCH_ALIGNMENT)?;
    Ok(bytes.cast())
}

/// [`bt_crypto_mldsa87_compute_tr`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa87_compute_tr`].
unsafe fn compute_tr(
    public_key: Option<NonNull<MlDsa87PublicKey>>,
    output_tr: Option<NonNull<MlDsa87Tr>>,
) -> Result<(), Status> {
    let public_key = admission::admitted(public_key)?;
    let output_tr = admission::admitted(output_tr)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_tr))],
        [Extent::pointee(Some(public_key))],
    )?;
    // SAFETY: `public_key` is admitted and separated from `output_tr`; alignment is 1.
    let MlDsa87PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    let mut digest = [0_u8; ml87::TR_BYTES];
    ml87::compute_tr(pk, &mut digest);
    // SAFETY: `output_tr` is admitted and separated from `public_key`.
    unsafe { admission::put(output_tr, MlDsa87Tr { bytes: digest }) };
    Ok(())
}

/// [`bt_crypto_mldsa87_compute_mu`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa87_compute_mu`].
unsafe fn compute_mu(
    tr: Option<NonNull<MlDsa87Tr>>,
    context: Slice,
    message: Slice,
    output_mu: Option<NonNull<MlDsa87Mu>>,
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
    let MlDsa87Tr { bytes: tr_bytes } = unsafe { tr.as_ref() };
    let mut digest = [0_u8; ml87::MU_BYTES];
    ml87::compute_mu(tr_bytes, context_bytes, message_bytes, &mut digest)
        .map_err(|ContextError::TooLong| Status::InvalidArgument)?;
    // SAFETY: `output_mu` is admitted and separated from every input.
    unsafe { admission::put(output_mu, MlDsa87Mu { bytes: digest }) };
    Ok(())
}

/// [`bt_crypto_mldsa87_verify`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa87_verify`].
unsafe fn verify(
    signature: Option<NonNull<MlDsa87Signature>>,
    public_key: Option<NonNull<MlDsa87PublicKey>>,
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
    if context_bytes.len() > ml87::MAX_CONTEXT_BYTES {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `public_key` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa87PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa87Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if ml87::verify(pk, context_bytes, message_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

/// [`bt_crypto_mldsa87_verify_mu`] with `?`.
///
/// # Safety
///
/// As [`bt_crypto_mldsa87_verify_mu`].
unsafe fn verify_mu(
    signature: Option<NonNull<MlDsa87Signature>>,
    public_key: Option<NonNull<MlDsa87PublicKey>>,
    mu: Option<NonNull<MlDsa87Mu>>,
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
    let MlDsa87PublicKey { bytes: pk } = unsafe { public_key.as_ref() };
    // SAFETY: `mu` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa87Mu { bytes: mu_bytes } = unsafe { mu.as_ref() };
    // SAFETY: `signature` is admitted and separated from `scratch`; alignment is 1.
    let MlDsa87Signature { bytes: sig } = unsafe { signature.as_ref() };
    // SAFETY: `working` is admitted at `VerifyScratch`'s alignment and separated; zeroing
    // initializes caller scratch before forming `&mut`.
    unsafe { working.as_ptr().write_bytes(0, 1) };
    // SAFETY: `working` is now initialized and exclusively lent.
    let working = unsafe { working.as_mut() };
    if ml87::verify_mu(pk, mu_bytes, sig, working) {
        Ok(())
    } else {
        Err(Status::CryptoVerificationFailed)
    }
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::boxed::Box;
    use alloc::vec;
    use core::mem;

    use super::*;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn mldsa87_getters_tr_mu_and_admission_rejections_work() {
        assert_eq!(bt_crypto_mldsa87_verify_scratch_len(), 9_216);
        assert_eq!(bt_crypto_mldsa87_verify_scratch_align(), 4);

        let pk = Box::new(MlDsa87PublicKey { bytes: [0x11; ml87::PUBLIC_KEY_BYTES] });
        let mut tr_uninit = mem::MaybeUninit::<MlDsa87Tr>::uninit();
        // SAFETY: distinct buffers with alignment 1.
        let status = unsafe {
            bt_crypto_mldsa87_compute_tr(
                Some(NonNull::from(&*pk)),
                NonNull::new(tr_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(status, Status::Ok);
        // SAFETY: initialized by `bt_crypto_mldsa87_compute_tr`.
        let tr = unsafe { tr_uninit.assume_init() };

        let mut mu_uninit = mem::MaybeUninit::<MlDsa87Mu>::uninit();
        // SAFETY: distinct buffers with alignment 1.
        let mu_status = unsafe {
            bt_crypto_mldsa87_compute_mu(
                Some(NonNull::from(&tr)),
                lent(b"bittensor/consensus/grandpa/v1"),
                lent(b"payload"),
                NonNull::new(mu_uninit.as_mut_ptr()),
            )
        };
        assert_eq!(mu_status, Status::Ok);
        // SAFETY: initialized by `bt_crypto_mldsa87_compute_mu`.
        let mu = unsafe { mu_uninit.assume_init() };

        let sig = Box::new(MlDsa87Signature { bytes: [0; ml87::SIGNATURE_BYTES] });
        let mut scratch = vec![mem::MaybeUninit::<u32>::uninit(); VERIFY_SCRATCH_BYTES / 4];
        // SAFETY: all buffers are disjoint and scratch is properly aligned.
        let verify_status = unsafe {
            bt_crypto_mldsa87_verify_mu(
                Some(NonNull::from(&*sig)),
                Some(NonNull::from(&*pk)),
                Some(NonNull::from(&mu)),
                Scratch { ptr: scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES },
            )
        };
        assert_eq!(verify_status, Status::CryptoVerificationFailed);

        // SAFETY: short scratch is rejected before any access.
        let short = unsafe {
            bt_crypto_mldsa87_verify(
                Some(NonNull::from(&*sig)),
                Some(NonNull::from(&*pk)),
                lent(b""),
                lent(b""),
                Scratch { ptr: scratch.as_mut_ptr().cast(), len: VERIFY_SCRATCH_BYTES - 1 },
            )
        };
        assert_eq!(short, Status::InsufficientScratch);
    }
}

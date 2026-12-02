//! The RFC 5869 HKDF-SHA-256 and HKDF-SHA-512 one-shot derivation exports.

use crypto::hash::hkdf::{self, HkdfError, HkdfSha256, HkdfSha512};

use crate::admission;
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

/// Derives `output.len` bytes via one-shot RFC 5869 `HKDF-SHA-256(salt, ikm, info)` into `output`.
///
/// # Safety
///
/// `salt`, `ikm`, and `info` describe readable caller memory; `output` describes writable caller
/// memory separated from every input.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_hkdf_sha256_derive(
    salt: Slice,
    ikm: Slice,
    info: Slice,
    output: MutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_sha256(salt, ikm, info, output) })
}

/// Derives `output.len` bytes via one-shot RFC 5869 `HKDF-SHA-512(salt, ikm, info)` into `output`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_hkdf_sha256_derive`].
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_hkdf_sha512_derive(
    salt: Slice,
    ikm: Slice,
    info: Slice,
    output: MutSlice,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { derive_sha512(salt, ikm, info, output) })
}

/// [`bittensor_metal_crypto_hkdf_sha256_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_hkdf_sha256_derive`].
unsafe fn derive_sha256(
    salt: Slice,
    ikm: Slice,
    info: Slice,
    output: MutSlice,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe { derive(salt, ikm, info, output, hkdf::SHA256_MAX_OUTPUT_BYTES, HkdfSha256::derive) }
}

/// [`bittensor_metal_crypto_hkdf_sha512_derive`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_hkdf_sha512_derive`].
unsafe fn derive_sha512(
    salt: Slice,
    ikm: Slice,
    info: Slice,
    output: MutSlice,
) -> Result<(), Status> {
    // SAFETY: the caller's guarantees pass on unchanged.
    unsafe { derive(salt, ikm, info, output, hkdf::SHA512_MAX_OUTPUT_BYTES, HkdfSha512::derive) }
}

/// Core one-shot HKDF derivation callback.
type HkdfDerive = fn(&[u8], &[u8], &[u8], &mut [u8]) -> Result<(), HkdfError>;

/// Shared admission, separation, and zero-init helper for one-shot HKDF derivation.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_hkdf_sha256_derive`].
unsafe fn derive(
    salt: Slice,
    ikm: Slice,
    info: Slice,
    output: MutSlice,
    max_output: usize,
    run: HkdfDerive,
) -> Result<(), Status> {
    let separated =
        admission::separate([output.extent()], [salt.extent(), ikm.extent(), info.extent()])?;
    // SAFETY: the caller lends `salt` readable for the call.
    let salt_bytes = unsafe { admission::input(salt) }?;
    // SAFETY: the caller lends `ikm` readable for the call.
    let ikm_bytes = unsafe { admission::input(ikm) }?;
    // SAFETY: the caller lends `info` readable for the call.
    let info_bytes = unsafe { admission::input(info) }?;
    if output.len > max_output {
        return Err(Status::InvalidArgument);
    }
    // SAFETY: `output` is separated from every input and within `max_output`; zero-initializing
    // makes uninitialized caller storage valid before forming `&mut [u8]`.
    let target = unsafe { admission::output_zeroed(output, output.len, separated) }?;
    run(salt_bytes, ikm_bytes, info_bytes, target)
        .map_err(|HkdfError::OutputTooLong| Status::InvalidArgument)
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::vec;
    use core::{mem, ptr, slice};

    use super::*;

    const MARKER: u8 = 0xA5;

    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    fn lent_mut(bytes: &mut [u8]) -> MutSlice {
        MutSlice { ptr: bytes.as_mut_ptr(), len: bytes.len() }
    }

    #[test]
    fn hkdf_sha256_and_sha512_match_crate_and_reject_invalid_bounds() {
        let salt = b"salt";
        let ikm = b"ikm-material";
        let info = b"context";

        let mut out256 = [MARKER; 42];
        let mut expected256 = [0_u8; 42];
        assert_eq!(HkdfSha256::derive(salt, ikm, info, &mut expected256), Ok(()));
        // SAFETY: inputs and output are distinct live buffers.
        let status256 = unsafe {
            bittensor_metal_crypto_hkdf_sha256_derive(
                lent(salt),
                lent(ikm),
                lent(info),
                lent_mut(&mut out256),
            )
        };
        assert_eq!((status256, out256), (Status::Ok, expected256));

        let mut out512 = [MARKER; 64];
        let mut expected512 = [0_u8; 64];
        assert_eq!(HkdfSha512::derive(salt, ikm, info, &mut expected512), Ok(()));
        // SAFETY: inputs and output are distinct live buffers.
        let status512 = unsafe {
            bittensor_metal_crypto_hkdf_sha512_derive(
                lent(salt),
                lent(ikm),
                lent(info),
                lent_mut(&mut out512),
            )
        };
        assert_eq!((status512, out512), (Status::Ok, expected512));

        let mut over = vec![MARKER; hkdf::SHA256_MAX_OUTPUT_BYTES + 1];
        // SAFETY: length overflow is rejected before writing `over`.
        let status_over = unsafe {
            bittensor_metal_crypto_hkdf_sha256_derive(
                lent(salt),
                lent(ikm),
                lent(info),
                lent_mut(&mut over),
            )
        };
        assert_eq!(status_over, Status::InvalidArgument);
        assert!(over.iter().all(|&byte| byte == MARKER));

        // SAFETY: overlapping input and output is rejected before any write.
        let status_overlap = unsafe {
            bittensor_metal_crypto_hkdf_sha256_derive(
                lent(&out256),
                lent(ikm),
                lent(info),
                MutSlice { ptr: out256.as_mut_ptr(), len: out256.len() },
            )
        };
        assert_eq!(status_overlap, Status::OverlappingRanges);

        // SAFETY: null non-empty output is rejected before any access.
        let status_null = unsafe {
            bittensor_metal_crypto_hkdf_sha512_derive(
                lent(salt),
                lent(ikm),
                lent(info),
                MutSlice { ptr: ptr::null_mut(), len: 16 },
            )
        };
        assert_eq!(status_null, Status::InvalidArgument);
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn hkdf_exports_accept_uninit_outputs() {
        let mut raw256 = [mem::MaybeUninit::<u8>::uninit(); 32];
        // SAFETY: `raw256` provides 32 writable bytes separated from inputs.
        let status256 = unsafe {
            bittensor_metal_crypto_hkdf_sha256_derive(
                lent(b"salt"),
                lent(b"ikm"),
                lent(b"info"),
                MutSlice { ptr: raw256.as_mut_ptr().cast(), len: raw256.len() },
            )
        };
        assert_eq!(status256, Status::Ok);
        // SAFETY: all 32 bytes were initialized by `hkdf_sha256_derive`.
        let bytes256 = unsafe { slice::from_raw_parts(raw256.as_ptr().cast::<u8>(), raw256.len()) };
        assert_eq!(bytes256.len(), 32);

        let mut raw512 = [mem::MaybeUninit::<u8>::uninit(); 32];
        // SAFETY: `raw512` provides 32 writable bytes separated from inputs.
        let status512 = unsafe {
            bittensor_metal_crypto_hkdf_sha512_derive(
                lent(b"salt"),
                lent(b"ikm"),
                lent(b"info"),
                MutSlice { ptr: raw512.as_mut_ptr().cast(), len: raw512.len() },
            )
        };
        assert_eq!(status512, Status::Ok);
        // SAFETY: all 32 bytes were initialized by `hkdf_sha512_derive`.
        let bytes512 = unsafe { slice::from_raw_parts(raw512.as_ptr().cast::<u8>(), raw512.len()) };
        assert_eq!(bytes512.len(), 32);
    }
}

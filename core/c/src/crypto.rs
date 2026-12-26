//! The crypto exports: hashes, zeroization, constant-time comparison, account identifiers,
//! mnemonics, sr25519, ed25519 and secp256k1 ECDSA.

use core::ptr::{self, NonNull};
use core::sync::atomic::{self, Ordering};

use crypto::hash;

use crate::admission;
use crate::range::{Extent, Separated};
use crate::slice::{MutSlice, Slice};
use crate::status::Status;

pub mod account_ids;
pub mod ecdsa;
pub mod ed25519;
pub mod falcon;
pub mod hkdf;
pub mod mldsa;
pub mod sr25519;
pub mod ss58;
pub mod words;

/// Defines one hash export over a one-shot hash of `crypto::hash`.
macro_rules! hash_exports {
    ($($name:ident, $digest:path, $len:path;)*) => {$(
        /// Writes the digest of `input` to `out`.
        ///
        /// # Safety
        ///
        /// `input` describes readable caller memory; `out`, when not null, is valid for a write of
        /// the digest.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(input: Slice, output: Option<NonNull<[u8; $len]>>) -> Status {
            // SAFETY: the caller's guarantees pass on unchanged.
            unsafe { write_digest(input, output, $digest) }
        }
    )*};
}

hash_exports! {
    bittensor_metal_crypto_blake2_256_hash, hash::blake2_256, hash::BLAKE2_256_BYTES;
    bittensor_metal_crypto_blake2_128_hash, hash::blake2_128, hash::BLAKE2_128_BYTES;
    bittensor_metal_crypto_keccak_256_hash, hash::keccak_256, hash::keccak::DIGEST_256_BYTES;
    bittensor_metal_crypto_sha2_256_hash, hash::sha2_256, hash::sha2::SHA256_DIGEST_BYTES;
    bittensor_metal_crypto_sha3_256_hash, hash::sha3_256, hash::keccak::DIGEST_256_BYTES;
    bittensor_metal_crypto_twox_128_hash, hash::twox_128, hash::TWOX_128_BYTES;
    bittensor_metal_crypto_twox_64_hash, hash::twox_64, hash::TWOX_64_BYTES;
    bittensor_metal_crypto_twox_256_hash, hash::twox_256, hash::TWOX_256_BYTES;
}

/// Overwrites every byte of `value` with zero, in writes the optimizer keeps.
///
/// # Safety
///
/// `value` describes writable caller memory that nothing else reads or writes during the call.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_zeroize(value: MutSlice) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { zeroize_slice(value) })
}

/// [`bittensor_metal_crypto_zeroize`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_zeroize`].
unsafe fn zeroize_slice(value: MutSlice) -> Result<(), Status> {
    let Separated { .. } = admission::separate([value.extent()], [])?;
    // reason: per-byte volatile store + compiler fence matches `u8::zeroize()` so LLVM emits a
    // compact loop with no callee-saved registers on Cortex-M33 while accepting uninitialized
    // caller memory without forming `&mut [u8]`.
    let mut cursor = value.ptr;
    let end = value.ptr.wrapping_add(value.len);
    // Bound: advances `cursor` by 1 byte per iteration for `value.len` bytes.
    while cursor != end {
        // SAFETY: `separate` checked non-null when `len != 0`, `len <= isize::MAX`, and no address
        // wrap; the caller lends `value` exclusively for the call.
        unsafe { ptr::write_volatile(cursor, 0) };
        // reason: compiler barrier prevents dead-store elimination of the volatile wipe without
        // emitting a hardware memory barrier on single-core Cortex-M33.
        atomic::compiler_fence(Ordering::SeqCst);
        cursor = cursor.wrapping_add(1);
    }
    Ok(())
}

/// Writes to `output_equal` whether `left` and `right` hold the same bytes, in time that depends
/// on their lengths only.
///
/// # Safety
///
/// `left` and `right` describe readable caller memory; `output_equal`, when not null, is valid for
/// a write of one byte.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_crypto_timing_safe_equal(
    left: Slice,
    right: Slice,
    output_equal: Option<NonNull<u8>>,
) -> Status {
    // SAFETY: the caller's guarantees pass on unchanged.
    Status::from_result(unsafe { timing_safe_equal(left, right, output_equal) })
}

/// [`bittensor_metal_crypto_timing_safe_equal`] with `?`.
///
/// # Safety
///
/// As [`bittensor_metal_crypto_timing_safe_equal`].
unsafe fn timing_safe_equal(
    left: Slice,
    right: Slice,
    output_equal: Option<NonNull<u8>>,
) -> Result<(), Status> {
    // SAFETY: the caller guarantees `left` is valid for the call.
    let left_bytes = unsafe { admission::input(left) }?;
    // SAFETY: the caller guarantees `right` is valid for the call.
    let right_bytes = unsafe { admission::input(right) }?;
    let output_equal = admission::admitted(output_equal)?;
    let _: Separated = admission::separate(
        [Extent::pointee(Some(output_equal))],
        [left.extent(), right.extent()],
    )?;
    let equal = u8::from(timing::eql_bytes(left_bytes, right_bytes));
    // SAFETY: the pointer is admitted, separated from both inputs, and the caller guarantees it
    // is valid for a write.
    unsafe { output_equal.write_unaligned(equal) };
    Ok(())
}

/// Writes the digest of `input` with `digest`; `out` is written only on success.
///
/// # Safety
///
/// `input` describes readable caller memory; `out`, when not null, is valid for a write of `N`
/// bytes.
unsafe fn write_digest<const N: usize>(
    input_bytes: Slice,
    output: Option<NonNull<[u8; N]>>,
    digest: fn(&[u8], &mut [u8; N]),
) -> Status {
    if let Err(status) = admission::separate([Extent::pointee(output)], [input_bytes.extent()]) {
        return status;
    }
    let mut output = match admission::admitted(output) {
        Ok(output) => output,
        Err(status) => return status,
    };
    // SAFETY: the caller guarantees `input_bytes` is valid for the call.
    let bytes = match unsafe { admission::input(input_bytes) } {
        Ok(bytes) => bytes,
        Err(status) => return status,
    };
    // SAFETY: the pointer is admitted and not null, `[u8; N]` needs no alignment, the caller
    // guarantees it is valid for a write, it overlaps no byte of `input_bytes`, and `digest` is
    // infallible; zeroing initializes caller storage before forming `&mut`.
    unsafe { output.as_ptr().write_bytes(0, 1) };
    // SAFETY: the buffer is now initialized and exclusively lent.
    let output = unsafe { output.as_mut() };
    digest(bytes, output);
    Status::Ok
}

#[cfg(test)]
mod tests {
    extern crate alloc;

    use alloc::format;
    use core::{mem, slice};

    use super::*;
    use crate::crypto::ecdsa::{self, EcdsaPrivateKey, EcdsaSignature, H256};
    use crate::crypto::ed25519::{self, Ed25519PublicKey, Ed25519Seed};
    use crate::crypto::sr25519::{self, Sr25519Keypair, Sr25519MiniSecret, Sr25519SigningEntropy};

    /// The byte a test fills its buffers with, to see which bytes an export writes.
    const MARKER: u8 = 0xA5;

    /// The slice that lends `bytes`.
    fn lent(bytes: &[u8]) -> Slice {
        Slice { ptr: bytes.as_ptr(), len: bytes.len() }
    }

    #[test]
    fn zeroize_wipes_the_exact_range() {
        // SAFETY: an empty slice addresses no memory.
        let empty =
            unsafe { bittensor_metal_crypto_zeroize(MutSlice { ptr: ptr::null_mut(), len: 0 }) };
        assert_eq!(empty, Status::Ok);
        // SAFETY: a null pointer with a length is rejected before any access.
        let missing =
            unsafe { bittensor_metal_crypto_zeroize(MutSlice { ptr: ptr::null_mut(), len: 1 }) };
        assert_eq!(missing, Status::InvalidArgument);
        let mut frame = [MARKER; 18];
        let [_, middle @ .., _] = &mut frame;
        // SAFETY: `middle` is 16 bytes of `frame`, exclusively borrowed for the call.
        let status_1 = unsafe {
            bittensor_metal_crypto_zeroize(MutSlice { ptr: middle.as_mut_ptr(), len: middle.len() })
        };
        assert_eq!(status_1, Status::Ok);
        let [first, wiped @ .., last] = frame;
        assert_eq!((first, last), (MARKER, MARKER));
        assert_eq!(wiped, [0; 16]);
    }

    #[test]
    fn hashes_reject_invalid_ranges_before_writes() {
        let mut bytes32 = [MARKER; 32];
        let input32 = lent(&bytes32);
        let out32 = NonNull::from(&mut bytes32);
        for export in [
            bittensor_metal_crypto_blake2_256_hash,
            bittensor_metal_crypto_keccak_256_hash,
            bittensor_metal_crypto_sha2_256_hash,
            bittensor_metal_crypto_sha3_256_hash,
            bittensor_metal_crypto_twox_256_hash,
        ] {
            // SAFETY: both arguments address `bytes32`; the overlap is rejected before any write.
            assert_eq!(unsafe { export(input32, Some(out32)) }, Status::OverlappingRanges);
        }
        assert_eq!(bytes32, [MARKER; 32]);

        let mut bytes16 = [MARKER; 16];
        let input16 = lent(&bytes16);
        let out16 = NonNull::from(&mut bytes16);
        for export in [bittensor_metal_crypto_blake2_128_hash, bittensor_metal_crypto_twox_128_hash]
        {
            // SAFETY: both arguments address `bytes16`; the overlap is rejected before any write.
            assert_eq!(unsafe { export(input16, Some(out16)) }, Status::OverlappingRanges);
        }
        assert_eq!(bytes16, [MARKER; 16]);

        let mut bytes8 = [MARKER; 8];
        let input8 = lent(&bytes8);
        let out8 = NonNull::from(&mut bytes8);
        // SAFETY: both arguments address `bytes8`; the overlap is rejected before any write.
        let status_2 = unsafe { bittensor_metal_crypto_twox_64_hash(input8, Some(out8)) };
        assert_eq!(status_2, Status::OverlappingRanges);
        assert_eq!(bytes8, [MARKER; 8]);

        let mut output = [MARKER; 32];
        let missing = Slice { ptr: ptr::null(), len: 1 };
        // SAFETY: the null input is rejected before any access; `output` is valid for a write.
        let status_3 = unsafe {
            bittensor_metal_crypto_blake2_256_hash(missing, Some(NonNull::from(&mut output)))
        };
        assert_eq!(status_3, Status::InvalidArgument);
        assert_eq!(output, [MARKER; 32]);
    }

    #[test]
    fn hashes_write_the_digest_of_the_crate() {
        let message = b"abc";
        let mut output = [MARKER; 32];
        // SAFETY: `message` is readable and `output` is valid for a write; they are distinct.
        let status_4 = unsafe {
            bittensor_metal_crypto_sha2_256_hash(lent(message), Some(NonNull::from(&mut output)))
        };
        assert_eq!(status_4, Status::Ok);
        let mut expected = [0; 32];
        hash::sha2_256(message, &mut expected);
        assert_eq!(output, expected);
        // SAFETY: a null output is rejected before any write.
        let status_5 = unsafe { bittensor_metal_crypto_sha2_256_hash(lent(message), None) };
        assert_eq!(status_5, Status::InvalidArgument);
    }

    #[test]
    fn timing_safe_equal_compares_and_rejects_overlap() {
        let left = *b"secret";
        let right = *b"secreT";
        let mut equal = MARKER;
        // SAFETY: both inputs are readable and `equal` is valid for a write; all are distinct.
        let status_6 = unsafe {
            bittensor_metal_crypto_timing_safe_equal(
                lent(&left),
                lent(&left),
                Some(NonNull::from(&mut equal)),
            )
        };
        assert_eq!((status_6, equal), (Status::Ok, 1));
        // SAFETY: as above.
        let status_7 = unsafe {
            bittensor_metal_crypto_timing_safe_equal(
                lent(&left),
                lent(&right),
                Some(NonNull::from(&mut equal)),
            )
        };
        assert_eq!((status_7, equal), (Status::Ok, 0));
        // SAFETY: as above.
        let status_8 = unsafe {
            bittensor_metal_crypto_timing_safe_equal(
                lent(&left),
                lent(b"secre"),
                Some(NonNull::from(&mut equal)),
            )
        };
        assert_eq!((status_8, equal), (Status::Ok, 0));
        let mut frame = [MARKER; 4];
        let output = NonNull::from(&mut frame).cast::<u8>();
        let whole = Slice { ptr: output.as_ptr().cast_const(), len: 4 };
        // SAFETY: the output lies inside `whole`; the overlap is rejected before any write.
        let status_9 =
            unsafe { bittensor_metal_crypto_timing_safe_equal(whole, lent(&left), Some(output)) };
        assert_eq!(status_9, Status::OverlappingRanges);
        assert_eq!(frame, [MARKER; 4]);
        // SAFETY: a null output is rejected before any write.
        let status_10 =
            unsafe { bittensor_metal_crypto_timing_safe_equal(lent(&left), lent(&right), None) };
        assert_eq!(status_10, Status::InvalidArgument);
    }

    #[test]
    fn secret_carriers_redact_debug_output() {
        let ed = Ed25519Seed { bytes: [0x11; 32] };
        let mini = Sr25519MiniSecret { bytes: [0x22; 32] };
        let keypair = Sr25519Keypair { bytes: [0x33; 96] };
        let entropy = Sr25519SigningEntropy { bytes: [0x44; 32] };
        let ecdsa = EcdsaPrivateKey { bytes: [0x55; 32] };
        assert_eq!(format!("{ed:?}"), "Ed25519Seed(<redacted>)");
        assert_eq!(format!("{mini:?}"), "Sr25519MiniSecret(<redacted>)");
        assert_eq!(format!("{keypair:?}"), "Sr25519Keypair(<redacted>)");
        assert_eq!(format!("{entropy:?}"), "Sr25519SigningEntropy(<redacted>)");
        assert_eq!(format!("{ecdsa:?}"), "EcdsaPrivateKey(<redacted>)");
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn crypto_exports_accept_uninit_outputs() {
        let mut digest = mem::MaybeUninit::<[u8; 32]>::uninit();
        // SAFETY: `digest` provides 32 writable bytes separated from the input.
        let hash_status = unsafe {
            bittensor_metal_crypto_blake2_256_hash(
                lent(b"metal"),
                NonNull::new(digest.as_mut_ptr()),
            )
        };
        assert_eq!(hash_status, Status::Ok);
        // SAFETY: initialized by the hash export.
        let _ = unsafe { digest.assume_init() };

        let seed = Ed25519Seed { bytes: [0x01; 32] };
        let mut ed_pub = mem::MaybeUninit::<Ed25519PublicKey>::uninit();
        // SAFETY: `ed_pub` is writable and separated from `seed`.
        let ed_status = unsafe {
            ed25519::bittensor_metal_crypto_ed25519_public_key_derive(
                Some(NonNull::from(&seed)),
                NonNull::new(ed_pub.as_mut_ptr()),
            )
        };
        assert_eq!(ed_status, Status::Ok);
        // SAFETY: initialized by the derive export.
        let _ = unsafe { ed_pub.assume_init() };

        let mini = Sr25519MiniSecret { bytes: [0x02; 32] };
        let mut sr_keypair = mem::MaybeUninit::<Sr25519Keypair>::uninit();
        // SAFETY: `sr_keypair` is writable and separated from `mini`.
        let sr_status = unsafe {
            sr25519::bittensor_metal_crypto_sr25519_keypair_from_mini_secret(
                Some(NonNull::from(&mini)),
                NonNull::new(sr_keypair.as_mut_ptr()),
            )
        };
        assert_eq!(sr_status, Status::Ok);
        // SAFETY: initialized by the derive export.
        let _ = unsafe { sr_keypair.assume_init() };

        let mut ecdsa_key = EcdsaPrivateKey { bytes: [0; 32] };
        ecdsa_key.bytes[31] = 1;
        let hash = H256 { bytes: [0x11; 32] };
        let mut ecdsa_sig = mem::MaybeUninit::<EcdsaSignature>::uninit();
        // SAFETY: `ecdsa_sig` is writable and separated from `ecdsa_key` and `hash`.
        let ecdsa_status = unsafe {
            ecdsa::bittensor_metal_crypto_ecdsa_sign(
                Some(NonNull::from(&ecdsa_key)),
                Some(NonNull::from(&hash)),
                NonNull::new(ecdsa_sig.as_mut_ptr()),
            )
        };
        assert_eq!(ecdsa_status, Status::Ok);
        // SAFETY: initialized by the sign export.
        let _ = unsafe { ecdsa_sig.assume_init() };
    }

    #[test]
    #[expect(clippy::disallowed_types, reason = "tests uninitialized C caller buffers under Miri")]
    fn crypto_variable_exports_accept_uninit_outputs() {
        let account = account_ids::AccountId32 { bytes: [0x03; 32] };
        let mut ss58 = [mem::MaybeUninit::<u8>::uninit(); 64];
        let mut written = 0_usize;
        // SAFETY: `ss58` holds 64 writable bytes separated from `account`.
        let ss58_status = unsafe {
            ss58::bittensor_metal_crypto_ss58_encode(
                Some(NonNull::from(&account)),
                42,
                MutSlice { ptr: ss58.as_mut_ptr().cast(), len: ss58.len() },
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(ss58_status, Status::Ok);
        assert!(written > 0);
        // SAFETY: `written` bytes were initialized by `ss58_encode`.
        let ss58_bytes = unsafe { slice::from_raw_parts(ss58.as_ptr().cast::<u8>(), written) };
        assert_ne!(ss58_bytes, &[]);

        let entropy = [0_u8; 16];
        let mut mnemonic = [mem::MaybeUninit::<u8>::uninit(); 256];
        // SAFETY: `mnemonic` holds 256 writable bytes separated from `entropy`.
        let mnemonic_status = unsafe {
            words::bittensor_metal_crypto_mnemonic_from_entropy(
                lent(&entropy),
                MutSlice { ptr: mnemonic.as_mut_ptr().cast(), len: mnemonic.len() },
                Some(NonNull::from(&mut written)),
            )
        };
        assert_eq!(mnemonic_status, Status::Ok);
        assert!(written > 0);
        // SAFETY: `written` bytes were initialized by `mnemonic_from_entropy`.
        let mnemonic_bytes =
            unsafe { slice::from_raw_parts(mnemonic.as_ptr().cast::<u8>(), written) };
        assert_ne!(mnemonic_bytes, &[]);

        let mut uninit_secret = [mem::MaybeUninit::<u8>::uninit(); 17];
        // SAFETY: `uninit_secret` holds 17 writable bytes lent exclusively for the call.
        let wipe_status = unsafe {
            bittensor_metal_crypto_zeroize(MutSlice {
                ptr: uninit_secret.as_mut_ptr().cast(),
                len: uninit_secret.len(),
            })
        };
        assert_eq!(wipe_status, Status::Ok);
        // SAFETY: `bittensor_metal_crypto_zeroize` wrote zero to all 17 bytes.
        let wiped = unsafe { slice::from_raw_parts(uninit_secret.as_ptr().cast::<u8>(), 17) };
        assert_eq!(wiped, &[0_u8; 17]);
    }
}

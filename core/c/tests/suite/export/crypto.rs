//! The null and overlap cases of the exports in `c::crypto`.

use c::crypto;
use c::status::Status;

use crate::support::{self, Case};

mod account_ids;
mod ecdsa;
mod ed25519;
mod sr25519;
mod ss58;
mod words;

#[test]
fn crypto_blake2_128_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_blake2_128_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_blake2_128_hash",
            crypto::bittensor_metal_crypto_blake2_128_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_blake2_256_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_blake2_256_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_blake2_256_hash",
            crypto::bittensor_metal_crypto_blake2_256_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_keccak_256_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_keccak_256_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_keccak_256_hash",
            crypto::bittensor_metal_crypto_keccak_256_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_sha2_256_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_sha2_256_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_sha2_256_hash",
            crypto::bittensor_metal_crypto_sha2_256_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_sha3_256_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_sha3_256_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_sha3_256_hash",
            crypto::bittensor_metal_crypto_sha3_256_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_timing_safe_equal_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_timing_safe_equal` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_timing_safe_equal",
            crypto::bittensor_metal_crypto_timing_safe_equal,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_twox_128_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_twox_128_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_twox_128_hash",
            crypto::bittensor_metal_crypto_twox_128_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_twox_256_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_twox_256_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_twox_256_hash",
            crypto::bittensor_metal_crypto_twox_256_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_twox_64_hash_cases() {
    // SAFETY: `crypto::bittensor_metal_crypto_twox_64_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_twox_64_hash",
            crypto::bittensor_metal_crypto_twox_64_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_zeroize_returns_invalid_argument_for_a_null_bytes() {
    // SAFETY: `bittensor_metal_crypto_zeroize` touches caller memory only through its arguments, as
    // every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_) -> _>(
            crypto::bittensor_metal_crypto_zeroize,
            &[0],
            Case::Null(0),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

//! The null and overlap cases of the exports in `c::crypto::sr25519`.

use c::crypto::sr25519::{self, Sr25519Keypair};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

#[test]
fn crypto_junction_chain_code_derive_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_junction_chain_code_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_junction_chain_code_derive",
            sr25519::bittensor_metal_crypto_junction_chain_code_derive,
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
fn crypto_sr25519_hard_derive_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_hard_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_sr25519_hard_derive",
            sr25519::bittensor_metal_crypto_sr25519_hard_derive,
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
fn crypto_sr25519_keypair_from_mini_secret_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_keypair_from_mini_secret` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_sr25519_keypair_from_mini_secret",
            sr25519::bittensor_metal_crypto_sr25519_keypair_from_mini_secret,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

/// Calls `bittensor_metal_crypto_sr25519_keypair_from_uri` in `case` on a valid frame: the
/// development phrase's root seed with the path `//Alice`.
fn valid_crypto_sr25519_keypair_from_uri(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(&fixture::alice_uri());
    frame.outputs::<Sr25519Keypair>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            sr25519::bittensor_metal_crypto_sr25519_keypair_from_uri(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn crypto_sr25519_keypair_from_uri_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_sr25519_keypair_from_uri(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_sr25519_keypair_from_uri` in `case`.
fn crypto_sr25519_keypair_from_uri(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_sr25519_keypair_from_uri` touches caller memory only through
    // its arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            sr25519::bittensor_metal_crypto_sr25519_keypair_from_uri,
            &[1],
            case,
        )
    }
}

#[test]
fn valid_crypto_sr25519_keypair_from_uri_cases() {
    support::assert_untouched(
        "valid_crypto_sr25519_keypair_from_uri",
        valid_crypto_sr25519_keypair_from_uri,
        &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
    );
}

#[test]
fn crypto_sr25519_keypair_from_uri_returns_overlapping_ranges_when_out_keypair_overlaps_uri() {
    assert_eq!(
        crypto_sr25519_keypair_from_uri(Case::Overlap { moved: 1, onto: 0 }),
        support::untouched(Status::OverlappingRanges)
    );
}

/// Calls `bittensor_metal_crypto_sr25519_path_derive` in `case` on a valid frame: a keypair and
/// the path `//Alice`.
fn valid_crypto_sr25519_path_derive(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(fixture::sr25519_keypair());
    frame.input(fixture::ALICE_PATH);
    frame.outputs::<Sr25519Keypair>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            sr25519::bittensor_metal_crypto_sr25519_path_derive(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn crypto_sr25519_path_derive_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_sr25519_path_derive(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_sr25519_path_derive` in `case`.
fn crypto_sr25519_path_derive(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_sr25519_path_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _) -> _>(
            sr25519::bittensor_metal_crypto_sr25519_path_derive,
            &[2],
            case,
        )
    }
}

#[test]
fn valid_crypto_sr25519_path_derive_cases() {
    support::assert_untouched(
        "valid_crypto_sr25519_path_derive",
        valid_crypto_sr25519_path_derive,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
        ],
    );
}

#[test]
fn crypto_sr25519_path_derive_cases() {
    support::assert_untouched(
        "crypto_sr25519_path_derive",
        crypto_sr25519_path_derive,
        &[
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn crypto_sr25519_public_key_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_public_key` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_sr25519_public_key",
            sr25519::bittensor_metal_crypto_sr25519_public_key,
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
fn crypto_sr25519_sign_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_sign` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "crypto_sr25519_sign",
            sr25519::bittensor_metal_crypto_sr25519_sign,
            &[3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_sr25519_soft_derive_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_soft_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_sr25519_soft_derive",
            sr25519::bittensor_metal_crypto_sr25519_soft_derive,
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
fn crypto_sr25519_verify_cases() {
    // SAFETY: `sr25519::bittensor_metal_crypto_sr25519_verify` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_sr25519_verify",
            sr25519::bittensor_metal_crypto_sr25519_verify,
            &[],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
            ],
        );
    }
}

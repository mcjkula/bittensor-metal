//! The null and overlap cases of the exports in `c::crypto::ed25519`.

use c::crypto::ed25519::{self, Ed25519Seed};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

#[test]
fn crypto_ed25519_hard_derive_cases() {
    // SAFETY: `ed25519::bittensor_metal_crypto_ed25519_hard_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_ed25519_hard_derive",
            ed25519::bittensor_metal_crypto_ed25519_hard_derive,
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

/// Calls `bittensor_metal_crypto_ed25519_path_derive` in `case` on a valid frame: a seed and the
/// path `//Alice`.
fn valid_crypto_ed25519_path_derive(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(fixture::ed25519_seed());
    frame.input(fixture::ALICE_PATH);
    frame.outputs::<Ed25519Seed>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            ed25519::bittensor_metal_crypto_ed25519_path_derive(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn crypto_ed25519_path_derive_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_ed25519_path_derive(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_ed25519_path_derive` in `case`.
fn crypto_ed25519_path_derive(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_ed25519_path_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _) -> _>(
            ed25519::bittensor_metal_crypto_ed25519_path_derive,
            &[2],
            case,
        )
    }
}

#[test]
fn valid_crypto_ed25519_path_derive_cases() {
    support::assert_untouched(
        "valid_crypto_ed25519_path_derive",
        valid_crypto_ed25519_path_derive,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
        ],
    );
}

#[test]
fn crypto_ed25519_path_derive_cases() {
    support::assert_untouched(
        "crypto_ed25519_path_derive",
        crypto_ed25519_path_derive,
        &[
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn crypto_ed25519_public_key_derive_cases() {
    // SAFETY: `ed25519::bittensor_metal_crypto_ed25519_public_key_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "crypto_ed25519_public_key_derive",
            ed25519::bittensor_metal_crypto_ed25519_public_key_derive,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

/// Calls `bittensor_metal_crypto_ed25519_seed_from_uri` in `case` on a valid frame: the
/// development phrase's root seed with the path `//Alice`.
fn valid_crypto_ed25519_seed_from_uri(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(&fixture::alice_uri());
    frame.outputs::<Ed25519Seed>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            ed25519::bittensor_metal_crypto_ed25519_seed_from_uri(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn crypto_ed25519_seed_from_uri_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_ed25519_seed_from_uri(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_ed25519_seed_from_uri` in `case`.
fn crypto_ed25519_seed_from_uri(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_ed25519_seed_from_uri` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            ed25519::bittensor_metal_crypto_ed25519_seed_from_uri,
            &[1],
            case,
        )
    }
}

#[test]
fn valid_crypto_ed25519_seed_from_uri_cases() {
    support::assert_untouched(
        "valid_crypto_ed25519_seed_from_uri",
        valid_crypto_ed25519_seed_from_uri,
        &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
    );
}

#[test]
fn crypto_ed25519_seed_from_uri_returns_overlapping_ranges_when_out_seed_overlaps_uri() {
    assert_eq!(
        crypto_ed25519_seed_from_uri(Case::Overlap { moved: 1, onto: 0 }),
        support::untouched(Status::OverlappingRanges)
    );
}

#[test]
fn crypto_ed25519_sign_cases() {
    // SAFETY: `ed25519::bittensor_metal_crypto_ed25519_sign` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_ed25519_sign",
            ed25519::bittensor_metal_crypto_ed25519_sign,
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
fn crypto_ed25519_verify_cases() {
    // SAFETY: `ed25519::bittensor_metal_crypto_ed25519_verify` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_ed25519_verify",
            ed25519::bittensor_metal_crypto_ed25519_verify,
            &[],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
            ],
        );
    }
}

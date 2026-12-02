//! The null and overlap cases of the exports in `c::runtime::signers`.

use core::ptr::NonNull;

use c::crypto::ecdsa::EcdsaPrivateKey;
use c::crypto::sr25519::Sr25519SigningEntropy;
use c::runtime::{RuntimeTransaction, signers};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_runtime_extrinsic_ecdsa_sign` in `case` on a valid frame: the pinned
/// metadata, the transaction of the proof vector and a key.
fn valid_runtime_extrinsic_ecdsa_sign(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(EcdsaPrivateKey { bytes: [0x42; 32] });
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            signers::bittensor_metal_runtime_extrinsic_ecdsa_sign(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn runtime_extrinsic_ecdsa_sign_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_extrinsic_ecdsa_sign(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_extrinsic_ecdsa_sign_cases() {
    support::assert_untouched(
        "valid_runtime_extrinsic_ecdsa_sign",
        valid_runtime_extrinsic_ecdsa_sign,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_runtime_extrinsic_ed25519_sign` in `case` on a valid frame: the pinned
/// metadata, the transaction of the proof vector and a seed.
fn valid_runtime_extrinsic_ed25519_sign(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(fixture::ed25519_seed());
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            signers::bittensor_metal_runtime_extrinsic_ed25519_sign(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn runtime_extrinsic_ed25519_sign_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_extrinsic_ed25519_sign(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_extrinsic_ed25519_sign_cases() {
    support::assert_untouched(
        "valid_runtime_extrinsic_ed25519_sign",
        valid_runtime_extrinsic_ed25519_sign,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_runtime_extrinsic_sr25519_sign` in `case` on a valid frame: the pinned
/// metadata, the transaction of the proof vector, a keypair and entropy.
fn valid_runtime_extrinsic_sr25519_sign(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(fixture::sr25519_keypair());
    frame.value(Sr25519SigningEntropy { bytes: [0x24; 32] });
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        let transaction = RuntimeTransaction {
            call: arguments.get(1),
            extension: arguments.get(2),
            implicit: arguments.get(3),
        };
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            signers::bittensor_metal_runtime_extrinsic_sr25519_sign(
                arguments.get(0),
                Some(NonNull::from(&transaction)),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
                arguments.get(7),
            )
        }
    })
}

#[test]
fn runtime_extrinsic_sr25519_sign_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_extrinsic_sr25519_sign(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_extrinsic_sr25519_sign_cases() {
    support::assert_untouched(
        "valid_runtime_extrinsic_sr25519_sign",
        valid_runtime_extrinsic_sr25519_sign,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Null(7), Status::InvalidArgument),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 6 }, Status::OverlappingRanges),
        ],
    );
}

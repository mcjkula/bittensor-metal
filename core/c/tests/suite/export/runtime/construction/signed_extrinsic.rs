//! The null and overlap cases of the exports in `c::runtime::construction::signed_extrinsic`.

use core::ptr::NonNull;

use c::crypto::account_ids::AccountId32;
use c::crypto::ecdsa::EcdsaSignature;
use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::runtime::{RuntimeTransaction, construction};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_runtime_signed_extrinsic_ecdsa_encode` in `case` on a valid frame: the
/// pinned metadata, the transaction of the proof vector, a signer and a signature.
fn valid_runtime_signed_extrinsic_ecdsa_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(AccountId32 { bytes: [0x24; 32] });
    frame.value(EcdsaSignature { bytes: [0x5A; 65] });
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
            construction::bittensor_metal_runtime_signed_extrinsic_ecdsa_encode(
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
fn runtime_signed_extrinsic_ecdsa_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_signed_extrinsic_ecdsa_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_signed_extrinsic_ecdsa_encode_cases() {
    support::assert_untouched(
        "valid_runtime_signed_extrinsic_ecdsa_encode",
        valid_runtime_signed_extrinsic_ecdsa_encode,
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

/// Calls `bittensor_metal_runtime_signed_extrinsic_ed25519_encode` in `case` on a valid frame: the
/// pinned metadata, the transaction of the proof vector, a signer and a signature.
fn valid_runtime_signed_extrinsic_ed25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(AccountId32 { bytes: [0x24; 32] });
    frame.value(Ed25519Signature { bytes: [0x5A; 64] });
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
            construction::bittensor_metal_runtime_signed_extrinsic_ed25519_encode(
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
fn runtime_signed_extrinsic_ed25519_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_signed_extrinsic_ed25519_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_signed_extrinsic_ed25519_encode_cases() {
    support::assert_untouched(
        "valid_runtime_signed_extrinsic_ed25519_encode",
        valid_runtime_signed_extrinsic_ed25519_encode,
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

/// Calls `bittensor_metal_runtime_signed_extrinsic_sr25519_encode` in `case` on a valid frame: the
/// pinned metadata, the transaction of the proof vector, a signer and a signature.
fn valid_runtime_signed_extrinsic_sr25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.value(AccountId32 { bytes: [0x24; 32] });
    frame.value(Sr25519Signature { bytes: [0x5A; 64] });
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
            construction::bittensor_metal_runtime_signed_extrinsic_sr25519_encode(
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
fn runtime_signed_extrinsic_sr25519_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_signed_extrinsic_sr25519_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_signed_extrinsic_sr25519_encode_cases() {
    support::assert_untouched(
        "valid_runtime_signed_extrinsic_sr25519_encode",
        valid_runtime_signed_extrinsic_sr25519_encode,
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

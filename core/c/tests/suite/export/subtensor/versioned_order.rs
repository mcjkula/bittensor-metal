//! The null and overlap cases of the exports in `c::subtensor::versioned_order`.

use core::ptr::NonNull;

use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::status::Status;
use c::subtensor::versioned_order::{self, VersionedOrder};

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod value_cursor;

/// Calls `bittensor_metal_subtensor_versioned_order_init` in `case` on a valid frame: the proof
/// value of the first order of the vectors, its signer and its readable form.
fn valid_subtensor_versioned_order_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let signer = fixture::order_value(&mut frame);
    frame.value(signer);
    frame.scalar();
    frame.output(versioned_order::VERSIONED_ORDER_BYTES);
    frame.outputs::<Option<NonNull<VersionedOrder>>>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_init(
                arguments.get(0),
                arguments.get(1),
                fixture::READABLE,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn subtensor_versioned_order_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_subtensor_versioned_order_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_subtensor_versioned_order_init_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_init",
        valid_subtensor_versioned_order_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 3 }, Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 4 }, Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode` in `case` on a
/// valid frame: the first order of the vectors and a signature.
fn valid_subtensor_versioned_order_multisignature_ed25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::order_to_consume(&mut frame);
    frame.value(Ed25519Signature { bytes: [0x5A; 64] });
    frame.outputs::<[u8; 65]>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { versioned_order::bittensor_metal_subtensor_versioned_order_multisignature_ed25519_encode(arguments.get(0), arguments.get(1), arguments.get(2)) }
    })
}

#[test]
fn subtensor_versioned_order_multisignature_ed25519_encode_returns_crypto_malformed_on_a_valid_frame()
 {
    assert_eq!(
        valid_subtensor_versioned_order_multisignature_ed25519_encode(Case::Present).status(),
        Status::CryptoMalformed
    );
}

#[test]
fn valid_subtensor_versioned_order_multisignature_ed25519_encode_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_multisignature_ed25519_encode",
        valid_subtensor_versioned_order_multisignature_ed25519_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode` in `case` on a
/// valid frame: the first order of the vectors and a signature.
fn valid_subtensor_versioned_order_multisignature_sr25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::order_to_consume(&mut frame);
    frame.value(Sr25519Signature { bytes: [0x5A; 64] });
    frame.outputs::<[u8; 65]>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { versioned_order::bittensor_metal_subtensor_versioned_order_multisignature_sr25519_encode(arguments.get(0), arguments.get(1), arguments.get(2)) }
    })
}

#[test]
fn subtensor_versioned_order_multisignature_sr25519_encode_returns_crypto_malformed_on_a_valid_frame()
 {
    assert_eq!(
        valid_subtensor_versioned_order_multisignature_sr25519_encode(Case::Present).status(),
        Status::CryptoMalformed
    );
}

#[test]
fn valid_subtensor_versioned_order_multisignature_sr25519_encode_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_multisignature_sr25519_encode",
        valid_subtensor_versioned_order_multisignature_sr25519_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_signing_form` in `case` on a valid frame: the
/// first order of the vectors.
fn valid_subtensor_versioned_order_signing_form(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::order(&mut frame);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_signing_form(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn subtensor_versioned_order_signing_form_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_subtensor_versioned_order_signing_form(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_subtensor_versioned_order_signing_form_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_signing_form",
        valid_subtensor_versioned_order_signing_form,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_signing_message_encode` in `case` on a valid
/// frame: the first order of the vectors.
fn valid_subtensor_versioned_order_signing_message_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::order(&mut frame);
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_signing_message_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn subtensor_versioned_order_signing_message_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_subtensor_versioned_order_signing_message_encode(Case::Present).status(),
        Status::Ok
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_signing_message_encode` in `case`.
fn subtensor_versioned_order_signing_message_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_subtensor_versioned_order_signing_message_encode` touches caller
    // memory only through its arguments, as every export does, within a region of the frame, and
    // the case names its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _) -> _>(
            versioned_order::bittensor_metal_subtensor_versioned_order_signing_message_encode,
            &[1, 2],
            case,
        )
    }
}

#[test]
fn valid_subtensor_versioned_order_signing_message_encode_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_signing_message_encode",
        valid_subtensor_versioned_order_signing_message_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn subtensor_versioned_order_signing_message_encode_cases() {
    support::assert_untouched(
        "subtensor_versioned_order_signing_message_encode",
        subtensor_versioned_order_signing_message_encode,
        &[
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_signing_payload_encode` in `case` on a valid
/// frame: the first order of the vectors.
fn valid_subtensor_versioned_order_signing_payload_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::order(&mut frame);
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            versioned_order::bittensor_metal_subtensor_versioned_order_signing_payload_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn subtensor_versioned_order_signing_payload_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_subtensor_versioned_order_signing_payload_encode(Case::Present).status(),
        Status::Ok
    );
}

/// Calls `bittensor_metal_subtensor_versioned_order_signing_payload_encode` in `case`.
fn subtensor_versioned_order_signing_payload_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_subtensor_versioned_order_signing_payload_encode` touches caller
    // memory only through its arguments, as every export does, within a region of the frame, and
    // the case names its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _) -> _>(
            versioned_order::bittensor_metal_subtensor_versioned_order_signing_payload_encode,
            &[1, 2],
            case,
        )
    }
}

#[test]
fn valid_subtensor_versioned_order_signing_payload_encode_cases() {
    support::assert_untouched(
        "valid_subtensor_versioned_order_signing_payload_encode",
        valid_subtensor_versioned_order_signing_payload_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn subtensor_versioned_order_signing_payload_encode_cases() {
    support::assert_untouched(
        "subtensor_versioned_order_signing_payload_encode",
        subtensor_versioned_order_signing_payload_encode,
        &[
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

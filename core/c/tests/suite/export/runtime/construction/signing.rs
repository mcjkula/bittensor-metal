//! The null and overlap cases of the exports in `c::runtime::construction::signing`.

use c::runtime::construction;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

#[test]
fn runtime_signing_message_encode_cases() {
    // SAFETY: `construction::bittensor_metal_runtime_signing_message_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "runtime_signing_message_encode",
            construction::bittensor_metal_runtime_signing_message_encode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

/// Calls `bittensor_metal_runtime_signing_payload_encode` in `case` on a valid frame: the pinned
/// metadata and the transaction of the proof vector.
fn valid_runtime_signing_payload_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            construction::bittensor_metal_runtime_signing_payload_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn runtime_signing_payload_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_signing_payload_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_signing_payload_encode_cases() {
    support::assert_untouched(
        "valid_runtime_signing_payload_encode",
        valid_runtime_signing_payload_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_runtime_transaction_signing_message_encode` in `case` on a valid frame:
/// the pinned metadata and the transaction of the proof vector.
fn valid_runtime_transaction_signing_message_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            construction::bittensor_metal_runtime_transaction_signing_message_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn runtime_transaction_signing_message_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_runtime_transaction_signing_message_encode(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_runtime_transaction_signing_message_encode_cases() {
    support::assert_untouched(
        "valid_runtime_transaction_signing_message_encode",
        valid_runtime_transaction_signing_message_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

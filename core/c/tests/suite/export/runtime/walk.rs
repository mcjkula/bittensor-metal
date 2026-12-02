//! The null and overlap cases of the exports in `c::runtime::walk`.

use c::runtime::walk::{self, ExtrinsicCursor, ExtrinsicPart};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_runtime_extrinsic_cursor_init` in `case` on a valid frame: the pinned
/// metadata and the bare extrinsic of the proof vector's call.
fn valid_runtime_extrinsic_cursor_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let [call, _, _] = fixture::transaction();
    let extrinsic = fixture::bare_extrinsic(&mut frame, &call);
    fixture::metadata(&mut frame);
    frame.input(&extrinsic);
    frame.outputs::<ExtrinsicCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            walk::bittensor_metal_runtime_extrinsic_cursor_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn runtime_extrinsic_cursor_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_extrinsic_cursor_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_extrinsic_cursor_init_cases() {
    support::assert_untouched(
        "valid_runtime_extrinsic_cursor_init",
        valid_runtime_extrinsic_cursor_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_runtime_extrinsic_cursor_next` in `case` on a valid frame: a cursor over
/// the bare extrinsic of the proof vector's call.
fn valid_runtime_extrinsic_cursor_next(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let [call, _, _] = fixture::transaction();
    let extrinsic = fixture::bare_extrinsic(&mut frame, &call);
    let metadata = fixture::metadata_handle(&mut frame);
    let encoded = frame.hold(&extrinsic);
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the metadata and the extrinsic, and the cursor is its region.
        unsafe { walk::bittensor_metal_runtime_extrinsic_cursor_init(metadata, encoded, cursor) }
    });
    frame.outputs::<ExtrinsicPart>(1);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            walk::bittensor_metal_runtime_extrinsic_cursor_next(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn runtime_extrinsic_cursor_next_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_extrinsic_cursor_next(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_extrinsic_cursor_next_cases() {
    support::assert_untouched(
        "valid_runtime_extrinsic_cursor_next",
        valid_runtime_extrinsic_cursor_next,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_runtime_proof_extrinsic_cursor_init` in `case` on a valid frame: the
/// proof transaction of the transaction vector and the bare extrinsic of its call.
fn valid_runtime_proof_extrinsic_cursor_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let [_, call, _, _] = fixture::transaction_values();
    let extrinsic = fixture::bare_extrinsic(&mut frame, &call);
    fixture::proof_transaction(&mut frame);
    frame.input(&extrinsic);
    frame.outputs::<ExtrinsicCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            walk::bittensor_metal_runtime_proof_extrinsic_cursor_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn runtime_proof_extrinsic_cursor_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_proof_extrinsic_cursor_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_proof_extrinsic_cursor_init_cases() {
    support::assert_untouched(
        "valid_runtime_proof_extrinsic_cursor_init",
        valid_runtime_proof_extrinsic_cursor_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

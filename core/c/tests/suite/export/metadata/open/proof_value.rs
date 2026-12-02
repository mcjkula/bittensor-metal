//! The null and overlap cases of the proof value exports in `c::metadata::open`.

use core::ptr::NonNull;

use c::metadata::handle::ProofValueCursor;
use c::metadata::open;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_metadata_proof_value_digest` in `case` on a valid frame: the proof value
/// of the vector's call.
fn valid_metadata_proof_value_digest(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<[u8; 32]>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_proof_value_digest(arguments.get(0), arguments.get(1))
        }
    })
}

#[test]
fn metadata_proof_value_digest_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_digest(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_digest_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_digest",
        valid_metadata_proof_value_digest,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_init` in `case` on a valid frame: the proof of the
/// vector's call and a workspace of the size it takes.
fn valid_metadata_proof_value_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let workspace = fixture::value_workspace();
    for value in fixture::call_proof() {
        frame.input(&value);
    }
    frame.output(workspace);
    frame.outputs::<usize>(1);
    frame.outputs::<Option<NonNull<ProofValueCursor>>>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_proof_value_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn metadata_proof_value_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_init(Case::Present).status(), Status::Ok);
}

#[test]
fn metadata_proof_value_init_cases() {
    // SAFETY: `open::bittensor_metal_metadata_proof_value_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "metadata_proof_value_init",
            open::bittensor_metal_metadata_proof_value_init,
            &[2, 3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn metadata_proof_value_init_returns_invalid_argument_for_a_null_out_value() {
    assert_eq!(
        valid_metadata_proof_value_init(Case::Null(4)),
        support::untouched(Status::InvalidArgument)
    );
}

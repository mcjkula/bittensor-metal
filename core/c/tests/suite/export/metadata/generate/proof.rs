//! The null and overlap cases of the exports in `c::metadata::generate::proof`.

use core::ptr::NonNull;

use c::metadata::generate::{self, MetadataProofInput};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Bytes of the output for a proof.
const PROOF_BYTES: usize = 8192;

/// Calls `bittensor_metal_metadata_proof_encode` in `case` on a valid frame: the pinned metadata,
/// the transaction of the proof vector, its token and the scratch the proof takes.
fn valid_metadata_proof_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let scratch = fixture::proof_scratch();
    fixture::metadata(&mut frame);
    for value in fixture::transaction() {
        frame.input(&value);
    }
    frame.scalar();
    frame.input(fixture::TOKEN_SYMBOL);
    frame.output(scratch);
    frame.outputs::<usize>(1);
    frame.output(PROOF_BYTES);
    frame.outputs::<usize>(1);
    frame.outputs::<[u8; 32]>(1);
    frame.observe(case, |arguments| {
        let proof_input = MetadataProofInput {
            call: arguments.get(1),
            extension: arguments.get(2),
            implicit: arguments.get(3),
            decimals: fixture::DECIMALS,
            token_symbol: arguments.get(5),
        };
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            generate::bittensor_metal_metadata_proof_encode(
                arguments.get(0),
                Some(NonNull::from(&proof_input)),
                arguments.get(6),
                arguments.get(7),
                arguments.get(8),
                arguments.get(9),
                arguments.get(10),
            )
        }
    })
}

#[test]
fn metadata_proof_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_encode_cases() {
    support::assert_untouched(
        "valid_metadata_proof_encode",
        valid_metadata_proof_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Null(7), Status::InvalidArgument),
            (Case::Null(8), Status::InvalidArgument),
            (Case::Null(9), Status::InvalidArgument),
            (Case::Null(10), Status::InvalidArgument),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 10 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 10 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 10 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 10 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 10, onto: 9 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_encode_scratch_size` in `case` on a valid frame: the
/// pinned metadata.
fn valid_metadata_proof_encode_scratch_size(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            generate::bittensor_metal_metadata_proof_encode_scratch_size(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_encode_scratch_size_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_encode_scratch_size(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_encode_scratch_size_cases() {
    support::assert_untouched(
        "valid_metadata_proof_encode_scratch_size",
        valid_metadata_proof_encode_scratch_size,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

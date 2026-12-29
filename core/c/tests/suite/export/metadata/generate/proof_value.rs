//! The null and overlap cases of the exports in `bittensor_c::metadata::generate::proof_value`.

use core::ptr::NonNull;

use bittensor_c::metadata::generate::{self, MetadataProofTypeInput};
use bittensor_c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Bytes of the output for a proof.
const PROOF_BYTES: usize = 8192;

/// Calls `bt_metadata_proof_value_encode` in `case` on a valid frame: the pinned
/// metadata, the vector's call as a value of the call type, its token and the scratch the proof
/// takes.
fn valid_metadata_proof_value_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let scratch = fixture::proof_scratch();
    let [_, call] = fixture::call_proof();
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.input(&call);
    frame.scalar();
    frame.input(fixture::TOKEN_SYMBOL);
    frame.output(scratch);
    frame.outputs::<usize>(1);
    frame.output(PROOF_BYTES);
    frame.outputs::<usize>(1);
    frame.outputs::<[u8; 32]>(1);
    frame.observe(case, |arguments| {
        let proof_input = MetadataProofTypeInput {
            root_type_id: fixture::CALL_TYPE,
            encoded_value: arguments.get(2),
            decimals: fixture::DECIMALS,
            token_symbol: arguments.get(4),
        };
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            generate::bt_metadata_proof_value_encode(
                arguments.get(0),
                Some(NonNull::from(&proof_input)),
                arguments.get(5),
                arguments.get(6),
                arguments.get(7),
                arguments.get(8),
                arguments.get(9),
            )
        }
    })
}

#[test]
fn metadata_proof_value_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_encode_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_encode",
        valid_metadata_proof_value_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Null(7), Status::InvalidArgument),
            (Case::Null(8), Status::InvalidArgument),
            (Case::Null(9), Status::InvalidArgument),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 8 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 8, onto: 9 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 9, onto: 8 }, Status::OverlappingRanges),
        ],
    );
}

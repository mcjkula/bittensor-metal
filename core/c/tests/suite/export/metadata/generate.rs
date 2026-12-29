//! The null and overlap cases of the exports in `bittensor_c::metadata::generate`.

use bittensor_c::metadata::generate;
use bittensor_c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod proof;
mod proof_value;

/// Calls `bt_metadata_hash` in `case` on a valid frame: the pinned metadata, the token
/// of the vectors and the scratch the digest takes.
fn valid_metadata_hash(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let scratch = fixture::proof_scratch();
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.input(fixture::TOKEN_SYMBOL);
    frame.output(scratch);
    frame.outputs::<[u8; 32]>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            generate::bt_metadata_hash(
                arguments.get(0),
                fixture::DECIMALS,
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn metadata_hash_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_hash(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_hash_cases() {
    support::assert_untouched(
        "valid_metadata_hash",
        valid_metadata_hash,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
        ],
    );
}

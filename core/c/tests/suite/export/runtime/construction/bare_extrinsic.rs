//! The null and overlap cases of the exports in `bittensor_c::runtime::construction::bare_extrinsic`.

use bittensor_c::runtime::construction;
use bittensor_c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bt_runtime_bare_extrinsic_encode` in `case` on a valid frame: the pinned
/// metadata and the proof vector's call.
fn valid_runtime_bare_extrinsic_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let [call, _, _] = fixture::transaction();
    frame.input(&call);
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            construction::bt_runtime_bare_extrinsic_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn runtime_bare_extrinsic_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_runtime_bare_extrinsic_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_runtime_bare_extrinsic_encode_cases() {
    support::assert_untouched(
        "valid_runtime_bare_extrinsic_encode",
        valid_runtime_bare_extrinsic_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

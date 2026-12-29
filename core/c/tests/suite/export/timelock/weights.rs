//! The null and overlap cases of the exports in `bittensor_c::timelock::weights`.

use bittensor_c::status::Status;
use bittensor_c::timelock::weights;

use crate::support::{self, Case};

#[test]
fn timelock_weights_payload_decode_cases() {
    // SAFETY: `weights::bt_timelock_weights_payload_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "timelock_weights_payload_decode",
            weights::bt_timelock_weights_payload_decode,
            &[1, 2, 3, 4, 5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Null(6), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 6 }, Status::OverlappingRanges),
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
}

#[test]
fn timelock_weights_payload_encode_cases() {
    // SAFETY: `weights::bt_timelock_weights_payload_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            "timelock_weights_payload_encode",
            weights::bt_timelock_weights_payload_encode,
            &[4, 5],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            ],
        );
    }
}

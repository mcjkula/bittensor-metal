//! The null and overlap cases of the exports in `c::rpc::request::author`.

use c::rpc::request;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn rpc_author_submit_and_watch_extrinsic_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_author_submit_and_watch_extrinsic_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_author_submit_and_watch_extrinsic_request_encode",
            request::bittensor_metal_rpc_author_submit_and_watch_extrinsic_request_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_author_submit_extrinsic_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_author_submit_extrinsic_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_author_submit_extrinsic_request_encode",
            request::bittensor_metal_rpc_author_submit_extrinsic_request_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_author_unwatch_extrinsic_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_author_unwatch_extrinsic_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_author_unwatch_extrinsic_request_encode",
            request::bittensor_metal_rpc_author_unwatch_extrinsic_request_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

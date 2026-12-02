//! The null and overlap cases of the exports in `c::rpc::response`.

use c::rpc::response;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn rpc_error_result_decode_cases() {
    // SAFETY: `response::bittensor_metal_rpc_error_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_error_result_decode",
            response::bittensor_metal_rpc_error_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_notification_decode_cases() {
    // SAFETY: `response::bittensor_metal_rpc_notification_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_notification_decode",
            response::bittensor_metal_rpc_notification_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_response_decode_cases() {
    // SAFETY: `response::bittensor_metal_rpc_response_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_response_decode",
            response::bittensor_metal_rpc_response_decode,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

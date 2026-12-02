//! The null and overlap cases of the exports in `c::rpc::request::system`.

use c::rpc::request;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_rpc_system_account_next_index_request_encode` in `case` on a valid frame:
/// Alice's address.
fn valid_rpc_system_account_next_index_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(fixture::ALICE_ADDRESS);
    frame.scalar();
    frame.output(512);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_system_account_next_index_request_encode(
                arguments.get(0),
                1,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn rpc_system_account_next_index_request_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_system_account_next_index_request_encode(Case::Present).status(),
        Status::Ok
    );
}

/// Calls `bittensor_metal_rpc_system_account_next_index_request_encode` in `case`.
fn rpc_system_account_next_index_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_system_account_next_index_request_encode` touches caller memory
    // only through its arguments, as every export does, within a region of the frame, and the case
    // names its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _) -> _>(
            request::bittensor_metal_rpc_system_account_next_index_request_encode,
            &[2, 3],
            case,
        )
    }
}

#[test]
fn valid_rpc_system_account_next_index_request_encode_cases() {
    support::assert_untouched(
        "valid_rpc_system_account_next_index_request_encode",
        valid_rpc_system_account_next_index_request_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
        ],
    );
}

#[test]
fn rpc_system_account_next_index_request_encode_cases() {
    support::assert_untouched(
        "rpc_system_account_next_index_request_encode",
        rpc_system_account_next_index_request_encode,
        &[
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn rpc_system_properties_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_system_properties_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_system_properties_request_encode",
            request::bittensor_metal_rpc_system_properties_request_encode,
            &[1, 2],
            &[
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

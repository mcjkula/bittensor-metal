//! The null and overlap cases of the exports in `c::rpc::request::metadata`.

use c::crypto::ecdsa::H256;
use c::rpc::request;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_rpc_metadata_at_version_request_encode` in `case` on a valid frame:
/// version 16 at a block hash, with an output that holds the request at the latest block.
fn valid_rpc_metadata_at_version_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.scalar();
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(106);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_metadata_at_version_request_encode(
                16,
                arguments.get(1),
                1,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn rpc_metadata_at_version_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_metadata_at_version_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_metadata_at_version_request_encode` in `case`.
fn rpc_metadata_at_version_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_metadata_at_version_request_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            request::bittensor_metal_rpc_metadata_at_version_request_encode,
            &[3, 4],
            case,
        )
    }
}

#[test]
fn rpc_metadata_at_version_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_metadata_at_version_request_encode(Case::Null(1)), valid::written(Status::Ok, vec![(3, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_call","params":["Metadata_metadata_at_version","0x10000000",null]}"#)), (4, vec![106, 0, 0, 0, 0, 0, 0, 0])]));
}

#[test]
fn rpc_metadata_at_version_request_encode_cases() {
    support::assert_untouched(
        "rpc_metadata_at_version_request_encode",
        rpc_metadata_at_version_request_encode,
        &[
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
        ],
    );
}

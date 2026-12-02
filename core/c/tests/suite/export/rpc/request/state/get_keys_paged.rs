//! The null and overlap cases of `bittensor_metal_rpc_state_get_keys_paged_request_encode`.

use c::crypto::ecdsa::H256;
use c::rpc::request;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_rpc_state_get_keys_paged_request_encode` in `case` on a valid frame: a
/// prefix, a start key and a block hash, with an output that holds the request without one of them.
fn valid_rpc_state_get_keys_paged_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(&[0x26, 0xAA]);
    frame.scalar();
    let start_key = frame.hold(&[0x26, 0xAA, 1]);
    frame.value(start_key);
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(150);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_get_keys_paged_request_encode(
                arguments.get(0),
                4,
                arguments.get(2),
                arguments.get(3),
                1,
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn rpc_state_get_keys_paged_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_state_get_keys_paged_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

#[test]
fn rpc_state_get_keys_paged_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_state_get_keys_paged_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "rpc_state_get_keys_paged_request_encode",
            request::bittensor_metal_rpc_state_get_keys_paged_request_encode,
            &[5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Null(6), Status::InvalidArgument),
                (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_get_keys_paged_request_encode_returns_ok_for_a_null_start_key() {
    assert_eq!(valid_rpc_state_get_keys_paged_request_encode(Case::Null(2)), valid::written(Status::Ok, vec![(5, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_getKeysPaged","params":["0x26aa",4,null,"0x1111111111111111111111111111111111111111111111111111111111111111"]}"#)), (6, vec![150, 0, 0, 0, 0, 0, 0, 0])]));
}

#[test]
fn rpc_state_get_keys_paged_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(
        valid_rpc_state_get_keys_paged_request_encode(Case::Null(3)),
        valid::written(
            Status::Ok,
            vec![
                (
                    5,
                    vec![
                        123, 34, 106, 115, 111, 110, 114, 112, 99, 34, 58, 34, 50, 46, 48, 34, 44,
                        34, 105, 100, 34, 58, 49, 44, 34, 109, 101, 116, 104, 111, 100, 34, 58, 34,
                        115, 116, 97, 116, 101, 95, 103, 101, 116, 75, 101, 121, 115, 80, 97, 103,
                        101, 100, 34, 44, 34, 112, 97, 114, 97, 109, 115, 34, 58, 91, 34, 48, 120,
                        50, 54, 97, 97, 34, 44, 52, 44, 34, 48, 120, 50, 54, 97, 97, 48, 49, 34,
                        44, 110, 117, 108, 108, 93, 125, 165, 165, 165, 165, 165, 165, 165, 165,
                        165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165,
                        165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165,
                        165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165, 165,
                        165, 165, 165, 165, 165
                    ]
                ),
                (6, vec![92, 0, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

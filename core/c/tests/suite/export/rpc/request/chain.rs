//! The null and overlap cases of the exports in `c::rpc::request::chain`.

use c::crypto::ecdsa::H256;
use c::rpc::request;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_rpc_chain_get_block_hash_request_encode` in `case` on a valid frame: the
/// largest block number, with an output that holds the request for the latest block.
fn valid_rpc_chain_get_block_hash_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(u64::MAX);
    frame.scalar();
    frame.output(70);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_chain_get_block_hash_request_encode(
                arguments.get(0),
                1,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn rpc_chain_get_block_hash_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_chain_get_block_hash_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_chain_get_block_hash_request_encode` in `case`.
fn rpc_chain_get_block_hash_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_chain_get_block_hash_request_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _) -> _>(
            request::bittensor_metal_rpc_chain_get_block_hash_request_encode,
            &[2, 3],
            case,
        )
    }
}

#[test]
fn rpc_chain_get_block_hash_request_encode_returns_ok_for_a_null_block_number() {
    assert_eq!(valid_rpc_chain_get_block_hash_request_encode(Case::Null(0)), valid::written(Status::Ok, vec![(2, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlockHash","params":[null]}"#)), (3, vec![70, 0, 0, 0, 0, 0, 0, 0])]));
}

#[test]
fn rpc_chain_get_block_hash_request_encode_cases() {
    support::assert_untouched(
        "rpc_chain_get_block_hash_request_encode",
        rpc_chain_get_block_hash_request_encode,
        &[
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_rpc_chain_get_block_request_encode` in `case` on a valid frame: a block
/// hash, with an output that holds the request for the latest block.
fn valid_rpc_chain_get_block_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(66);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_chain_get_block_request_encode(
                arguments.get(0),
                1,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn rpc_chain_get_block_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_chain_get_block_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_chain_get_block_request_encode` in `case`.
fn rpc_chain_get_block_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_chain_get_block_request_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _) -> _>(
            request::bittensor_metal_rpc_chain_get_block_request_encode,
            &[2, 3],
            case,
        )
    }
}

#[test]
fn rpc_chain_get_block_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(
        valid_rpc_chain_get_block_request_encode(Case::Null(0)),
        valid::written(
            Status::Ok,
            vec![
                (
                    2,
                    Vec::from(
                        br#"{"jsonrpc":"2.0","id":1,"method":"chain_getBlock","params":[null]}"#
                    )
                ),
                (3, vec![66, 0, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_chain_get_block_request_encode_cases() {
    support::assert_untouched(
        "rpc_chain_get_block_request_encode",
        rpc_chain_get_block_request_encode,
        &[
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn rpc_chain_get_finalized_head_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_chain_get_finalized_head_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_chain_get_finalized_head_request_encode",
            request::bittensor_metal_rpc_chain_get_finalized_head_request_encode,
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

/// Calls `bittensor_metal_rpc_chain_get_header_request_encode` in `case` on a valid frame: a block
/// hash, with an output that holds the request for the latest block.
fn valid_rpc_chain_get_header_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(67);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_chain_get_header_request_encode(
                arguments.get(0),
                1,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn rpc_chain_get_header_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_chain_get_header_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_chain_get_header_request_encode` in `case`.
fn rpc_chain_get_header_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_chain_get_header_request_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _) -> _>(
            request::bittensor_metal_rpc_chain_get_header_request_encode,
            &[2, 3],
            case,
        )
    }
}

#[test]
fn rpc_chain_get_header_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(
        valid_rpc_chain_get_header_request_encode(Case::Null(0)),
        valid::written(
            Status::Ok,
            vec![
                (
                    2,
                    Vec::from(
                        br#"{"jsonrpc":"2.0","id":1,"method":"chain_getHeader","params":[null]}"#
                    )
                ),
                (3, vec![67, 0, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_chain_get_header_request_encode_cases() {
    support::assert_untouched(
        "rpc_chain_get_header_request_encode",
        rpc_chain_get_header_request_encode,
        &[
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn rpc_chain_subscribe_finalized_heads_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_chain_subscribe_finalized_heads_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_chain_subscribe_finalized_heads_request_encode",
            request::bittensor_metal_rpc_chain_subscribe_finalized_heads_request_encode,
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

#[test]
fn rpc_chain_unsubscribe_finalized_heads_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_chain_unsubscribe_finalized_heads_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_chain_unsubscribe_finalized_heads_request_encode",
            request::bittensor_metal_rpc_chain_unsubscribe_finalized_heads_request_encode,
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

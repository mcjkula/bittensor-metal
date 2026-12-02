//! The null and overlap cases of the exports in `c::rpc::request::state`.

use c::crypto::ecdsa::H256;
use c::metadata::query::MetadataRuntimeApiMethod;
use c::rpc::request;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

mod get_keys_paged;

/// Calls `bittensor_metal_rpc_state_call_request_encode` in `case` on a valid frame:
/// `AccountNonceApi.account_nonce` at a block hash, with an output that holds the request at the
/// latest block.
fn valid_rpc_state_call_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let names = MetadataRuntimeApiMethod {
        api_name: frame.hold(b"AccountNonceApi"),
        method_name: frame.hold(b"account_nonce"),
    };
    frame.value(names);
    frame.input(&[1, 2]);
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(103);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_call_request_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                1,
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn rpc_state_call_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(valid_rpc_state_call_request_encode(Case::Present).status(), Status::OutputTooSmall);
}

#[test]
fn rpc_state_call_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_state_call_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            "rpc_state_call_request_encode",
            request::bittensor_metal_rpc_state_call_request_encode,
            &[4, 5],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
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

#[test]
fn rpc_state_call_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_state_call_request_encode(Case::Null(2)), valid::written(Status::Ok, vec![(4, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_call","params":["AccountNonceApi_account_nonce","0x0102",null]}"#)), (5, vec![103, 0, 0, 0, 0, 0, 0, 0])]));
}

/// Calls `bittensor_metal_rpc_state_get_read_proof_request_encode` in `case` on a valid frame: a
/// key at a block hash, with an output that holds the request at the latest block.
fn valid_rpc_state_get_read_proof_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let key = frame.hold(&[0x26, 0xAA]);
    frame.values(&[key]);
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(81);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_get_read_proof_request_encode(
                arguments.get(0),
                arguments.get(1),
                1,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn rpc_state_get_read_proof_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_state_get_read_proof_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

#[test]
fn rpc_state_get_read_proof_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_state_get_read_proof_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_state_get_read_proof_request_encode",
            request::bittensor_metal_rpc_state_get_read_proof_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_get_read_proof_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_state_get_read_proof_request_encode(Case::Null(1)), valid::written(Status::Ok, vec![(3, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_getReadProof","params":[["0x26aa"],null]}"#)), (4, vec![81, 0, 0, 0, 0, 0, 0, 0])]));
}

/// Calls `bittensor_metal_rpc_state_get_runtime_version_request_encode` in `case` on a valid frame:
/// a block hash, with an output that holds the request at the latest block.
fn valid_rpc_state_get_runtime_version_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(75);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_get_runtime_version_request_encode(
                arguments.get(0),
                1,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn rpc_state_get_runtime_version_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_state_get_runtime_version_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_state_get_runtime_version_request_encode` in `case`.
fn rpc_state_get_runtime_version_request_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_state_get_runtime_version_request_encode` touches caller memory
    // only through its arguments, as every export does, within a region of the frame, and the case
    // names its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _) -> _>(
            request::bittensor_metal_rpc_state_get_runtime_version_request_encode,
            &[2, 3],
            case,
        )
    }
}

#[test]
fn rpc_state_get_runtime_version_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_state_get_runtime_version_request_encode(Case::Null(0)), valid::written(Status::Ok, vec![(2, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_getRuntimeVersion","params":[null]}"#)), (3, vec![75, 0, 0, 0, 0, 0, 0, 0])]));
}

#[test]
fn rpc_state_get_runtime_version_request_encode_cases() {
    support::assert_untouched(
        "rpc_state_get_runtime_version_request_encode",
        rpc_state_get_runtime_version_request_encode,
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

/// Calls `bittensor_metal_rpc_state_get_storage_request_encode` in `case` on a valid frame: a key
/// at a block hash, with an output that holds the request at the latest block.
fn valid_rpc_state_get_storage_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(&[0x26, 0xAA]);
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(77);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_get_storage_request_encode(
                arguments.get(0),
                arguments.get(1),
                1,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn rpc_state_get_storage_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_state_get_storage_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

#[test]
fn rpc_state_get_storage_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_state_get_storage_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_state_get_storage_request_encode",
            request::bittensor_metal_rpc_state_get_storage_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_get_storage_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_state_get_storage_request_encode(Case::Null(1)), valid::written(Status::Ok, vec![(3, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_getStorage","params":["0x26aa",null]}"#)), (4, vec![77, 0, 0, 0, 0, 0, 0, 0])]));
}

/// Calls `bittensor_metal_rpc_state_query_storage_at_request_encode` in `case` on a valid frame: a
/// key at a block hash, with an output that holds the request at the latest block.
fn valid_rpc_state_query_storage_at_request_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let key = frame.hold(&[0x26, 0xAA]);
    frame.values(&[key]);
    frame.value(H256 { bytes: [0x11; 32] });
    frame.scalar();
    frame.output(83);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            request::bittensor_metal_rpc_state_query_storage_at_request_encode(
                arguments.get(0),
                arguments.get(1),
                1,
                arguments.get(3),
                arguments.get(4),
            )
        }
    })
}

#[test]
fn rpc_state_query_storage_at_request_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_state_query_storage_at_request_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

#[test]
fn rpc_state_query_storage_at_request_encode_cases() {
    // SAFETY: `request::bittensor_metal_rpc_state_query_storage_at_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_state_query_storage_at_request_encode",
            request::bittensor_metal_rpc_state_query_storage_at_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_query_storage_at_request_encode_returns_ok_for_a_null_at() {
    assert_eq!(valid_rpc_state_query_storage_at_request_encode(Case::Null(1)), valid::written(Status::Ok, vec![(3, Vec::from(br#"{"jsonrpc":"2.0","id":1,"method":"state_queryStorageAt","params":[["0x26aa"],null]}"#)), (4, vec![83, 0, 0, 0, 0, 0, 0, 0])]));
}

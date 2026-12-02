//! The null and overlap cases of the exports in `c::rpc::btauth`.

use core::ptr::NonNull;

use c::rpc::btauth::{self, BtauthRequest};
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

mod headers;

/// The address of the sender.
const SENDER: &[u8] = b"5FA9nQDVg267DEd8m1ZypXLBnvN7SFxYwV7ndqSYGiN9TTpu";

/// The address of the receiver.
const RECEIVER: &[u8] = b"5FHneW46xGXgs5mUiveU4sbTyGBzmstUspZC92UhjJM694ty";

/// The nonce, in nanoseconds.
const NONCE_NS: u64 = 1_752_076_800_000_000_000;

/// Calls `bittensor_metal_rpc_btauth_payload_ed25519_encode` in `case` on a valid frame: a request
/// to `/generate` from `SENDER` to `RECEIVER`, with an output that holds the payload without a
/// receiver.
fn valid_rpc_btauth_payload_ed25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(b"post");
    frame.input(b"/generate?stream=false");
    frame.input(br#"{"prompt": "hello"}"#);
    frame.scalar();
    frame.input(SENDER);
    let receiver = frame.hold(RECEIVER);
    frame.value(receiver);
    frame.output(180);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        let request = BtauthRequest {
            method: arguments.get(0),
            target: arguments.get(1),
            body: arguments.get(2),
            nonce_ns: NONCE_NS,
            sender: arguments.get(4),
            receiver: arguments.get(5),
        };
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            btauth::bittensor_metal_rpc_btauth_payload_ed25519_encode(
                Some(NonNull::from(&request)),
                arguments.get(6),
                arguments.get(7),
            )
        }
    })
}

#[test]
fn rpc_btauth_payload_ed25519_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_btauth_payload_ed25519_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_btauth_payload_ed25519_encode` in `case`.
fn rpc_btauth_payload_ed25519_encode(case: Case) -> Observation {
    valid_rpc_btauth_payload_ed25519_encode(case)
}

#[test]
fn valid_rpc_btauth_payload_ed25519_encode_cases() {
    support::assert_untouched(
        "valid_rpc_btauth_payload_ed25519_encode",
        valid_rpc_btauth_payload_ed25519_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Null(7), Status::InvalidArgument),
        ],
    );
}

#[test]
fn rpc_btauth_payload_ed25519_encode_returns_ok_for_a_null_receiver() {
    assert_eq!(
        valid_rpc_btauth_payload_ed25519_encode(Case::Null(5)),
        valid::written(
            Status::Ok,
            vec![
                (
                    6,
                    vec![
                        98, 116, 97, 117, 116, 104, 47, 49, 10, 101, 100, 50, 53, 53, 49, 57, 10,
                        80, 79, 83, 84, 10, 47, 103, 101, 110, 101, 114, 97, 116, 101, 63, 115,
                        116, 114, 101, 97, 109, 61, 102, 97, 108, 115, 101, 10, 51, 52, 49, 99, 53,
                        55, 52, 52, 56, 101, 53, 51, 49, 51, 49, 48, 102, 98, 98, 101, 56, 51, 102,
                        52, 52, 99, 101, 97, 50, 97, 53, 101, 56, 51, 56, 98, 100, 57, 101, 56, 97,
                        54, 98, 56, 50, 98, 50, 54, 57, 102, 48, 49, 100, 48, 100, 98, 98, 99, 50,
                        51, 99, 51, 99, 99, 10, 49, 55, 53, 50, 48, 55, 54, 56, 48, 48, 48, 48, 48,
                        48, 48, 48, 48, 48, 48, 10, 53, 70, 65, 57, 110, 81, 68, 86, 103, 50, 54,
                        55, 68, 69, 100, 56, 109, 49, 90, 121, 112, 88, 76, 66, 110, 118, 78, 55,
                        83, 70, 120, 89, 119, 86, 55, 110, 100, 113, 83, 89, 71, 105, 78, 57, 84,
                        84, 112, 117, 10, 45
                    ]
                ),
                (7, vec![180, 0, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_btauth_payload_ed25519_encode_cases() {
    support::assert_untouched(
        "rpc_btauth_payload_ed25519_encode",
        rpc_btauth_payload_ed25519_encode,
        &[
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 6 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_rpc_btauth_payload_sr25519_encode` in `case` on a valid frame: a request
/// to `/generate` from `SENDER` to `RECEIVER`, with an output that holds the payload without a
/// receiver.
fn valid_rpc_btauth_payload_sr25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(b"post");
    frame.input(b"/generate?stream=false");
    frame.input(br#"{"prompt": "hello"}"#);
    frame.scalar();
    frame.input(SENDER);
    let receiver = frame.hold(RECEIVER);
    frame.value(receiver);
    frame.output(180);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        let request = BtauthRequest {
            method: arguments.get(0),
            target: arguments.get(1),
            body: arguments.get(2),
            nonce_ns: NONCE_NS,
            sender: arguments.get(4),
            receiver: arguments.get(5),
        };
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            btauth::bittensor_metal_rpc_btauth_payload_sr25519_encode(
                Some(NonNull::from(&request)),
                arguments.get(6),
                arguments.get(7),
            )
        }
    })
}

#[test]
fn rpc_btauth_payload_sr25519_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_btauth_payload_sr25519_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_btauth_payload_sr25519_encode` in `case`.
fn rpc_btauth_payload_sr25519_encode(case: Case) -> Observation {
    valid_rpc_btauth_payload_sr25519_encode(case)
}

#[test]
fn valid_rpc_btauth_payload_sr25519_encode_cases() {
    support::assert_untouched(
        "valid_rpc_btauth_payload_sr25519_encode",
        valid_rpc_btauth_payload_sr25519_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Null(7), Status::InvalidArgument),
        ],
    );
}

#[test]
fn rpc_btauth_payload_sr25519_encode_returns_ok_for_a_null_receiver() {
    assert_eq!(
        valid_rpc_btauth_payload_sr25519_encode(Case::Null(5)),
        valid::written(
            Status::Ok,
            vec![
                (
                    6,
                    vec![
                        98, 116, 97, 117, 116, 104, 47, 49, 10, 115, 114, 50, 53, 53, 49, 57, 10,
                        80, 79, 83, 84, 10, 47, 103, 101, 110, 101, 114, 97, 116, 101, 63, 115,
                        116, 114, 101, 97, 109, 61, 102, 97, 108, 115, 101, 10, 51, 52, 49, 99, 53,
                        55, 52, 52, 56, 101, 53, 51, 49, 51, 49, 48, 102, 98, 98, 101, 56, 51, 102,
                        52, 52, 99, 101, 97, 50, 97, 53, 101, 56, 51, 56, 98, 100, 57, 101, 56, 97,
                        54, 98, 56, 50, 98, 50, 54, 57, 102, 48, 49, 100, 48, 100, 98, 98, 99, 50,
                        51, 99, 51, 99, 99, 10, 49, 55, 53, 50, 48, 55, 54, 56, 48, 48, 48, 48, 48,
                        48, 48, 48, 48, 48, 48, 10, 53, 70, 65, 57, 110, 81, 68, 86, 103, 50, 54,
                        55, 68, 69, 100, 56, 109, 49, 90, 121, 112, 88, 76, 66, 110, 118, 78, 55,
                        83, 70, 120, 89, 119, 86, 55, 110, 100, 113, 83, 89, 71, 105, 78, 57, 84,
                        84, 112, 117, 10, 45
                    ]
                ),
                (7, vec![180, 0, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_btauth_payload_sr25519_encode_cases() {
    support::assert_untouched(
        "rpc_btauth_payload_sr25519_encode",
        rpc_btauth_payload_sr25519_encode,
        &[
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 7 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 7, onto: 6 }, Status::OverlappingRanges),
        ],
    );
}

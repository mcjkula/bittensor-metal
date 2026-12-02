//! The null and overlap cases of the header exports in `c::rpc::btauth`.

use c::crypto::ed25519::Ed25519Signature;
use c::crypto::sr25519::Sr25519Signature;
use c::rpc::btauth;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_rpc_btauth_headers_ed25519_encode` in `case` on a valid frame: a
/// signature from `SENDER` to `RECEIVER`, with an output that holds the headers without a receiver.
fn valid_rpc_btauth_headers_ed25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.scalar();
    frame.input(crate::export::rpc::btauth::SENDER);
    let receiver = frame.hold(crate::export::rpc::btauth::RECEIVER);
    frame.value(receiver);
    frame.value(Ed25519Signature { bytes: [0x5A; 64] });
    frame.output(316);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            btauth::bittensor_metal_rpc_btauth_headers_ed25519_encode(
                crate::export::rpc::btauth::NONCE_NS,
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn rpc_btauth_headers_ed25519_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_btauth_headers_ed25519_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_btauth_headers_ed25519_encode` in `case`.
fn rpc_btauth_headers_ed25519_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_btauth_headers_ed25519_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            btauth::bittensor_metal_rpc_btauth_headers_ed25519_encode,
            &[4, 5],
            case,
        )
    }
}

#[test]
fn valid_rpc_btauth_headers_ed25519_encode_cases() {
    support::assert_untouched(
        "valid_rpc_btauth_headers_ed25519_encode",
        valid_rpc_btauth_headers_ed25519_encode,
        &[
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
        ],
    );
}

#[test]
fn rpc_btauth_headers_ed25519_encode_returns_ok_for_a_null_receiver() {
    assert_eq!(
        valid_rpc_btauth_headers_ed25519_encode(Case::Null(2)),
        valid::written(
            Status::Ok,
            vec![
                (
                    4,
                    vec![
                        88, 45, 66, 105, 116, 116, 101, 110, 115, 111, 114, 45, 86, 101, 114, 115,
                        105, 111, 110, 58, 32, 49, 13, 10, 88, 45, 66, 105, 116, 116, 101, 110,
                        115, 111, 114, 45, 72, 111, 116, 107, 101, 121, 58, 32, 53, 70, 65, 57,
                        110, 81, 68, 86, 103, 50, 54, 55, 68, 69, 100, 56, 109, 49, 90, 121, 112,
                        88, 76, 66, 110, 118, 78, 55, 83, 70, 120, 89, 119, 86, 55, 110, 100, 113,
                        83, 89, 71, 105, 78, 57, 84, 84, 112, 117, 13, 10, 88, 45, 66, 105, 116,
                        116, 101, 110, 115, 111, 114, 45, 78, 111, 110, 99, 101, 58, 32, 49, 55,
                        53, 50, 48, 55, 54, 56, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 13, 10,
                        88, 45, 66, 105, 116, 116, 101, 110, 115, 111, 114, 45, 67, 114, 121, 112,
                        116, 111, 58, 32, 101, 100, 50, 53, 53, 49, 57, 13, 10, 88, 45, 66, 105,
                        116, 116, 101, 110, 115, 111, 114, 45, 83, 105, 103, 110, 97, 116, 117,
                        114, 101, 58, 32, 48, 120, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97
                    ]
                ),
                (5, vec![60, 1, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_btauth_headers_ed25519_encode_cases() {
    support::assert_untouched(
        "rpc_btauth_headers_ed25519_encode",
        rpc_btauth_headers_ed25519_encode,
        &[
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_rpc_btauth_headers_sr25519_encode` in `case` on a valid frame: a
/// signature from `SENDER` to `RECEIVER`, with an output that holds the headers without a receiver.
fn valid_rpc_btauth_headers_sr25519_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.scalar();
    frame.input(crate::export::rpc::btauth::SENDER);
    let receiver = frame.hold(crate::export::rpc::btauth::RECEIVER);
    frame.value(receiver);
    frame.value(Sr25519Signature { bytes: [0x5A; 64] });
    frame.output(287);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode(
                crate::export::rpc::btauth::NONCE_NS,
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn rpc_btauth_headers_sr25519_encode_returns_output_too_small_on_a_valid_frame() {
    assert_eq!(
        valid_rpc_btauth_headers_sr25519_encode(Case::Present).status(),
        Status::OutputTooSmall
    );
}

/// Calls `bittensor_metal_rpc_btauth_headers_sr25519_encode` in `case`.
fn rpc_btauth_headers_sr25519_encode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_rpc_btauth_headers_sr25519_encode` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            btauth::bittensor_metal_rpc_btauth_headers_sr25519_encode,
            &[4, 5],
            case,
        )
    }
}

#[test]
fn valid_rpc_btauth_headers_sr25519_encode_cases() {
    support::assert_untouched(
        "valid_rpc_btauth_headers_sr25519_encode",
        valid_rpc_btauth_headers_sr25519_encode,
        &[
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
        ],
    );
}

#[test]
fn rpc_btauth_headers_sr25519_encode_returns_ok_for_a_null_receiver() {
    assert_eq!(
        valid_rpc_btauth_headers_sr25519_encode(Case::Null(2)),
        valid::written(
            Status::Ok,
            vec![
                (
                    4,
                    vec![
                        88, 45, 66, 105, 116, 116, 101, 110, 115, 111, 114, 45, 86, 101, 114, 115,
                        105, 111, 110, 58, 32, 49, 13, 10, 88, 45, 66, 105, 116, 116, 101, 110,
                        115, 111, 114, 45, 72, 111, 116, 107, 101, 121, 58, 32, 53, 70, 65, 57,
                        110, 81, 68, 86, 103, 50, 54, 55, 68, 69, 100, 56, 109, 49, 90, 121, 112,
                        88, 76, 66, 110, 118, 78, 55, 83, 70, 120, 89, 119, 86, 55, 110, 100, 113,
                        83, 89, 71, 105, 78, 57, 84, 84, 112, 117, 13, 10, 88, 45, 66, 105, 116,
                        116, 101, 110, 115, 111, 114, 45, 78, 111, 110, 99, 101, 58, 32, 49, 55,
                        53, 50, 48, 55, 54, 56, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 48, 13, 10,
                        88, 45, 66, 105, 116, 116, 101, 110, 115, 111, 114, 45, 83, 105, 103, 110,
                        97, 116, 117, 114, 101, 58, 32, 48, 120, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53,
                        97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97, 53, 97,
                        53, 97, 53, 97, 53, 97
                    ]
                ),
                (5, vec![31, 1, 0, 0, 0, 0, 0, 0])
            ]
        )
    );
}

#[test]
fn rpc_btauth_headers_sr25519_encode_cases() {
    support::assert_untouched(
        "rpc_btauth_headers_sr25519_encode",
        rpc_btauth_headers_sr25519_encode,
        &[
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

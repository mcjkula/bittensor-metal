//! The null and overlap cases of the exports in `c::crypto::ss58`.

use c::crypto::account_ids::AccountId32;
use c::crypto::ss58;
use c::status::Status;

use crate::support::valid::{self, Frame};
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_crypto_ss58_decode` in `case` on a valid frame: Alice's address.
fn valid_crypto_ss58_decode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(fixture::ALICE_ADDRESS);
    frame.outputs::<AccountId32>(1);
    frame.outputs::<u16>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            ss58::bittensor_metal_crypto_ss58_decode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn crypto_ss58_decode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_ss58_decode(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_ss58_decode` in `case`.
fn crypto_ss58_decode(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_ss58_decode` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _, _) -> _>(
            ss58::bittensor_metal_crypto_ss58_decode,
            &[1, 2],
            case,
        )
    }
}

#[test]
fn valid_crypto_ss58_decode_cases() {
    support::assert_untouched(
        "valid_crypto_ss58_decode",
        valid_crypto_ss58_decode,
        &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
    );
}

#[test]
fn crypto_ss58_decode_returns_ok_for_a_null_out_prefix() {
    assert_eq!(
        valid_crypto_ss58_decode(Case::Null(2)),
        valid::written(
            Status::Ok,
            vec![(
                1,
                vec![
                    212, 53, 147, 199, 21, 253, 211, 28, 97, 20, 26, 189, 4, 169, 159, 214, 130,
                    44, 133, 88, 133, 76, 205, 227, 154, 86, 132, 231, 165, 109, 162, 125
                ]
            )]
        )
    );
}

#[test]
fn crypto_ss58_decode_cases() {
    support::assert_untouched(
        "crypto_ss58_decode",
        crypto_ss58_decode,
        &[
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn crypto_ss58_encode_cases() {
    // SAFETY: `ss58::bittensor_metal_crypto_ss58_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "crypto_ss58_encode",
            ss58::bittensor_metal_crypto_ss58_encode,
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

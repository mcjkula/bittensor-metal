//! The null and overlap cases of the exports in `c::crypto::words`.

use c::crypto::words::{self, Bip39EnglishWordRange};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation};

/// Calls `bittensor_metal_crypto_bip39_english_prefix_range` in `case` on a valid frame: the
/// prefix `ab`.
fn valid_crypto_bip39_english_prefix_range(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.input(b"ab");
    frame.outputs::<Bip39EnglishWordRange>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            words::bittensor_metal_crypto_bip39_english_prefix_range(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn crypto_bip39_english_prefix_range_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_crypto_bip39_english_prefix_range(Case::Present).status(), Status::Ok);
}

/// Calls `bittensor_metal_crypto_bip39_english_prefix_range` in `case`.
fn crypto_bip39_english_prefix_range(case: Case) -> Observation {
    // SAFETY: `bittensor_metal_crypto_bip39_english_prefix_range` touches caller memory only
    // through its arguments, as every export does, within a region of the frame, and the case names
    // its parameters.
    unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            words::bittensor_metal_crypto_bip39_english_prefix_range,
            &[1],
            case,
        )
    }
}

#[test]
fn valid_crypto_bip39_english_prefix_range_cases() {
    support::assert_untouched(
        "valid_crypto_bip39_english_prefix_range",
        valid_crypto_bip39_english_prefix_range,
        &[(Case::Null(0), Status::InvalidArgument), (Case::Null(1), Status::InvalidArgument)],
    );
}

#[test]
fn crypto_bip39_english_prefix_range_returns_overlapping_ranges_when_out_range_overlaps_prefix() {
    assert_eq!(
        crypto_bip39_english_prefix_range(Case::Overlap { moved: 1, onto: 0 }),
        support::untouched(Status::OverlappingRanges)
    );
}

#[test]
fn crypto_bip39_english_word_returns_invalid_argument_for_a_null_out_word() {
    // SAFETY: `bittensor_metal_crypto_bip39_english_word` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            words::bittensor_metal_crypto_bip39_english_word,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn crypto_entropy_from_mnemonic_cases() {
    // SAFETY: `words::bittensor_metal_crypto_entropy_from_mnemonic` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_entropy_from_mnemonic",
            words::bittensor_metal_crypto_entropy_from_mnemonic,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_mini_secret_from_mnemonic_cases() {
    // SAFETY: `words::bittensor_metal_crypto_mini_secret_from_mnemonic` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_mini_secret_from_mnemonic",
            words::bittensor_metal_crypto_mini_secret_from_mnemonic,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_mnemonic_from_entropy_cases() {
    // SAFETY: `words::bittensor_metal_crypto_mnemonic_from_entropy` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_mnemonic_from_entropy",
            words::bittensor_metal_crypto_mnemonic_from_entropy,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

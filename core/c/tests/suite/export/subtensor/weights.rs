//! The null and overlap cases of the exports in `c::subtensor::weights`.

use c::status::Status;
use c::subtensor::weights::{self, Constraint};
use weight_types::{Uid, Weight};

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation};

#[test]
fn subtensor_mechanism_storage_index_decode_cases() {
    // SAFETY: `weights::bittensor_metal_subtensor_mechanism_storage_index_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "subtensor_mechanism_storage_index_decode",
            weights::bittensor_metal_subtensor_mechanism_storage_index_decode,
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
fn subtensor_mechanism_storage_index_encode_cases() {
    // SAFETY: `weights::bittensor_metal_subtensor_mechanism_storage_index_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "subtensor_mechanism_storage_index_encode",
            weights::bittensor_metal_subtensor_mechanism_storage_index_encode,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn subtensor_weights_commit_hash_cases() {
    // SAFETY: `weights::bittensor_metal_subtensor_weights_commit_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "subtensor_weights_commit_hash",
            weights::bittensor_metal_subtensor_weights_commit_hash,
            &[6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(6), Status::InvalidArgument),
                (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            ],
        );
    }
}

/// Calls `bittensor_metal_subtensor_weights_derive` in `case` on a valid frame: four uids with
/// their weights, no constraint and a scratch of the size it takes.
fn valid_subtensor_weights_derive(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    frame.values(&[0, 1, 2, 3].map(|value| Uid { value }));
    frame.values(&[1, 2, 3, 4].map(|value| Weight { value }));
    frame.value(Constraint { max_weight_limit: u16::MAX, min_allowed_weights: 0 });
    frame.output(subtensor::weights::DERIVE_SCRATCH_BYTES);
    frame.outputs::<Uid>(4);
    frame.outputs::<Weight>(4);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            weights::bittensor_metal_subtensor_weights_derive(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn subtensor_weights_derive_scratch_len_returns_derive_scratch_bytes() {
    assert_eq!(
        weights::bittensor_metal_subtensor_weights_derive_scratch_len(),
        subtensor::weights::DERIVE_SCRATCH_BYTES
    );
}

#[test]
fn subtensor_weights_derive_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_subtensor_weights_derive(Case::Present).status(), Status::Ok);
}

#[test]
fn subtensor_weights_derive_cases() {
    // SAFETY: `weights::bittensor_metal_subtensor_weights_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "subtensor_weights_derive",
            weights::bittensor_metal_subtensor_weights_derive,
            &[3, 4, 5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
            ],
        );
    }
}

#[test]
fn valid_subtensor_weights_derive_cases() {
    support::assert_untouched(
        "valid_subtensor_weights_derive",
        valid_subtensor_weights_derive,
        &[
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Null(6), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
        ],
    );
}

//! The null and overlap cases of the exports in `c::runtime::mortality`.

use c::runtime::mortality;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn runtime_extrinsic_era_decode_cases() {
    // SAFETY: `mortality::bittensor_metal_runtime_extrinsic_era_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "runtime_extrinsic_era_decode",
            mortality::bittensor_metal_runtime_extrinsic_era_decode,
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
fn runtime_extrinsic_era_derive_cases() {
    // SAFETY: `mortality::bittensor_metal_runtime_extrinsic_era_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "runtime_extrinsic_era_derive",
            mortality::bittensor_metal_runtime_extrinsic_era_derive,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn runtime_extrinsic_era_mortal_encode_cases() {
    // SAFETY: `mortality::bittensor_metal_runtime_extrinsic_era_mortal_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "runtime_extrinsic_era_mortal_encode",
            mortality::bittensor_metal_runtime_extrinsic_era_mortal_encode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

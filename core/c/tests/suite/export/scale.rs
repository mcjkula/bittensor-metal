//! The null and overlap cases of the exports in `c::scale`.

use c::scale;
use c::status::Status;

use crate::support::{self, Case};

mod compact;
mod integer;
mod sequences;

#[test]
fn scale_array_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_array_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_array_decode",
            scale::bittensor_metal_scale_array_decode,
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
fn scale_array_encode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_array_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_array_encode",
            scale::bittensor_metal_scale_array_encode,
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
fn scale_bool_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_bool_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_bool_decode",
            scale::bittensor_metal_scale_bool_decode,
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
fn scale_bool_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_bool_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_bool_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_sequence_header_encode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_sequence_header_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "scale_sequence_header_encode",
            scale::bittensor_metal_scale_sequence_header_encode,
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

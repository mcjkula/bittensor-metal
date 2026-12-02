//! The null and overlap cases of the exports in `c::scale::integer`.

use c::scale;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn scale_i16_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_i16_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_i16_decode",
            scale::bittensor_metal_scale_i16_decode,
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
fn scale_i16_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_i16_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_i16_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_i32_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_i32_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_i32_decode",
            scale::bittensor_metal_scale_i32_decode,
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
fn scale_i32_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_i32_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_i32_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_i64_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_i64_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_i64_decode",
            scale::bittensor_metal_scale_i64_decode,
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
fn scale_i64_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_i64_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_i64_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_i8_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_i8_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_i8_decode",
            scale::bittensor_metal_scale_i8_decode,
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
fn scale_i8_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_i8_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_i8_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u128_from_u64_returns_invalid_argument_for_a_null_out_value() {
    // SAFETY: `bittensor_metal_scale_u128_from_u64` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u128_from_u64,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u16_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u16_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u16_decode",
            scale::bittensor_metal_scale_u16_decode,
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
fn scale_u16_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_u16_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u16_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u256_from_u64_returns_invalid_argument_for_a_null_out_value() {
    // SAFETY: `bittensor_metal_scale_u256_from_u64` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u256_from_u64,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u32_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u32_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u32_decode",
            scale::bittensor_metal_scale_u32_decode,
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
fn scale_u32_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_u32_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u32_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u64_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u64_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u64_decode",
            scale::bittensor_metal_scale_u64_decode,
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
fn scale_u64_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_u64_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u64_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn scale_u64_from_u128_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u64_from_u128` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u64_from_u128",
            scale::bittensor_metal_scale_u64_from_u128,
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
fn scale_u64_from_u256_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u64_from_u256` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u64_from_u256",
            scale::bittensor_metal_scale_u64_from_u256,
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
fn scale_u8_decode_cases() {
    // SAFETY: `scale::bittensor_metal_scale_u8_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "scale_u8_decode",
            scale::bittensor_metal_scale_u8_decode,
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
fn scale_u8_encode_returns_invalid_argument_for_a_null_out() {
    // SAFETY: `bittensor_metal_scale_u8_encode` touches caller memory only through its arguments,
    // as every export does, within a region of the frame, and the case names its parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            scale::bittensor_metal_scale_u8_encode,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

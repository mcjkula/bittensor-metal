//! The null and overlap cases of the exports in `c::metadata::encoder::push`.

use c::metadata::encoder;
use c::metadata::node::Primitive;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// The type id of `AccountId32` in the pinned metadata.
const ACCOUNT_ID_TYPE: u32 = 0;

/// The type id of `[u8; 32]` in the pinned metadata.
const ARRAY_TYPE: u32 = 1;

/// The type id of `Vec<u8>` in the pinned metadata.
const BYTES_TYPE: u32 = 15;

/// The type id of a pair in the pinned metadata.
const TUPLE_TYPE: u32 = 35;

/// The type id of `DigestItem` in the pinned metadata.
const DIGEST_ITEM_TYPE: u32 = 18;

/// The type id of `Compact<u32>` in the pinned metadata.
const COMPACT_U32_TYPE: u32 = 130;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U32`.
const PRIMITIVE_KIND_U32: u8 = 4;

/// `BITTENSOR_METAL_COMPACT_KIND_U32`.
const COMPACT_KIND_U32: u8 = 3;

/// Calls `bittensor_metal_metadata_value_encoder_cursor_array_push` in `case` on a valid frame: an
/// encoder on `[u8; 32]`.
fn valid_metadata_value_encoder_cursor_array_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, ARRAY_TYPE);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_array_push(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_array_push_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encoder_cursor_array_push(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encoder_cursor_array_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_array_push",
        valid_metadata_value_encoder_cursor_array_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn metadata_value_encoder_cursor_bit_sequence_push_cases() {
    // SAFETY: `encoder::bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "metadata_value_encoder_cursor_bit_sequence_push",
            encoder::bittensor_metal_metadata_value_encoder_cursor_bit_sequence_push,
            &[0, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 0, onto: 1 }, Status::InvalidArgument),
                (Case::Overlap { moved: 0, onto: 2 }, Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 1 }, Status::InvalidArgument),
            ],
        );
    }
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_bytes_push` in `case` on a valid frame: an
/// encoder on `[u8; 32]`.
fn valid_metadata_value_encoder_cursor_bytes_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, ARRAY_TYPE);
    frame.input(&[7; 32]);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_bytes_push(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_bytes_push_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encoder_cursor_bytes_push(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encoder_cursor_bytes_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_bytes_push",
        valid_metadata_value_encoder_cursor_bytes_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_compact_push` in `case` on a valid frame:
/// an encoder on `Compact<u32>`.
fn valid_metadata_value_encoder_cursor_compact_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, COMPACT_U32_TYPE);
    frame.scalar();
    frame.value(1_u128.to_le_bytes());
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_compact_push(
                arguments.get(0),
                COMPACT_KIND_U32,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_compact_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_compact_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_compact_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_compact_push",
        valid_metadata_value_encoder_cursor_compact_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_composite_push` in `case` on a valid frame:
/// an encoder on `AccountId32`.
fn valid_metadata_value_encoder_cursor_composite_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, ACCOUNT_ID_TYPE);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_composite_push(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_composite_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_composite_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_composite_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_composite_push",
        valid_metadata_value_encoder_cursor_composite_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_encoded_push` in `case` on a valid frame:
/// an encoder on `u32`.
fn valid_metadata_value_encoder_cursor_encoded_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, fixture::U32_TYPE);
    frame.input(&1_u32.to_le_bytes());
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_encoded_push(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_encoded_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_encoded_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_encoded_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_encoded_push",
        valid_metadata_value_encoder_cursor_encoded_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_primitive_push` in `case` on a valid frame:
/// an encoder on `u32`.
fn valid_metadata_value_encoder_cursor_primitive_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, fixture::U32_TYPE);
    frame.scalar();
    let mut value = Primitive { u256: [0; 32] };
    value.u32 = 1;
    frame.value(value);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_primitive_push(
                arguments.get(0),
                PRIMITIVE_KIND_U32,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_primitive_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_primitive_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_primitive_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_primitive_push",
        valid_metadata_value_encoder_cursor_primitive_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_sequence_push` in `case` on a valid frame:
/// an encoder on `Vec<u8>`.
fn valid_metadata_value_encoder_cursor_sequence_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, BYTES_TYPE);
    frame.scalar();
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_sequence_push(
                arguments.get(0),
                4,
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_sequence_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_sequence_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_sequence_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_sequence_push",
        valid_metadata_value_encoder_cursor_sequence_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_tuple_push` in `case` on a valid frame: an
/// encoder on a pair.
fn valid_metadata_value_encoder_cursor_tuple_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, TUPLE_TYPE);
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_tuple_push(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_tuple_push_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encoder_cursor_tuple_push(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encoder_cursor_tuple_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_tuple_push",
        valid_metadata_value_encoder_cursor_tuple_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_variant_push` in `case` on a valid frame:
/// an encoder on `DigestItem`.
fn valid_metadata_value_encoder_cursor_variant_push(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::encoder_cursor(&mut frame, DIGEST_ITEM_TYPE);
    frame.scalar();
    frame.outputs::<usize>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_variant_push(
                arguments.get(0),
                0,
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_variant_push_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_variant_push(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_variant_push_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_variant_push",
        valid_metadata_value_encoder_cursor_variant_push,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

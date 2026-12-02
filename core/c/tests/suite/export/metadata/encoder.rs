//! The null and overlap cases of the exports in `c::metadata::encoder`.

use core::ptr::NonNull;

use c::metadata::encoder;
use c::metadata::node::Primitive;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod initialization;
mod push;

/// Bytes of the output a value encoder writes to.
const ENCODED_BYTES: usize = 256;

/// `BITTENSOR_METAL_PRIMITIVE_KIND_U32`.
const PRIMITIVE_KIND_U32: u8 = 4;

/// Calls `bittensor_metal_metadata_value_encode` in `case` on a valid frame: an encoder that holds
/// a whole `u32`.
fn valid_metadata_value_encode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let metadata = fixture::metadata_handle(&mut frame);
    let output = frame.room(ENCODED_BYTES);
    let value = Primitive { u32: 1 };
    let mut written = 0_usize;
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the metadata and the output, and the cursor is its region.
        let started = unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                metadata,
                fixture::U32_TYPE,
                output,
                cursor,
            )
        };
        // SAFETY: the cursor is the one just started, and the value and the length outlive the call.
        let pushed = unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_primitive_push(
                cursor,
                PRIMITIVE_KIND_U32,
                Some(NonNull::from(&value)),
                Some(NonNull::from(&mut written)),
            )
        };
        if started == Status::Ok { pushed } else { started }
    });
    frame.outputs::<usize>(1);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_encode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encode_cases() {
    support::assert_untouched(
        "valid_metadata_value_encode",
        valid_metadata_value_encode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn metadata_value_encode_returns_ok_for_a_null_out_error_field() {
    assert_eq!(valid_metadata_value_encode(Case::Null(2)), support::sized(Status::Ok, 1, 4));
}

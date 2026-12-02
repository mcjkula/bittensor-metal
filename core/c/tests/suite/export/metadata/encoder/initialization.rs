//! The null and overlap cases of the exports in `c::metadata::encoder::initialization`.

use c::metadata::cursor::ValueEncoderCursor;
use c::metadata::encoder;
use c::metadata::query::{
    MetadataCall, MetadataRuntimeApiMethod, MetadataStorageEntry, MetadataViewFunction,
};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Bytes of the output a value encoder writes to.
const ENCODED_BYTES: usize = 256;

/// Calls `bittensor_metal_metadata_value_encoder_cursor_call_init` in `case` on a valid frame: the
/// pinned metadata and `Balances.transfer_allow_death`.
fn valid_metadata_value_encoder_cursor_call_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataCall {
        pallet_name: frame.hold(b"Balances"),
        call_name: frame.hold(b"transfer_allow_death"),
    };
    frame.value(names);
    frame.output(ENCODED_BYTES);
    frame.outputs::<ValueEncoderCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_call_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_call_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encoder_cursor_call_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encoder_cursor_call_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_call_init",
        valid_metadata_value_encoder_cursor_call_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_runtime_api_input_init` in `case` on a
/// valid frame: the pinned metadata and `AccountNonceApi.account_nonce`.
fn valid_metadata_value_encoder_cursor_runtime_api_input_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataRuntimeApiMethod {
        api_name: frame.hold(b"AccountNonceApi"),
        method_name: frame.hold(b"account_nonce"),
    };
    frame.value(names);
    frame.output(ENCODED_BYTES);
    frame.outputs::<ValueEncoderCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_runtime_api_input_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_runtime_api_input_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_runtime_api_input_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_runtime_api_input_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_runtime_api_input_init",
        valid_metadata_value_encoder_cursor_runtime_api_input_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_storage_key_init` in `case` on a valid
/// frame: the pinned metadata and `System.Account`.
fn valid_metadata_value_encoder_cursor_storage_key_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataStorageEntry {
        pallet_name: frame.hold(b"System"),
        entry_name: frame.hold(b"Account"),
    };
    frame.value(names);
    frame.output(ENCODED_BYTES);
    frame.outputs::<ValueEncoderCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_storage_key_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_storage_key_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_storage_key_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_storage_key_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_storage_key_init",
        valid_metadata_value_encoder_cursor_storage_key_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_encoder_cursor_type_init` in `case` on a valid frame: the
/// pinned metadata and `u32`.
fn valid_metadata_value_encoder_cursor_type_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.output(ENCODED_BYTES);
    frame.outputs::<ValueEncoderCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_type_init(
                arguments.get(0),
                fixture::U32_TYPE,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_type_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_encoder_cursor_type_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_encoder_cursor_type_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_type_init",
        valid_metadata_value_encoder_cursor_type_init,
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

/// Calls `bittensor_metal_metadata_value_encoder_cursor_view_function_input_init` in `case` on a
/// valid frame: the pinned metadata and `Proxy.is_superset`.
fn valid_metadata_value_encoder_cursor_view_function_input_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataViewFunction {
        pallet_name: frame.hold(b"Proxy"),
        function_name: frame.hold(b"is_superset"),
    };
    frame.value(names);
    frame.output(ENCODED_BYTES);
    frame.outputs::<ValueEncoderCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            encoder::bittensor_metal_metadata_value_encoder_cursor_view_function_input_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_encoder_cursor_view_function_input_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_encoder_cursor_view_function_input_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_encoder_cursor_view_function_input_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_encoder_cursor_view_function_input_init",
        valid_metadata_value_encoder_cursor_view_function_input_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

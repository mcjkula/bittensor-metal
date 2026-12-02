//! The null and overlap cases of the exports in `c::metadata::value::initialization`.

use c::metadata::cursor::ValueCursor;
use c::metadata::query::{
    MetadataConstant, MetadataRuntimeApiMethod, MetadataStorageEntry, MetadataViewFunction,
};
use c::metadata::value;
use c::slice::Slice;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_metadata_value_cursor_call_init` in `case` on a valid frame: the pinned
/// metadata and the vector's call.
fn valid_metadata_value_cursor_call_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let [call, _, _] = fixture::transaction();
    frame.input(&call);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_call_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_call_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_call_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_call_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_call_init",
        valid_metadata_value_cursor_call_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_constant_init` in `case` on a valid frame: the
/// pinned metadata and `System.Version`.
fn valid_metadata_value_cursor_constant_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataConstant {
        pallet_name: frame.hold(b"System"),
        constant_name: frame.hold(b"Version"),
    };
    frame.value(names);
    frame.outputs::<ValueCursor>(1);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_constant_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_constant_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_constant_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_constant_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_constant_init",
        valid_metadata_value_cursor_constant_init,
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

/// Calls `bittensor_metal_metadata_value_cursor_event_init` in `case` on a valid frame: the pinned
/// metadata and an event of `System`.
fn valid_metadata_value_cursor_event_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.input(b"System");
    frame.input(&[0; 8]);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_event_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_event_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_event_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_event_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_event_init",
        valid_metadata_value_cursor_event_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_pallet_error_init` in `case` on a valid frame: the
/// pinned metadata and an error of `Balances`.
fn valid_metadata_value_cursor_pallet_error_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.input(b"Balances");
    frame.input(&[0; 8]);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_pallet_error_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_pallet_error_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_pallet_error_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_pallet_error_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_pallet_error_init",
        valid_metadata_value_cursor_pallet_error_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_runtime_api_result_init` in `case` on a valid
/// frame: the pinned metadata and a result of `AccountNonceApi.account_nonce`.
fn valid_metadata_value_cursor_runtime_api_result_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataRuntimeApiMethod {
        api_name: frame.hold(b"AccountNonceApi"),
        method_name: frame.hold(b"account_nonce"),
    };
    frame.value(names);
    frame.input(&1_u32.to_le_bytes());
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_runtime_api_result_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_runtime_api_result_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_cursor_runtime_api_result_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_cursor_runtime_api_result_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_runtime_api_result_init",
        valid_metadata_value_cursor_runtime_api_result_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_storage_init` in `case` on a valid frame: the
/// pinned metadata and a value of `System.ParentHash`.
fn valid_metadata_value_cursor_storage_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataStorageEntry {
        pallet_name: frame.hold(b"System"),
        entry_name: frame.hold(b"ParentHash"),
    };
    frame.value(names);
    frame.input(&[7; 32]);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_storage_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_storage_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_storage_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_storage_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_storage_init",
        valid_metadata_value_cursor_storage_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_type_init` in `case` on a valid frame: the pinned
/// metadata and a `u32`.
fn valid_metadata_value_cursor_type_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.input(&1_u32.to_le_bytes());
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_type_init(
                arguments.get(0),
                fixture::U32_TYPE,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_type_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_type_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_type_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_type_init",
        valid_metadata_value_cursor_type_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_view_function_result_init` in `case` on a valid
/// frame: the pinned metadata and a result of `Proxy.is_superset`.
fn valid_metadata_value_cursor_view_function_result_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataViewFunction {
        pallet_name: frame.hold(b"Proxy"),
        function_name: frame.hold(b"is_superset"),
    };
    frame.value(names);
    frame.input(&[1]);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_view_function_result_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_view_function_result_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_value_cursor_view_function_result_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_value_cursor_view_function_result_init_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_view_function_result_init",
        valid_metadata_value_cursor_view_function_result_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

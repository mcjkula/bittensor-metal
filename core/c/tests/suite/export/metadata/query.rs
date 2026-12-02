//! The null and overlap cases of the exports in `c::metadata::query`.

use c::metadata::query::{
    self, MetadataCall, MetadataConstant, MetadataRuntimeApiMethod, MetadataStorageEntry,
};
use c::slice::Slice;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// The type id of `DigestItem` in the pinned metadata.
const DIGEST_ITEM_TYPE: u32 = 18;

/// Calls `bittensor_metal_metadata_call_type_id` in `case` on a valid frame: the pinned metadata
/// and `System.remark`.
fn valid_metadata_call_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names =
        MetadataCall { pallet_name: frame.hold(b"System"), call_name: frame.hold(b"remark") };
    frame.value(names);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_call_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_call_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_call_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_call_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_call_type_id",
        valid_metadata_call_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_constant_type_id` in `case` on a valid frame: the pinned
/// metadata and `System.Version`.
fn valid_metadata_constant_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataConstant {
        pallet_name: frame.hold(b"System"),
        constant_name: frame.hold(b"Version"),
    };
    frame.value(names);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_constant_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_constant_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_constant_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_constant_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_constant_type_id",
        valid_metadata_constant_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_pallet_error_type_id` in `case` on a valid frame: the pinned
/// metadata and `System`.
fn valid_metadata_pallet_error_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.input(b"System");
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_pallet_error_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_pallet_error_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_pallet_error_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_pallet_error_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_pallet_error_type_id",
        valid_metadata_pallet_error_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_pallet_event_type_id` in `case` on a valid frame: the pinned
/// metadata and `System`.
fn valid_metadata_pallet_event_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.input(b"System");
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_pallet_event_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_pallet_event_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_pallet_event_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_pallet_event_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_pallet_event_type_id",
        valid_metadata_pallet_event_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_pallet_name` in `case` on a valid frame: the pinned metadata and
/// the pallet at index 0.
fn valid_metadata_pallet_name(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_pallet_name(arguments.get(0), 0, arguments.get(2))
        }
    })
}

#[test]
fn metadata_pallet_name_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_pallet_name(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_pallet_name_cases() {
    support::assert_untouched(
        "valid_metadata_pallet_name",
        valid_metadata_pallet_name,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_runtime_api_method_type_id` in `case` on a valid frame: the
/// pinned metadata and `AccountNonceApi.account_nonce`.
fn valid_metadata_runtime_api_method_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataRuntimeApiMethod {
        api_name: frame.hold(b"AccountNonceApi"),
        method_name: frame.hold(b"account_nonce"),
    };
    frame.value(names);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_runtime_api_method_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_runtime_api_method_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_runtime_api_method_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_runtime_api_method_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_runtime_api_method_type_id",
        valid_metadata_runtime_api_method_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_storage_entry_type_id` in `case` on a valid frame: the pinned
/// metadata and `Balances.TotalIssuance`.
fn valid_metadata_storage_entry_type_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataStorageEntry {
        pallet_name: frame.hold(b"Balances"),
        entry_name: frame.hold(b"TotalIssuance"),
    };
    frame.value(names);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_storage_entry_type_id(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_storage_entry_type_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_storage_entry_type_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_storage_entry_type_id_cases() {
    support::assert_untouched(
        "valid_metadata_storage_entry_type_id",
        valid_metadata_storage_entry_type_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_variant_index` in `case` on a valid frame: the pinned metadata
/// and the variant `Other` of its `DigestItem`.
fn valid_metadata_variant_index(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.input(b"Other");
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_variant_index(
                arguments.get(0),
                DIGEST_ITEM_TYPE,
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_variant_index_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_variant_index(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_variant_index_cases() {
    support::assert_untouched(
        "valid_metadata_variant_index",
        valid_metadata_variant_index,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_variant_name` in `case` on a valid frame: the pinned metadata
/// and the variant 0 of its `DigestItem`.
fn valid_metadata_variant_name(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.scalar();
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            query::bittensor_metal_metadata_variant_name(
                arguments.get(0),
                DIGEST_ITEM_TYPE,
                0,
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_variant_name_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_variant_name(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_variant_name_cases() {
    support::assert_untouched(
        "valid_metadata_variant_name",
        valid_metadata_variant_name,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

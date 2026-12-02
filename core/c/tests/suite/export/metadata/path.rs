//! The null and overlap cases of the exports in `c::metadata::path`.

use c::metadata::cursor::TypePathCursor;
use c::metadata::path;
use c::slice::Slice;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// The type id of `AccountId32` in the pinned metadata.
const ACCOUNT_ID_TYPE: u32 = 0;

/// Calls `bittensor_metal_metadata_type_path_cursor_next` in `case` on a valid frame: a path cursor
/// over `AccountId32` in the pinned metadata.
fn valid_metadata_type_path_cursor_next(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let metadata = fixture::metadata_handle(&mut frame);
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the metadata, and the cursor is its region.
        unsafe {
            path::bittensor_metal_metadata_type_path_cursor_type_init(
                metadata,
                ACCOUNT_ID_TYPE,
                cursor,
            )
        }
    });
    frame.outputs::<Slice>(1);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            path::bittensor_metal_metadata_type_path_cursor_next(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_type_path_cursor_next_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_type_path_cursor_next(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_type_path_cursor_next_cases() {
    support::assert_untouched(
        "valid_metadata_type_path_cursor_next",
        valid_metadata_type_path_cursor_next,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_type_path_cursor_type_init` in `case` on a valid frame: the
/// pinned metadata and `AccountId32`.
fn valid_metadata_type_path_cursor_type_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.scalar();
    frame.outputs::<TypePathCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            path::bittensor_metal_metadata_type_path_cursor_type_init(
                arguments.get(0),
                ACCOUNT_ID_TYPE,
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_type_path_cursor_type_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_type_path_cursor_type_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_type_path_cursor_type_init_cases() {
    support::assert_untouched(
        "valid_metadata_type_path_cursor_type_init",
        valid_metadata_type_path_cursor_type_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

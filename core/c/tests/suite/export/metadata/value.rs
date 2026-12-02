//! The null and overlap cases of the exports in `c::metadata::value`.

use c::metadata::node::CursorNode;
use c::metadata::value;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod initialization;

/// Calls `bittensor_metal_metadata_value_cursor_next` in `case` on a valid frame: a value cursor
/// over a `u32`.
fn valid_metadata_value_cursor_next(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::value_cursor(&mut frame);
    frame.outputs::<CursorNode>(1);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_next(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_next_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_next(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_next_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_next",
        valid_metadata_value_cursor_next,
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

/// Calls `bittensor_metal_metadata_value_cursor_next_many` in `case` on a valid frame: a value
/// cursor over a `u32`.
fn valid_metadata_value_cursor_next_many(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::value_cursor(&mut frame);
    frame.outputs::<CursorNode>(4);
    frame.outputs::<usize>(1);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_next_many(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_value_cursor_next_many_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_next_many(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_next_many_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_next_many",
        valid_metadata_value_cursor_next_many,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 0, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_value_cursor_skip` in `case` on a valid frame: a value cursor
/// over a `u32`.
fn valid_metadata_value_cursor_skip(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::value_cursor(&mut frame);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            value::bittensor_metal_metadata_value_cursor_skip(arguments.get(0), arguments.get(1))
        }
    })
}

#[test]
fn metadata_value_cursor_skip_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_value_cursor_skip(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_value_cursor_skip_cases() {
    support::assert_untouched(
        "valid_metadata_value_cursor_skip",
        valid_metadata_value_cursor_skip,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 0, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

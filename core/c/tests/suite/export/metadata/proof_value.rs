//! The null and overlap cases of the exports in `c::metadata::proof_value`.

use c::metadata::cursor::{TypePathCursor, ValueCursor};
use c::metadata::proof_value;
use c::slice::Slice;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// The root type id the proof of the vector's call holds.
const PROVED_TYPE: u32 = 47;

/// Calls `bittensor_metal_metadata_proof_value_base58_prefix` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_base58_prefix(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<u16>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_base58_prefix(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_base58_prefix_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_base58_prefix(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_base58_prefix_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_base58_prefix",
        valid_metadata_proof_value_base58_prefix,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_cursor_init` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_cursor_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_cursor_init(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_cursor_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_cursor_init(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_cursor_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_cursor_init",
        valid_metadata_proof_value_cursor_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_decimals` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_decimals(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_decimals(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_decimals_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_decimals(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_decimals_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_decimals",
        valid_metadata_proof_value_decimals,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_encoded` in `case` on a valid frame: the proof value
/// of the vector's call.
fn valid_metadata_proof_value_encoded(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_encoded(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_encoded_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_encoded(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_encoded_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_encoded",
        valid_metadata_proof_value_encoded,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_root_path_cursor_init` in `case` on a valid frame:
/// the proof value of the vector's call.
fn valid_metadata_proof_value_root_path_cursor_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<TypePathCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_root_path_cursor_init(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_root_path_cursor_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_value_root_path_cursor_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_value_root_path_cursor_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_root_path_cursor_init",
        valid_metadata_proof_value_root_path_cursor_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_root_per_id` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_root_per_id(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_root_per_id(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_root_per_id_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_root_per_id(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_root_per_id_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_root_per_id",
        valid_metadata_proof_value_root_per_id,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_spec_name` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_spec_name(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_spec_name(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_spec_name_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_spec_name(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_spec_name_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_spec_name",
        valid_metadata_proof_value_spec_name,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_spec_version` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_spec_version(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_spec_version(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_spec_version_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_spec_version(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_spec_version_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_spec_version",
        valid_metadata_proof_value_spec_version,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_token_symbol` in `case` on a valid frame: the proof
/// value of the vector's call.
fn valid_metadata_proof_value_token_symbol(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_token_symbol(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_value_token_symbol_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_value_token_symbol(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_value_token_symbol_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_token_symbol",
        valid_metadata_proof_value_token_symbol,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_value_type_path_cursor_type_init` in `case` on a valid
/// frame: the proof value of the vector's call and a type its proof holds.
fn valid_metadata_proof_value_type_path_cursor_type_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_value(&mut frame);
    frame.scalar();
    frame.outputs::<TypePathCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_value::bittensor_metal_metadata_proof_value_type_path_cursor_type_init(
                arguments.get(0),
                PROVED_TYPE,
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_proof_value_type_path_cursor_type_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_value_type_path_cursor_type_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_value_type_path_cursor_type_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_value_type_path_cursor_type_init",
        valid_metadata_proof_value_type_path_cursor_type_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

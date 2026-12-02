//! The null and overlap cases of the exports in `c::metadata::proof_transaction`.

use c::metadata::cursor::{TypePathCursor, ValueCursor};
use c::metadata::proof_transaction::{self, ProofTransactionExtrinsicMetadata};
use c::slice::Slice;
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod extension_cursor;

/// A type id the proof of the transaction vector holds.
const PROVED_TYPE: u32 = 0;

/// Calls `bittensor_metal_metadata_proof_transaction_base58_prefix` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_base58_prefix(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<u16>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_base58_prefix(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_base58_prefix_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_base58_prefix(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_base58_prefix_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_base58_prefix",
        valid_metadata_proof_transaction_base58_prefix,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_call` in `case` on a valid frame: the proof
/// transaction of the transaction vector.
fn valid_metadata_proof_transaction_call(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_call(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_call_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_call(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_call_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_call",
        valid_metadata_proof_transaction_call,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_decimals` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_decimals(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_decimals(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_decimals_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_decimals(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_decimals_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_decimals",
        valid_metadata_proof_transaction_decimals,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_extension` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_extension(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_extension_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_extension(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_extension_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_extension",
        valid_metadata_proof_transaction_extension,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_extrinsic_metadata` in `case` on a valid
/// frame: the proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_extrinsic_metadata(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<ProofTransactionExtrinsicMetadata>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extrinsic_metadata(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_extrinsic_metadata_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_extrinsic_metadata(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_extrinsic_metadata_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_extrinsic_metadata",
        valid_metadata_proof_transaction_extrinsic_metadata,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_implicit` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_implicit(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_implicit(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_implicit_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_implicit(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_implicit_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_implicit",
        valid_metadata_proof_transaction_implicit,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_spec_name` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_spec_name(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_spec_name(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_spec_name_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_spec_name(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_spec_name_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_spec_name",
        valid_metadata_proof_transaction_spec_name,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_spec_version` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_spec_version(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_spec_version(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_spec_version_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_spec_version(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_spec_version_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_spec_version",
        valid_metadata_proof_transaction_spec_version,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_token_symbol` in `case` on a valid frame: the
/// proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_token_symbol(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<Slice>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_token_symbol(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_token_symbol_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_token_symbol(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_token_symbol_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_token_symbol",
        valid_metadata_proof_transaction_token_symbol,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init` in `case` on a
/// valid frame: the proof transaction of the transaction vector and a type its proof holds.
fn valid_metadata_proof_transaction_type_path_cursor_type_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.scalar();
    frame.outputs::<TypePathCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { proof_transaction::bittensor_metal_metadata_proof_transaction_type_path_cursor_type_init(arguments.get(0), PROVED_TYPE, arguments.get(2)) }
    })
}

#[test]
fn metadata_proof_transaction_type_path_cursor_type_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_type_path_cursor_type_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_type_path_cursor_type_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_type_path_cursor_type_init",
        valid_metadata_proof_transaction_type_path_cursor_type_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_value_cursor_call_init` in `case` on a valid
/// frame: the proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_value_cursor_call_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_call_init(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_value_cursor_call_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_value_cursor_call_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_value_cursor_call_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_value_cursor_call_init",
        valid_metadata_proof_transaction_value_cursor_call_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_value_cursor_extension_init` in `case` on a
/// valid frame: the proof transaction of the transaction vector and its first extension.
fn valid_metadata_proof_transaction_value_cursor_extension_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.scalar();
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_extension_init(arguments.get(0), 0, arguments.get(2)) }
    })
}

#[test]
fn metadata_proof_transaction_value_cursor_extension_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_value_cursor_extension_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_value_cursor_extension_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_value_cursor_extension_init",
        valid_metadata_proof_transaction_value_cursor_extension_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init` in `case` on a
/// valid frame: the proof transaction of the transaction vector and its first extension.
fn valid_metadata_proof_transaction_value_cursor_implicit_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.scalar();
    frame.outputs::<ValueCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { proof_transaction::bittensor_metal_metadata_proof_transaction_value_cursor_implicit_init(arguments.get(0), 0, arguments.get(2)) }
    })
}

#[test]
fn metadata_proof_transaction_value_cursor_implicit_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_value_cursor_implicit_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_value_cursor_implicit_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_value_cursor_implicit_init",
        valid_metadata_proof_transaction_value_cursor_implicit_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

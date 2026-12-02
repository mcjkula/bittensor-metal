//! The null and overlap cases of the exports in `c::metadata::open`.

use core::ptr::NonNull;

use c::metadata::handle::{Metadata, ProofTransaction};
use c::metadata::open;
use c::slice::{MutSlice, Slice};
use c::status::Status;
use vectors::signing;
use vectors::table::Row;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

mod proof_value;

/// Calls `bittensor_metal_metadata_init` in `case` on a valid frame: the pinned metadata and a
/// workspace of the size it takes.
fn valid_metadata_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let workspace = fixture::metadata_workspace();
    frame.input(subtensor_metadata::METADATA);
    frame.output(workspace);
    frame.outputs::<usize>(1);
    frame.outputs::<Option<NonNull<Metadata>>>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
            )
        }
    })
}

#[test]
fn metadata_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_init(Case::Present).status(), Status::Ok);
}

#[test]
fn metadata_init_cases() {
    // SAFETY: `open::bittensor_metal_metadata_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "metadata_init",
            open::bittensor_metal_metadata_init,
            &[1, 2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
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
}

#[test]
fn metadata_init_returns_invalid_argument_for_a_null_out_metadata() {
    assert_eq!(valid_metadata_init(Case::Null(3)), support::untouched(Status::InvalidArgument));
}

/// Calls `bittensor_metal_metadata_proof_transaction_digest` in `case` on a valid frame: the proof
/// transaction of the transaction vector.
fn valid_metadata_proof_transaction_digest(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<[u8; 32]>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_proof_transaction_digest(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_digest_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_digest(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_proof_transaction_digest_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_digest",
        valid_metadata_proof_transaction_digest,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_init` in `case` on a valid frame: the
/// transaction vector and a workspace of the size it takes.
fn valid_metadata_proof_transaction_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let workspace = fixture::transaction_workspace();
    for value in fixture::transaction_values() {
        frame.input(&value);
    }
    frame.output(workspace);
    frame.outputs::<usize>(1);
    frame.outputs::<Option<NonNull<ProofTransaction>>>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
                arguments.get(6),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_init_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_proof_transaction_init(Case::Present).status(), Status::Ok);
}

#[test]
fn metadata_proof_transaction_init_cases() {
    // SAFETY: `open::bittensor_metal_metadata_proof_transaction_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _, _) -> _>(
            "metadata_proof_transaction_init",
            open::bittensor_metal_metadata_proof_transaction_init,
            &[4, 5, 6],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 5, onto: 6 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 6, onto: 5 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn metadata_proof_transaction_init_returns_invalid_argument_for_a_null_out_transaction() {
    assert_eq!(
        valid_metadata_proof_transaction_init(Case::Null(6)),
        support::untouched(Status::InvalidArgument)
    );
}

/// Calls `bittensor_metal_metadata_spec_version` in `case` on a valid frame: the pinned metadata.
fn valid_metadata_spec_version(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { open::bittensor_metal_metadata_spec_version(arguments.get(0), arguments.get(1)) }
    })
}

#[test]
fn metadata_spec_version_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_spec_version(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_spec_version_cases() {
    support::assert_untouched(
        "valid_metadata_spec_version",
        valid_metadata_spec_version,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_ss58_prefix` in `case` on a valid frame: the pinned metadata.
fn valid_metadata_ss58_prefix(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.outputs::<u16>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe { open::bittensor_metal_metadata_ss58_prefix(arguments.get(0), arguments.get(1)) }
    })
}

#[test]
fn metadata_ss58_prefix_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_ss58_prefix(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_ss58_prefix_cases() {
    support::assert_untouched(
        "valid_metadata_ss58_prefix",
        valid_metadata_ss58_prefix,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_transaction_version` in `case` on a valid frame: the pinned
/// metadata.
fn valid_metadata_transaction_version(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    frame.outputs::<u32>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            open::bittensor_metal_metadata_transaction_version(arguments.get(0), arguments.get(1))
        }
    })
}

#[test]
fn metadata_transaction_version_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_transaction_version(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_transaction_version_cases() {
    support::assert_untouched(
        "valid_metadata_transaction_version",
        valid_metadata_transaction_version,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Returns the parsed bytes of hex column `column` in `row`.
fn row_bytes(row: &Row, column: &str) -> Vec<u8> {
    let cell = row.get(column).unwrap();
    let mut output = vec![0_u8; cell.byte_len()];
    cell.parse_bytes_into(&mut output).unwrap();
    output
}

#[test]
fn metadata_proof_transaction_init_rejects_swapped_rfc0078_mode_and_option_indices() {
    let rows: Vec<Row> = signing::RFC0078_MODES.rows().collect();
    assert_eq!(rows.len(), 2);
    for row in &rows {
        let proof = row_bytes(row, "proof");
        let call = row_bytes(row, "call");
        let extension = row_bytes(row, "extension");
        let implicit = row_bytes(row, "implicit");
        let mut needed = 0_usize;
        let mut published: Option<NonNull<ProofTransaction>> = None;
        // SAFETY: all input slices point to live `Vec` storage and the out-pointers come from
        // live exclusive references.
        let measure_status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                Slice { ptr: proof.as_ptr(), len: proof.len() },
                Slice { ptr: call.as_ptr(), len: call.len() },
                Slice { ptr: extension.as_ptr(), len: extension.len() },
                Slice { ptr: implicit.as_ptr(), len: implicit.len() },
                MutSlice { ptr: core::ptr::null_mut(), len: 0 },
                Some(NonNull::from(&mut needed)),
                Some(NonNull::from(&mut published)),
            )
        };
        assert_eq!(measure_status, Status::InsufficientWorkspace);
        assert!(published.is_none());

        let mut workspace_words = vec![0_u64; needed.div_ceil(size_of::<u64>())];
        let mut required = 0xA5_usize;
        let mut handle: Option<NonNull<ProofTransaction>> = None;
        // SAFETY: `workspace_words` is 8-byte aligned and holds at least `needed` bytes; all
        // input slices and out-pointers come from live references.
        let status = unsafe {
            open::bittensor_metal_metadata_proof_transaction_init(
                Slice { ptr: proof.as_ptr(), len: proof.len() },
                Slice { ptr: call.as_ptr(), len: call.len() },
                Slice { ptr: extension.as_ptr(), len: extension.len() },
                Slice { ptr: implicit.as_ptr(), len: implicit.len() },
                MutSlice { ptr: workspace_words.as_mut_ptr().cast::<u8>(), len: needed },
                Some(NonNull::from(&mut required)),
                Some(NonNull::from(&mut handle)),
            )
        };
        assert_eq!(status, Status::MetadataHashMismatch, "{}", row.get("name").unwrap().as_str());
        assert_eq!(required, 0xA5);
        assert!(handle.is_none());
    }
}

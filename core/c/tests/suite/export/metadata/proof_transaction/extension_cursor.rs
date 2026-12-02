//! The null and overlap cases of the extension cursor exports in `c::metadata::proof_transaction`.

use c::metadata::cursor::ProofExtensionCursor;
use c::metadata::proof_transaction::{self, ProofTransactionExtension};
use c::status::Status;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Calls `bittensor_metal_metadata_proof_transaction_extension_cursor_init` in `case` on a valid
/// frame: the proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_extension_cursor_init(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::proof_transaction(&mut frame);
    frame.outputs::<ProofExtensionCursor>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension_cursor_init(
                arguments.get(0),
                arguments.get(1),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_extension_cursor_init_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_extension_cursor_init(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_extension_cursor_init_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_extension_cursor_init",
        valid_metadata_proof_transaction_extension_cursor_init,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
        ],
    );
}

/// Calls `bittensor_metal_metadata_proof_transaction_extension_cursor_next` in `case` on a valid
/// frame: an extension cursor over the proof transaction of the transaction vector.
fn valid_metadata_proof_transaction_extension_cursor_next(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    let transaction = fixture::proof_transaction_handle(&mut frame);
    frame.initialized(|cursor| {
        // SAFETY: the frame holds the transaction, and the cursor is its region.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension_cursor_init(
                transaction,
                cursor,
            )
        }
    });
    frame.outputs::<ProofTransactionExtension>(1);
    frame.outputs::<u8>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            proof_transaction::bittensor_metal_metadata_proof_transaction_extension_cursor_next(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
            )
        }
    })
}

#[test]
fn metadata_proof_transaction_extension_cursor_next_returns_ok_on_a_valid_frame() {
    assert_eq!(
        valid_metadata_proof_transaction_extension_cursor_next(Case::Present).status(),
        Status::Ok
    );
}

#[test]
fn valid_metadata_proof_transaction_extension_cursor_next_cases() {
    support::assert_untouched(
        "valid_metadata_proof_transaction_extension_cursor_next",
        valid_metadata_proof_transaction_extension_cursor_next,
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

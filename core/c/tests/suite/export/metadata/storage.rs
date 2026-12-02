//! The null and overlap cases of the exports in `c::metadata::storage`.

use c::metadata::query::MetadataStorageEntry;
use c::metadata::storage;
use c::slice::ByteSequenceExtent;
use c::status::Status;
use vectors::regression;

use crate::support::valid::Frame;
use crate::support::{self, Case, Observation, fixture};

/// Bytes of the output for the parts of a key.
const KEY_PART_BYTES: usize = 64;

/// Calls `bittensor_metal_metadata_storage_key_decode` in `case` on a valid frame: the pinned
/// metadata and the `System.Account` key of the zero account.
fn valid_metadata_storage_key_decode(case: Case) -> Observation {
    let mut frame = Frame::EMPTY;
    fixture::metadata(&mut frame);
    let names = MetadataStorageEntry {
        pallet_name: frame.hold(b"System"),
        entry_name: frame.hold(b"Account"),
    };
    frame.value(names);
    let row = regression::STORAGE_KEY.rows().next().unwrap();
    frame.input(&fixture::field(&row, "expected"));
    frame.output(KEY_PART_BYTES);
    frame.outputs::<usize>(4);
    frame.outputs::<ByteSequenceExtent>(1);
    frame.observe(case, |arguments| {
        // SAFETY: each argument is null or addresses a region of the frame that holds what its
        // parameter describes.
        unsafe {
            storage::bittensor_metal_metadata_storage_key_decode(
                arguments.get(0),
                arguments.get(1),
                arguments.get(2),
                arguments.get(3),
                arguments.get(4),
                arguments.get(5),
            )
        }
    })
}

#[test]
fn metadata_storage_key_decode_returns_ok_on_a_valid_frame() {
    assert_eq!(valid_metadata_storage_key_decode(Case::Present).status(), Status::Ok);
}

#[test]
fn valid_metadata_storage_key_decode_cases() {
    support::assert_untouched(
        "valid_metadata_storage_key_decode",
        valid_metadata_storage_key_decode,
        &[
            (Case::Null(0), Status::InvalidArgument),
            (Case::Null(1), Status::InvalidArgument),
            (Case::Null(2), Status::InvalidArgument),
            (Case::Null(3), Status::InvalidArgument),
            (Case::Null(4), Status::InvalidArgument),
            (Case::Null(5), Status::InvalidArgument),
            (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 3, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 4, onto: 5 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 0 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 1 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 2 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 3 }, Status::OverlappingRanges),
            (Case::Overlap { moved: 5, onto: 4 }, Status::OverlappingRanges),
        ],
    );
}

#[test]
fn metadata_storage_proof_verify_cases() {
    // SAFETY: `storage::bittensor_metal_metadata_storage_proof_verify` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "metadata_storage_proof_verify",
            storage::bittensor_metal_metadata_storage_proof_verify,
            &[3],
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
}

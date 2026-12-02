//! The null and overlap cases of the exports in `c::rpc::sequences::chain`.

use c::rpc::sequences;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn rpc_chain_get_block_result_decode_cases() {
    // SAFETY: `sequences::bittensor_metal_rpc_chain_get_block_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            "rpc_chain_get_block_result_decode",
            sequences::bittensor_metal_rpc_chain_get_block_result_decode,
            &[1, 2, 3, 4, 5],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 5 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 5 }, Status::OverlappingRanges),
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
}

#[test]
fn rpc_chain_get_header_result_decode_cases() {
    // SAFETY: `sequences::bittensor_metal_rpc_chain_get_header_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_chain_get_header_result_decode",
            sequences::bittensor_metal_rpc_chain_get_header_result_decode,
            &[1, 2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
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

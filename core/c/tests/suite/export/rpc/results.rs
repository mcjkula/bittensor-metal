//! The null and overlap cases of the exports in `c::rpc::results`.

use c::rpc::results;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn rpc_author_submit_and_watch_extrinsic_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_author_submit_and_watch_extrinsic_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_author_submit_and_watch_extrinsic_result_decode",
            results::bittensor_metal_rpc_author_submit_and_watch_extrinsic_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_author_submit_extrinsic_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_author_submit_extrinsic_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_author_submit_extrinsic_result_decode",
            results::bittensor_metal_rpc_author_submit_extrinsic_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_author_unwatch_extrinsic_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_author_unwatch_extrinsic_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_author_unwatch_extrinsic_result_decode",
            results::bittensor_metal_rpc_author_unwatch_extrinsic_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_chain_get_block_hash_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_chain_get_block_hash_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_chain_get_block_hash_result_decode",
            results::bittensor_metal_rpc_chain_get_block_hash_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_chain_get_finalized_head_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_chain_get_finalized_head_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_chain_get_finalized_head_result_decode",
            results::bittensor_metal_rpc_chain_get_finalized_head_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_chain_subscribe_finalized_heads_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_chain_subscribe_finalized_heads_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_chain_subscribe_finalized_heads_result_decode",
            results::bittensor_metal_rpc_chain_subscribe_finalized_heads_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_chain_unsubscribe_finalized_heads_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_chain_unsubscribe_finalized_heads_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_chain_unsubscribe_finalized_heads_result_decode",
            results::bittensor_metal_rpc_chain_unsubscribe_finalized_heads_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_metadata_at_version_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_metadata_at_version_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_metadata_at_version_result_decode",
            results::bittensor_metal_rpc_metadata_at_version_result_decode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_payment_query_info_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_payment_query_info_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_payment_query_info_result_decode",
            results::bittensor_metal_rpc_payment_query_info_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_call_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_state_call_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_state_call_result_decode",
            results::bittensor_metal_rpc_state_call_result_decode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_get_runtime_version_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_state_get_runtime_version_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_state_get_runtime_version_result_decode",
            results::bittensor_metal_rpc_state_get_runtime_version_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_state_get_storage_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_state_get_storage_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_state_get_storage_result_decode",
            results::bittensor_metal_rpc_state_get_storage_result_decode,
            &[1, 2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_system_account_next_index_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_system_account_next_index_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_system_account_next_index_result_decode",
            results::bittensor_metal_rpc_system_account_next_index_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_system_properties_result_decode_cases() {
    // SAFETY: `results::bittensor_metal_rpc_system_properties_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_system_properties_result_decode",
            results::bittensor_metal_rpc_system_properties_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

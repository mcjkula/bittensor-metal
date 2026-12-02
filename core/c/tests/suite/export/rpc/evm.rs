//! The null and overlap cases of the exports in `c::rpc::evm`.

use c::rpc::evm;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn rpc_eth_call_request_encode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_call_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_eth_call_request_encode",
            evm::bittensor_metal_rpc_eth_call_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_eth_call_result_decode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_call_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_eth_call_result_decode",
            evm::bittensor_metal_rpc_eth_call_result_decode,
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
fn rpc_eth_estimate_gas_request_encode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_estimate_gas_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_eth_estimate_gas_request_encode",
            evm::bittensor_metal_rpc_eth_estimate_gas_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_eth_estimate_gas_result_decode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_estimate_gas_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_eth_estimate_gas_result_decode",
            evm::bittensor_metal_rpc_eth_estimate_gas_result_decode,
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
fn rpc_eth_gas_price_request_encode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_gas_price_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "rpc_eth_gas_price_request_encode",
            evm::bittensor_metal_rpc_eth_gas_price_request_encode,
            &[1, 2],
            &[
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 2 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_eth_gas_price_result_decode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_gas_price_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_eth_gas_price_result_decode",
            evm::bittensor_metal_rpc_eth_gas_price_result_decode,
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
fn rpc_eth_get_transaction_count_request_encode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_get_transaction_count_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "rpc_eth_get_transaction_count_request_encode",
            evm::bittensor_metal_rpc_eth_get_transaction_count_request_encode,
            &[3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 4 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 3 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_eth_get_transaction_count_result_decode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_get_transaction_count_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_eth_get_transaction_count_result_decode",
            evm::bittensor_metal_rpc_eth_get_transaction_count_result_decode,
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
fn rpc_eth_send_raw_transaction_request_encode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_send_raw_transaction_request_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "rpc_eth_send_raw_transaction_request_encode",
            evm::bittensor_metal_rpc_eth_send_raw_transaction_request_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 3 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 3, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn rpc_eth_send_raw_transaction_result_decode_cases() {
    // SAFETY: `evm::bittensor_metal_rpc_eth_send_raw_transaction_result_decode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "rpc_eth_send_raw_transaction_result_decode",
            evm::bittensor_metal_rpc_eth_send_raw_transaction_result_decode,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

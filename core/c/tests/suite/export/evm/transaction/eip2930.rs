//! The null and overlap cases of the exports in `c::evm::transaction::eip2930`.

use c::evm::transaction;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn evm_eip2930_transaction_sign_cases() {
    // SAFETY: `transaction::bittensor_metal_evm_eip2930_transaction_sign` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "evm_eip2930_transaction_sign",
            transaction::bittensor_metal_evm_eip2930_transaction_sign,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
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
fn evm_eip2930_transaction_signed_encode_cases() {
    // SAFETY: `transaction::bittensor_metal_evm_eip2930_transaction_signed_encode` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _) -> _>(
            "evm_eip2930_transaction_signed_encode",
            transaction::bittensor_metal_evm_eip2930_transaction_signed_encode,
            &[2, 3],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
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
fn evm_eip2930_transaction_signing_hash_cases() {
    // SAFETY: `transaction::bittensor_metal_evm_eip2930_transaction_signing_hash` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_eip2930_transaction_signing_hash",
            transaction::bittensor_metal_evm_eip2930_transaction_signing_hash,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

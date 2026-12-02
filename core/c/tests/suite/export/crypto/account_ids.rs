//! The null and overlap cases of the exports in `c::crypto::account_ids`.

use c::crypto::account_ids;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn crypto_derivative_account_id_derive_cases() {
    // SAFETY: `account_ids::bittensor_metal_crypto_derivative_account_id_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_derivative_account_id_derive",
            account_ids::bittensor_metal_crypto_derivative_account_id_derive,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_multi_account_id_derive_cases() {
    // SAFETY: `account_ids::bittensor_metal_crypto_multi_account_id_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_multi_account_id_derive",
            account_ids::bittensor_metal_crypto_multi_account_id_derive,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

#[test]
fn crypto_pure_account_id_derive_cases() {
    // SAFETY: `account_ids::bittensor_metal_crypto_pure_account_id_derive` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "crypto_pure_account_id_derive",
            account_ids::bittensor_metal_crypto_pure_account_id_derive,
            &[4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Overlap { moved: 4, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 1 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 4, onto: 2 }, Status::OverlappingRanges),
            ],
        );
    }
}

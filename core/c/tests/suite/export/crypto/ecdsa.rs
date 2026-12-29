//! The null and overlap cases of the exports in `bittensor_c::crypto::ecdsa`.

use bittensor_c::crypto::ecdsa;
use bittensor_c::status::Status;

use crate::support::{self, Case};

#[test]
fn crypto_ecdsa_sign_cases() {
    // SAFETY: `ecdsa::bt_crypto_ecdsa_sign` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _) -> _>(
            "crypto_ecdsa_sign",
            ecdsa::bt_crypto_ecdsa_sign,
            &[2],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Overlap { moved: 2, onto: 0 }, Status::OverlappingRanges),
                (Case::Overlap { moved: 2, onto: 1 }, Status::OverlappingRanges),
            ],
        );
    }
}

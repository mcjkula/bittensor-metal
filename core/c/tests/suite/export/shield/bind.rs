//! The null cases of the exports in `c::shield::bind`, on the zero frame.

use c::shield::bind;
use c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_init_cases() {
    // SAFETY: `bind::bittensor_metal_shield_transaction_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _, _) -> _>(
            "shield_transaction_init",
            bind::bittensor_metal_shield_transaction_init,
            &[1, 2, 3, 4, 5],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
                (Case::Null(5), Status::InvalidArgument),
            ],
        );
    }
}

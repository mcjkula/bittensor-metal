//! The null cases of the exports in `bittensor_c::shield::bind`, on the zero frame.

use bittensor_c::shield::bind;
use bittensor_c::status::Status;

use crate::support::{self, Case};

#[test]
fn shield_transaction_init_cases() {
    // SAFETY: `bind::bt_shield_transaction_init` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _, _, _, _) -> _>(
            "shield_transaction_init",
            bind::bt_shield_transaction_init,
            &[1, 2, 3, 4],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Null(2), Status::InvalidArgument),
                (Case::Null(3), Status::InvalidArgument),
                (Case::Null(4), Status::InvalidArgument),
            ],
        );
    }
}

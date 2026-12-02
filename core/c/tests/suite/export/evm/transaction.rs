//! The null and overlap cases of the exports in `c::evm::transaction`.

use c::evm::transaction;
use c::status::Status;

use crate::support::{self, Case};

mod eip1559;
mod eip2930;
mod eip7702;
mod legacy;

#[test]
fn evm_transaction_sender_recover_cases() {
    // SAFETY: `transaction::bittensor_metal_evm_transaction_sender_recover` touches caller memory only through its arguments.
    unsafe {
        support::assert_export_untouched::<unsafe extern "C" fn(_, _) -> _>(
            "evm_transaction_sender_recover",
            transaction::bittensor_metal_evm_transaction_sender_recover,
            &[1],
            &[
                (Case::Null(0), Status::InvalidArgument),
                (Case::Null(1), Status::InvalidArgument),
                (Case::Overlap { moved: 1, onto: 0 }, Status::OverlappingRanges),
            ],
        );
    }
}

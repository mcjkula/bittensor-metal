//! The null and overlap cases of the exports in `bittensor_c::timelock`.

use bittensor_c::status::Status;
use bittensor_c::timelock;

use crate::support::{self, Case};

mod encryption;
mod weights;

#[test]
fn timelock_ciphertext_size_returns_invalid_argument_for_a_null_out_required() {
    // SAFETY: `bt_timelock_ciphertext_size` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bt_timelock_ciphertext_size,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn timelock_round_derive_returns_invalid_argument_for_a_null_out_round() {
    // SAFETY: `bt_timelock_round_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bt_timelock_round_derive,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn timelock_round_time_derive_returns_invalid_argument_for_a_null_out_unix_seconds() {
    // SAFETY: `bt_timelock_round_time_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bt_timelock_round_time_derive,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

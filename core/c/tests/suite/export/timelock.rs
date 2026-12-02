//! The null and overlap cases of the exports in `c::timelock`.

use c::status::Status;
use c::timelock;

use crate::support::{self, Case};

mod encryption;
mod weights;

#[test]
fn timelock_ciphertext_size_returns_invalid_argument_for_a_null_out_required() {
    // SAFETY: `bittensor_metal_timelock_ciphertext_size` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bittensor_metal_timelock_ciphertext_size,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn timelock_round_derive_returns_invalid_argument_for_a_null_out_round() {
    // SAFETY: `bittensor_metal_timelock_round_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bittensor_metal_timelock_round_derive,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

#[test]
fn timelock_round_time_derive_returns_invalid_argument_for_a_null_out_unix_seconds() {
    // SAFETY: `bittensor_metal_timelock_round_time_derive` touches caller memory only through its
    // arguments, as every export does, within a region of the frame, and the case names its
    // parameters.
    let observed = unsafe {
        support::observe::<unsafe extern "C" fn(_, _) -> _>(
            timelock::bittensor_metal_timelock_round_time_derive,
            &[1],
            Case::Null(1),
        )
    };
    assert_eq!(observed, support::untouched(Status::InvalidArgument));
}

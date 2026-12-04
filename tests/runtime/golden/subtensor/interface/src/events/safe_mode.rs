//! The events of the `SafeMode` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_safe_mode::pallet::exit_reason::ExitReason;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The events of the `SafeMode` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Entered` variant.
    Entered {
        /// The `until` field of this event.
        until: u32,
    },
    /// The upstream `Extended` variant.
    Extended {
        /// The `until` field of this event.
        until: u32,
    },
    /// The upstream `Exited` variant.
    Exited {
        /// The `reason` field of this event.
        reason: ExitReason,
    },
    /// The upstream `DepositPlaced` variant.
    DepositPlaced {
        /// The `account` field of this event.
        account: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `DepositReleased` variant.
    DepositReleased {
        /// The `account` field of this event.
        account: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `DepositSlashed` variant.
    DepositSlashed {
        /// The `account` field of this event.
        account: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `CannotDeposit` variant.
    CannotDeposit,
    /// The upstream `CannotRelease` variant.
    CannotRelease,
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => {
            let (until, rest) = fixed::scalar::<u32>(rest)?;
            Ok((Event::Entered { until }, rest))
        }
        1 => {
            let (until, rest) = fixed::scalar::<u32>(rest)?;
            Ok((Event::Extended { until }, rest))
        }
        2 => {
            let (reason, rest) = ExitReason::read(rest)?;
            Ok((Event::Exited { reason }, rest))
        }
        3 => {
            let (account, rest) = AccountId32::decode(rest)?;
            let (amount, rest) = TaoBalance::decode(rest)?;
            Ok((Event::DepositPlaced { account, amount }, rest))
        }
        4 => {
            let (account, rest) = AccountId32::decode(rest)?;
            let (amount, rest) = TaoBalance::decode(rest)?;
            Ok((Event::DepositReleased { account, amount }, rest))
        }
        5 => {
            let (account, rest) = AccountId32::decode(rest)?;
            let (amount, rest) = TaoBalance::decode(rest)?;
            Ok((Event::DepositSlashed { account, amount }, rest))
        }
        6 => Ok((Event::CannotDeposit, rest)),
        7 => Ok((Event::CannotRelease, rest)),
        _ => Err(DecodeError::InvalidTag),
    }
}

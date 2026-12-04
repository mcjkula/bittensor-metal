//! The events of the `Balances` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::frame_support::tokens::balance_status::BalanceStatus;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The events of the `Balances` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `Endowed` variant.
    Endowed {
        /// The `account` field of this event.
        account: AccountId32,
        /// The `free_balance` field of this event.
        free_balance: TaoBalance,
    },
    /// The upstream `DustLost` variant.
    DustLost {
        /// The `account` field of this event.
        account: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Transfer` variant.
    Transfer {
        /// The `from` field of this event.
        from: AccountId32,
        /// The `to` field of this event.
        to: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `BalanceSet` variant.
    BalanceSet {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `free` field of this event.
        free: TaoBalance,
    },
    /// The upstream `Reserved` variant.
    Reserved {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Unreserved` variant.
    Unreserved {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `ReserveRepatriated` variant.
    ReserveRepatriated {
        /// The `from` field of this event.
        from: AccountId32,
        /// The `to` field of this event.
        to: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
        /// The `destination_status` field of this event.
        destination_status: BalanceStatus,
    },
    /// The upstream `Deposit` variant.
    Deposit {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Withdraw` variant.
    Withdraw {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Slashed` variant.
    Slashed {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Minted` variant.
    Minted {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Burned` variant.
    Burned {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Suspended` variant.
    Suspended {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Restored` variant.
    Restored {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Upgraded` variant.
    Upgraded {
        /// The `who` field of this event.
        who: AccountId32,
    },
    /// The upstream `Issued` variant.
    Issued {
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Rescinded` variant.
    Rescinded {
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Locked` variant.
    Locked {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Unlocked` variant.
    Unlocked {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Frozen` variant.
    Frozen {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `Thawed` variant.
    Thawed {
        /// The `who` field of this event.
        who: AccountId32,
        /// The `amount` field of this event.
        amount: TaoBalance,
    },
    /// The upstream `TotalIssuanceForced` variant.
    TotalIssuanceForced {
        /// The `old` field of this event.
        old: TaoBalance,
        /// The `new` field of this event.
        new: TaoBalance,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        10 => read_10(rest),
        11 => read_11(rest),
        12 => read_12(rest),
        13 => read_13(rest),
        14 => read_14(rest),
        15 => read_15(rest),
        16 => read_16(rest),
        17 => read_17(rest),
        18 => read_18(rest),
        19 => read_19(rest),
        20 => read_20(rest),
        21 => read_21(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `Endowed`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (account, rest) = AccountId32::decode(rest)?;
    let (free_balance, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Endowed { account, free_balance }, rest))
}

/// Reads the fields of `DustLost`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (account, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::DustLost { account, amount }, rest))
}

/// Reads the fields of `Transfer`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (from, rest) = AccountId32::decode(rest)?;
    let (to, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Transfer { from, to, amount }, rest))
}

/// Reads the fields of `BalanceSet`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (free, rest) = TaoBalance::decode(rest)?;
    Ok((Event::BalanceSet { who, free }, rest))
}

/// Reads the fields of `Reserved`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Reserved { who, amount }, rest))
}

/// Reads the fields of `Unreserved`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Unreserved { who, amount }, rest))
}

/// Reads the fields of `ReserveRepatriated`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (from, rest) = AccountId32::decode(rest)?;
    let (to, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    let (destination_status, rest) = BalanceStatus::read(rest)?;
    Ok((Event::ReserveRepatriated { from, to, amount, destination_status }, rest))
}

/// Reads the fields of `Deposit`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Deposit { who, amount }, rest))
}

/// Reads the fields of `Withdraw`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Withdraw { who, amount }, rest))
}

/// Reads the fields of `Slashed`.
fn read_9(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Slashed { who, amount }, rest))
}

/// Reads the fields of `Minted`.
fn read_10(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Minted { who, amount }, rest))
}

/// Reads the fields of `Burned`.
fn read_11(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Burned { who, amount }, rest))
}

/// Reads the fields of `Suspended`.
fn read_12(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Suspended { who, amount }, rest))
}

/// Reads the fields of `Restored`.
fn read_13(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Restored { who, amount }, rest))
}

/// Reads the fields of `Upgraded`.
fn read_14(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    Ok((Event::Upgraded { who }, rest))
}

/// Reads the fields of `Issued`.
fn read_15(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Issued { amount }, rest))
}

/// Reads the fields of `Rescinded`.
fn read_16(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Rescinded { amount }, rest))
}

/// Reads the fields of `Locked`.
fn read_17(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Locked { who, amount }, rest))
}

/// Reads the fields of `Unlocked`.
fn read_18(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Unlocked { who, amount }, rest))
}

/// Reads the fields of `Frozen`.
fn read_19(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Frozen { who, amount }, rest))
}

/// Reads the fields of `Thawed`.
fn read_20(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (who, rest) = AccountId32::decode(rest)?;
    let (amount, rest) = TaoBalance::decode(rest)?;
    Ok((Event::Thawed { who, amount }, rest))
}

/// Reads the fields of `TotalIssuanceForced`.
fn read_21(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (old, rest) = TaoBalance::decode(rest)?;
    let (new, rest) = TaoBalance::decode(rest)?;
    Ok((Event::TotalIssuanceForced { old, new }, rest))
}

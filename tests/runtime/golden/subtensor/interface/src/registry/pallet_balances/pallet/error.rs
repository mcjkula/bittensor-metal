//! The type `Balances` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Balances` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `VestingBalance` variant.
    VestingBalance = 0,
    /// The upstream `LiquidityRestrictions` variant.
    LiquidityRestrictions = 1,
    /// The upstream `InsufficientBalance` variant.
    InsufficientBalance = 2,
    /// The upstream `ExistentialDeposit` variant.
    ExistentialDeposit = 3,
    /// The upstream `Expendability` variant.
    Expendability = 4,
    /// The upstream `ExistingVestingSchedule` variant.
    ExistingVestingSchedule = 5,
    /// The upstream `DeadAccount` variant.
    DeadAccount = 6,
    /// The upstream `TooManyReserves` variant.
    TooManyReserves = 7,
    /// The upstream `TooManyHolds` variant.
    TooManyHolds = 8,
    /// The upstream `TooManyFreezes` variant.
    TooManyFreezes = 9,
    /// The upstream `IssuanceDeactivated` variant.
    IssuanceDeactivated = 10,
    /// The upstream `DeltaZero` variant.
    DeltaZero = 11,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::VestingBalance,
            1 => Self::LiquidityRestrictions,
            2 => Self::InsufficientBalance,
            3 => Self::ExistentialDeposit,
            4 => Self::Expendability,
            5 => Self::ExistingVestingSchedule,
            6 => Self::DeadAccount,
            7 => Self::TooManyReserves,
            8 => Self::TooManyHolds,
            9 => Self::TooManyFreezes,
            10 => Self::IssuanceDeactivated,
            11 => Self::DeltaZero,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

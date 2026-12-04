//! The type `EVM` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `EVM` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `BalanceLow` variant.
    BalanceLow = 0,
    /// The upstream `FeeOverflow` variant.
    FeeOverflow = 1,
    /// The upstream `PaymentOverflow` variant.
    PaymentOverflow = 2,
    /// The upstream `WithdrawFailed` variant.
    InvalidWithdraw = 3,
    /// The upstream `GasPriceTooLow` variant.
    GasPriceTooLow = 4,
    /// The upstream `InvalidNonce` variant.
    InvalidNonce = 5,
    /// The upstream `GasLimitTooLow` variant.
    GasLimitTooLow = 6,
    /// The upstream `GasLimitTooHigh` variant.
    GasLimitTooHigh = 7,
    /// The upstream `InvalidChainId` variant.
    InvalidChainId = 8,
    /// The upstream `InvalidSignature` variant.
    InvalidSignature = 9,
    /// The upstream `Reentrancy` variant.
    Reentrancy = 10,
    /// The upstream `TransactionMustComeFromEOA` variant.
    TransactionMustComeFromEoa = 11,
    /// The upstream `Undefined` variant.
    Undefined = 12,
    /// The upstream `NotAllowed` variant.
    NotAllowed = 13,
    /// The upstream `CreateOriginNotAllowed` variant.
    CreateOriginNotAllowed = 14,
    /// The upstream `AuthorizationListTooLarge` variant.
    AuthorizationListTooLarge = 15,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::BalanceLow,
            1 => Self::FeeOverflow,
            2 => Self::PaymentOverflow,
            3 => Self::InvalidWithdraw,
            4 => Self::GasPriceTooLow,
            5 => Self::InvalidNonce,
            6 => Self::GasLimitTooLow,
            7 => Self::GasLimitTooHigh,
            8 => Self::InvalidChainId,
            9 => Self::InvalidSignature,
            10 => Self::Reentrancy,
            11 => Self::TransactionMustComeFromEoa,
            12 => Self::Undefined,
            13 => Self::NotAllowed,
            14 => Self::CreateOriginNotAllowed,
            15 => Self::AuthorizationListTooLarge,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

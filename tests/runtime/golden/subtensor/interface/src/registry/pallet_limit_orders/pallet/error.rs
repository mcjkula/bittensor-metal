//! The type `LimitOrders` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `LimitOrders` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `InvalidSignature` variant.
    InvalidSignature = 0,
    /// The upstream `OrderAlreadyProcessed` variant.
    OrderAlreadyProcessed = 1,
    /// The upstream `OrderCancelled` variant.
    OrderCancelled = 2,
    /// The upstream `OrderExpired` variant.
    OrderExpired = 3,
    /// The upstream `PriceConditionNotMet` variant.
    PriceConditionNotMet = 4,
    /// The upstream `Unauthorized` variant.
    Unauthorized = 5,
    /// The upstream `SwapReturnedZero` variant.
    SwapReturnedZero = 6,
    /// The upstream `RootNetUidNotAllowed` variant.
    RootNetUidNotAllowed = 7,
    /// The upstream `OrderNetUidMismatch` variant.
    OrderNetUidMismatch = 8,
    /// The upstream `LimitOrdersDisabled` variant.
    LimitOrdersDisabled = 9,
    /// The upstream `RelayerMissMatch` variant.
    RelayerMissMatch = 10,
    /// The upstream `PartialFillsNotEnabled` variant.
    PartialFillsNotEnabled = 11,
    /// The upstream `IncorrectPartialFillAmount` variant.
    IncorrectPartialFillAmount = 12,
    /// The upstream `RelayerRequiredForPartialFill` variant.
    RelayerRequiredForPartialFill = 13,
    /// The upstream `ChainIdMismatch` variant.
    ChainIdMismatch = 14,
    /// The upstream `PalletHotkeyNotRegistered` variant.
    PalletHotkeyNotRegistered = 15,
    /// The upstream `ArithmeticOverflow` variant.
    ArithmeticOverflow = 16,
    /// The upstream `DuplicateOrderInBatch` variant.
    DuplicateOrderInBatch = 17,
    /// The upstream `ZeroShareInBatch` variant.
    ZeroShareInBatch = 18,
    /// The upstream `NoLinkedOutput` variant.
    NoLinkedOutput = 19,
    /// The upstream `LinkedOutputSignerMismatch` variant.
    LinkedOutputSignerMismatch = 20,
    /// The upstream `LinkedOutputAssetMismatch` variant.
    LinkedOutputAssetMismatch = 21,
    /// The upstream `LinkedOutputExpired` variant.
    LinkedOutputExpired = 22,
    /// The upstream `LinkedAmountResolvedToZero` variant.
    LinkedAmountResolvedToZero = 23,
    /// The upstream `PartialFillNotSupportedForLinkedAmount` variant.
    PartialFillNotSupportedForLinkedAmount = 24,
    /// The upstream `PartialFillNotSupportedForProvider` variant.
    PartialFillNotSupportedForProvider = 25,
    /// The upstream `LinkedOutputNotPrunable` variant.
    LinkedOutputNotPrunable = 26,
    /// The upstream `OrderSignerFrozen` variant.
    OrderSignerFrozen = 27,
    /// The upstream `OrderNonceUsed` variant.
    OrderNonceUsed = 28,
    /// The upstream `OrderNotApproved` variant.
    OrderNotApproved = 29,
    /// The upstream `OrderBatchTooLarge` variant.
    OrderBatchTooLarge = 30,
    /// The upstream `InvalidAuthorizationMode` variant.
    InvalidAuthorizationMode = 31,
    /// The upstream `TooManyApprovedOrders` variant.
    TooManyApprovedOrders = 32,
    /// The upstream `OrderAccountMissing` variant.
    OrderAccountMissing = 33,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::InvalidSignature,
            1 => Self::OrderAlreadyProcessed,
            2 => Self::OrderCancelled,
            3 => Self::OrderExpired,
            4 => Self::PriceConditionNotMet,
            5 => Self::Unauthorized,
            6 => Self::SwapReturnedZero,
            7 => Self::RootNetUidNotAllowed,
            8 => Self::OrderNetUidMismatch,
            9 => Self::LimitOrdersDisabled,
            10 => Self::RelayerMissMatch,
            11 => Self::PartialFillsNotEnabled,
            12 => Self::IncorrectPartialFillAmount,
            13 => Self::RelayerRequiredForPartialFill,
            14 => Self::ChainIdMismatch,
            15 => Self::PalletHotkeyNotRegistered,
            16 => Self::ArithmeticOverflow,
            17 => Self::DuplicateOrderInBatch,
            18 => Self::ZeroShareInBatch,
            19 => Self::NoLinkedOutput,
            20 => Self::LinkedOutputSignerMismatch,
            21 => Self::LinkedOutputAssetMismatch,
            22 => Self::LinkedOutputExpired,
            23 => Self::LinkedAmountResolvedToZero,
            24 => Self::PartialFillNotSupportedForLinkedAmount,
            25 => Self::PartialFillNotSupportedForProvider,
            26 => Self::LinkedOutputNotPrunable,
            27 => Self::OrderSignerFrozen,
            28 => Self::OrderNonceUsed,
            29 => Self::OrderNotApproved,
            30 => Self::OrderBatchTooLarge,
            31 => Self::InvalidAuthorizationMode,
            32 => Self::TooManyApprovedOrders,
            33 => Self::OrderAccountMissing,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

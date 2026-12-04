//! The type `Proxy` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Proxy` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `TooMany` variant.
    TooMany = 0,
    /// The upstream `NotFound` variant.
    NotFound = 1,
    /// The upstream `NotProxy` variant.
    NotProxy = 2,
    /// The upstream `Unproxyable` variant.
    Unproxyable = 3,
    /// The upstream `Duplicate` variant.
    Duplicate = 4,
    /// The upstream `NoPermission` variant.
    NoPermission = 5,
    /// The upstream `Unannounced` variant.
    Unannounced = 6,
    /// The upstream `NoSelfProxy` variant.
    NoSelfProxy = 7,
    /// The upstream `AnnouncementDepositInvariantViolated` variant.
    AnnouncementDepositInvariantViolated = 8,
    /// The upstream `InvalidDerivedAccountId` variant.
    InvalidDerivedAccountId = 9,
    /// The upstream `AccountPolicyViolation` variant.
    AccountPolicyViolation = 10,
    /// The upstream `SafeDerivationFailed` variant.
    InvalidSafeDerivation = 11,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::TooMany,
            1 => Self::NotFound,
            2 => Self::NotProxy,
            3 => Self::Unproxyable,
            4 => Self::Duplicate,
            5 => Self::NoPermission,
            6 => Self::Unannounced,
            7 => Self::NoSelfProxy,
            8 => Self::AnnouncementDepositInvariantViolated,
            9 => Self::InvalidDerivedAccountId,
            10 => Self::AccountPolicyViolation,
            11 => Self::InvalidSafeDerivation,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

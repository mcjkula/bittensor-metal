//! The type `HashedAccounts` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `HashedAccounts` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `Disabled` variant.
    Disabled = 0,
    /// The upstream `UnsupportedDescriptor` variant.
    UnsupportedDescriptor = 1,
    /// The upstream `DescriptorMismatch` variant.
    DescriptorMismatch = 2,
    /// The upstream `NotRegistered` variant.
    NotRegistered = 3,
    /// The upstream `WrongGeneration` variant.
    InvalidGeneration = 4,
    /// The upstream `WrongCommitment` variant.
    InvalidCommitment = 5,
    /// The upstream `InvalidNextCommitment` variant.
    InvalidNextCommitment = 6,
    /// The upstream `GenerationExhausted` variant.
    GenerationExhausted = 7,
    /// The upstream `InvalidSignature` variant.
    InvalidSignature = 8,
    /// The upstream `AliasCollision` variant.
    AliasCollision = 9,
    /// The upstream `AuthenticationKindConflict` variant.
    AuthenticationKindConflict = 10,
    /// The upstream `InvalidDerivedAuthority` variant.
    InvalidDerivedAuthority = 11,
    /// The upstream `DerivedAuthorityTooComplex` variant.
    DerivedAuthorityTooComplex = 12,
    /// The upstream `RegistrationDepositTooHigh` variant.
    RegistrationDepositTooHigh = 13,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Disabled,
            1 => Self::UnsupportedDescriptor,
            2 => Self::DescriptorMismatch,
            3 => Self::NotRegistered,
            4 => Self::InvalidGeneration,
            5 => Self::InvalidCommitment,
            6 => Self::InvalidNextCommitment,
            7 => Self::GenerationExhausted,
            8 => Self::InvalidSignature,
            9 => Self::AliasCollision,
            10 => Self::AuthenticationKindConflict,
            11 => Self::InvalidDerivedAuthority,
            12 => Self::DerivedAuthorityTooComplex,
            13 => Self::RegistrationDepositTooHigh,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

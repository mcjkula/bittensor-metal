//! The type `AdminUtils` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `AdminUtils` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `SubnetDoesNotExist` variant.
    SubnetDoesNotExist = 0,
    /// The upstream `MaxValidatorsLargerThanMaxUIds` variant.
    MaxValidatorsLargerThanMaxUIds = 1,
    /// The upstream `MaxAllowedUIdsLessThanCurrentUIds` variant.
    MaxAllowedUIdsLessThanCurrentUIds = 2,
    /// The upstream `BondsMovingAverageMaxReached` variant.
    BondsMovingAverageMaxReached = 3,
    /// The upstream `NegativeSigmoidSteepness` variant.
    NegativeSigmoidSteepness = 4,
    /// The upstream `ValueNotInBounds` variant.
    ValueNotInBounds = 5,
    /// The upstream `MinAllowedUidsGreaterThanCurrentUids` variant.
    MinAllowedUidsGreaterThanCurrentUids = 6,
    /// The upstream `MinAllowedUidsGreaterThanMaxAllowedUids` variant.
    MinAllowedUidsGreaterThanMaxAllowedUids = 7,
    /// The upstream `MaxAllowedUidsLessThanMinAllowedUids` variant.
    MaxAllowedUidsLessThanMinAllowedUids = 8,
    /// The upstream `MaxAllowedUidsGreaterThanDefaultMaxAllowedUids` variant.
    MaxAllowedUidsGreaterThanDefaultMaxAllowedUids = 9,
    /// The upstream `InvalidValue` variant.
    InvalidValue = 10,
    /// The upstream `NotPermittedOnRootSubnet` variant.
    NotPermittedOnRootSubnet = 11,
    /// The upstream `POWRegistrationDisabled` variant.
    PowRegistrationDisabled = 12,
    /// The upstream `Deprecated` variant.
    Deprecated = 13,
    /// The upstream `CollateralLockShareTooHigh` variant.
    CollateralLockShareTooHigh = 14,
    /// The upstream `CollateralDrainRatioOutOfBounds` variant.
    CollateralDrainRatioOutOfBounds = 15,
    /// The upstream `GrandpaChangeDelayMustBeZero` variant.
    GrandpaChangeDelayMustBeZero = 16,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::SubnetDoesNotExist,
            1 => Self::MaxValidatorsLargerThanMaxUIds,
            2 => Self::MaxAllowedUIdsLessThanCurrentUIds,
            3 => Self::BondsMovingAverageMaxReached,
            4 => Self::NegativeSigmoidSteepness,
            5 => Self::ValueNotInBounds,
            6 => Self::MinAllowedUidsGreaterThanCurrentUids,
            7 => Self::MinAllowedUidsGreaterThanMaxAllowedUids,
            8 => Self::MaxAllowedUidsLessThanMinAllowedUids,
            9 => Self::MaxAllowedUidsGreaterThanDefaultMaxAllowedUids,
            10 => Self::InvalidValue,
            11 => Self::NotPermittedOnRootSubnet,
            12 => Self::PowRegistrationDisabled,
            13 => Self::Deprecated,
            14 => Self::CollateralLockShareTooHigh,
            15 => Self::CollateralDrainRatioOutOfBounds,
            16 => Self::GrandpaChangeDelayMustBeZero,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

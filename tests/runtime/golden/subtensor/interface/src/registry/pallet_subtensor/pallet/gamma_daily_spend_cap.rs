//! The type the field `bucket` of `pallet_subtensor::pallet::GammaDailySpendCap`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

/// Decodes the SCALE option at the start of the input.
pub(crate) fn read_optional(
    input: &[u8],
) -> Result<(Option<GammaDailySpendCap>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = GammaDailySpendCap::decode(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

/// The layout of the field `bucket` of `pallet_subtensor::pallet::GammaDailySpendCap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GammaDailySpendCapBucket {
    /// The field `field_0`, of type `subtensor_runtime_common::currency::GammaBalance`.
    pub field_0: GammaBalance,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<GammaDailySpendCapBucket>() == 16,
    "the C struct of the field `bucket` of `pallet_subtensor::pallet::GammaDailySpendCap` is 16 bytes"
);
const _: () = assert!(
    align_of::<GammaDailySpendCapBucket>() == 8,
    "the C struct of the field `bucket` of `pallet_subtensor::pallet::GammaDailySpendCap` is aligned to 8"
);

impl GammaDailySpendCapBucket {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = GammaBalance::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of `pallet_subtensor::pallet::GammaDailySpendCap`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GammaDailySpendCap {
    /// The field `cap`, of type `subtensor_runtime_common::currency::GammaBalance`.
    pub cap: GammaBalance,
    /// The field `bucket`, of type `(subtensor_runtime_common::currency::GammaBalance, u64)`.
    pub bucket: GammaDailySpendCapBucket,
}

const _: () = assert!(
    size_of::<GammaDailySpendCap>() == 24,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletGammaDailySpendCap` is 24 bytes"
);
const _: () = assert!(
    align_of::<GammaDailySpendCap>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletGammaDailySpendCap` is aligned to 8"
);

impl GammaDailySpendCap {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (cap, rest) = GammaBalance::decode(rest)?;
        let (bucket, rest) = GammaDailySpendCapBucket::decode(rest)?;
        Ok((Self { cap, bucket }, rest))
    }
}

//! The type `pallet_subtensor::staking::lock::LockState`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;

/// The layout of `pallet_subtensor::staking::lock::LockState`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Lock {
    /// The field `locked_mass`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub locked_mass: AlphaBalance,
    /// The field `conviction`, of type `substrate_fixed::FixedU128`.
    pub conviction: FixedU128,
    /// The field `last_update`, of type `u64`.
    pub last_update: u64,
}

const _: () = assert!(
    size_of::<Lock>() == 32,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingLockLock` is 32 bytes"
);
const _: () = assert!(
    align_of::<Lock>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorStakingLockLock` is aligned to 8"
);

impl Lock {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (locked_mass, rest) = AlphaBalance::decode(rest)?;
        let (conviction, rest) = FixedU128::decode(rest)?;
        let (last_update, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { locked_mass, conviction, last_update }, rest))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<Lock>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = Lock::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

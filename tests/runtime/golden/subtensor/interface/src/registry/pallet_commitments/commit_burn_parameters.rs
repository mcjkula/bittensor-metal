//! The type `pallet_commitments::CommitBurnParameters`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_commitments::CommitBurnParameters`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CommitBurnParameters {
    /// The field `enabled`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub enabled: u8,
    /// The field `burn`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub burn: TaoBalance,
    /// The field `min_burn`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub min_burn: TaoBalance,
    /// The field `max_burn`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub max_burn: TaoBalance,
    /// The field `half_life`, of type `u16`.
    pub half_life: u16,
    /// The field `increase_mult`, of type `substrate_fixed::FixedU128`.
    pub increase_mult: FixedU128,
    /// The field `last_update_block`, of type `u64`.
    pub last_update_block: u64,
}

const _: () = assert!(
    size_of::<CommitBurnParameters>() == 64,
    "`BittensorMetalNodeSubtensorPalletCommitmentsCommitBurnParameters` is 64 bytes"
);
const _: () = assert!(
    align_of::<CommitBurnParameters>() == 8,
    "`BittensorMetalNodeSubtensorPalletCommitmentsCommitBurnParameters` is aligned to 8"
);

impl CommitBurnParameters {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 51;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (enabled, rest) = fixed::boolean(rest)?;
        let (burn, rest) = TaoBalance::decode(rest)?;
        let (min_burn, rest) = TaoBalance::decode(rest)?;
        let (max_burn, rest) = TaoBalance::decode(rest)?;
        let (half_life, rest) = fixed::scalar::<u16>(rest)?;
        let (increase_mult, rest) = FixedU128::decode(rest)?;
        let (last_update_block, rest) = fixed::scalar::<u64>(rest)?;
        Ok((
            Self { enabled, burn, min_burn, max_burn, half_life, increase_mult, last_update_block },
            rest,
        ))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<CommitBurnParameters>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = CommitBurnParameters::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

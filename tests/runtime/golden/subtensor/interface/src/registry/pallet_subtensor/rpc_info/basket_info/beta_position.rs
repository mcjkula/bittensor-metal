//! The type `pallet_subtensor::rpc_info::basket_info::BetaPosition`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BetaPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaPosition {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `beta`, of type `u64`.
    pub beta: u64,
    /// The field `display_beta`, of type `substrate_fixed::FixedU128`.
    pub display_beta: FixedU128,
    /// The field `display_price`, of type `substrate_fixed::FixedU128`.
    pub display_price: FixedU128,
    /// The field `value_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub value_tao: TaoBalance,
    /// The field `spot_value_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub spot_value_tao: TaoBalance,
    /// The field `provisional`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub provisional: u8,
}

const _: () = assert!(
    size_of::<BetaPosition>() == 96,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBetaPosition` is 96 bytes"
);
const _: () = assert!(
    align_of::<BetaPosition>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBetaPosition` is aligned to 8"
);

impl BetaPosition {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 89;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (beta, rest) = fixed::scalar::<u64>(rest)?;
        let (display_beta, rest) = FixedU128::decode(rest)?;
        let (display_price, rest) = FixedU128::decode(rest)?;
        let (value_tao, rest) = TaoBalance::decode(rest)?;
        let (spot_value_tao, rest) = TaoBalance::decode(rest)?;
        let (provisional, rest) = fixed::boolean(rest)?;
        Ok((
            Self {
                hotkey,
                beta,
                display_beta,
                display_price,
                value_tao,
                spot_value_tao,
                provisional,
            },
            rest,
        ))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<BetaPosition>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = BetaPosition::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

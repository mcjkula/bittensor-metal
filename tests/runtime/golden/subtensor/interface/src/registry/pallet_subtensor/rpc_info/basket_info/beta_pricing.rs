//! The type `pallet_subtensor::rpc_info::basket_info::BetaPricing`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BetaPricing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaPricing {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `spot_price`, of type `substrate_fixed::FixedU128`.
    pub spot_price: FixedU128,
    /// The field `display_price`, of type `substrate_fixed::FixedU128`.
    pub display_price: FixedU128,
    /// The field `stake_price`, of type `substrate_fixed::FixedU128`.
    pub stake_price: FixedU128,
    /// The field `staker_yield`, of type `substrate_fixed::FixedU128`.
    pub staker_yield: FixedU128,
    /// The field `staker_twr`, of type `substrate_fixed::FixedU128`.
    pub staker_twr: FixedU128,
    /// The field `bag_index`, of type `substrate_fixed::FixedU128`.
    pub bag_index: FixedU128,
    /// The field `stake_index`, of type `substrate_fixed::FixedU128`.
    pub stake_index: FixedU128,
    /// The field `first_block`, of type `u64`.
    pub first_block: u64,
    /// The field `provisional`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub provisional: u8,
    /// The field `spot_nav_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub spot_nav_tao: TaoBalance,
    /// The field `shares`, of type `u64`.
    pub shares: u64,
    /// The field `display_shares`, of type `substrate_fixed::FixedU128`.
    pub display_shares: FixedU128,
}

const _: () = assert!(
    size_of::<BetaPricing>() == 192,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBetaPricing` is 192 bytes"
);
const _: () = assert!(
    align_of::<BetaPricing>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBetaPricing` is aligned to 8"
);

impl BetaPricing {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 185;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (spot_price, rest) = FixedU128::decode(rest)?;
        let (display_price, rest) = FixedU128::decode(rest)?;
        let (stake_price, rest) = FixedU128::decode(rest)?;
        let (staker_yield, rest) = FixedU128::decode(rest)?;
        let (staker_twr, rest) = FixedU128::decode(rest)?;
        let (bag_index, rest) = FixedU128::decode(rest)?;
        let (stake_index, rest) = FixedU128::decode(rest)?;
        let (first_block, rest) = fixed::scalar::<u64>(rest)?;
        let (provisional, rest) = fixed::boolean(rest)?;
        let (spot_nav_tao, rest) = TaoBalance::decode(rest)?;
        let (shares, rest) = fixed::scalar::<u64>(rest)?;
        let (display_shares, rest) = FixedU128::decode(rest)?;
        Ok((
            Self {
                hotkey,
                spot_price,
                display_price,
                stake_price,
                staker_yield,
                staker_twr,
                bag_index,
                stake_index,
                first_block,
                provisional,
                spot_nav_tao,
                shares,
                display_shares,
            },
            rest,
        ))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<BetaPricing>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = BetaPricing::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

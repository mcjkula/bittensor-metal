//! The type `pallet_subtensor::rpc_info::basket_info::BasketPosition`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BasketPosition`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BasketPosition {
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
    /// The field `beta`, of type `u64`.
    pub beta: u64,
    /// The field `beta_total`, of type `u64`.
    pub beta_total: u64,
    /// The field `nav_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub nav_tao: TaoBalance,
    /// The field `value_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub value_tao: TaoBalance,
    /// The field `spot_value_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub spot_value_tao: TaoBalance,
}

const _: () = assert!(
    size_of::<BasketPosition>() == 72,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketPosition` is 72 bytes"
);
const _: () = assert!(
    align_of::<BasketPosition>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketPosition` is aligned to 8"
);

impl BasketPosition {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 72;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (hotkey, rest) = AccountId32::decode(rest)?;
        let (beta, rest) = fixed::scalar::<u64>(rest)?;
        let (beta_total, rest) = fixed::scalar::<u64>(rest)?;
        let (nav_tao, rest) = TaoBalance::decode(rest)?;
        let (value_tao, rest) = TaoBalance::decode(rest)?;
        let (spot_value_tao, rest) = TaoBalance::decode(rest)?;
        Ok((Self { hotkey, beta, beta_total, nav_tao, value_tao, spot_value_tao }, rest))
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<BasketPosition>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = BasketPosition::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

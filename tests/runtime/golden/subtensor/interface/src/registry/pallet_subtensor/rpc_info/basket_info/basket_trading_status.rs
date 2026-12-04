//! The type `pallet_subtensor::rpc_info::basket_info::BasketTradingStatus`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BasketTradingStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BasketTradingStatus {
    /// The field `enabled`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub enabled: u8,
    /// The field `frozen`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub frozen: u8,
    /// The field `refill_blocks`, of type `u64`.
    pub refill_blocks: u64,
    /// The field `tao_available`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub tao_available: TaoBalance,
    /// The field `budget_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub budget_tao: TaoBalance,
}

const _: () = assert!(
    size_of::<BasketTradingStatus>() == 32,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketTradingStatus` is 32 bytes"
);
const _: () = assert!(
    align_of::<BasketTradingStatus>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketTradingStatus` is aligned to 8"
);

impl BasketTradingStatus {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 26;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (enabled, rest) = fixed::boolean(rest)?;
        let (frozen, rest) = fixed::boolean(rest)?;
        let (refill_blocks, rest) = fixed::scalar::<u64>(rest)?;
        let (tao_available, rest) = TaoBalance::decode(rest)?;
        let (budget_tao, rest) = TaoBalance::decode(rest)?;
        Ok((Self { enabled, frozen, refill_blocks, tao_available, budget_tao }, rest))
    }
}

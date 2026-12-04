//! The type `pallet_subtensor::rpc_info::basket_info::BasketHolding`.

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of `pallet_subtensor::rpc_info::basket_info::BasketHolding`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BasketHolding {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `alpha`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub alpha: AlphaBalance,
    /// The field `spot_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub spot_tao: TaoBalance,
    /// The field `realizable_tao`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub realizable_tao: TaoBalance,
}

const _: () = assert!(
    size_of::<BasketHolding>() == 32,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketHolding` is 32 bytes"
);
const _: () = assert!(
    align_of::<BasketHolding>() == 8,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoBasketInfoBasketHolding` is aligned to 8"
);

impl BasketHolding {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 26;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (netuid, rest) = NetUid::decode(rest)?;
        let (alpha, rest) = AlphaBalance::decode(rest)?;
        let (spot_tao, rest) = TaoBalance::decode(rest)?;
        let (realizable_tao, rest) = TaoBalance::decode(rest)?;
        Ok((Self { netuid, alpha, spot_tao, realizable_tao }, rest))
    }
}

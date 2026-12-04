//! The type `pallet_subtensor::rpc_info::basket_info::BasketHolding`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::basket_holding::BasketHolding;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fixed C representation of `pallet_subtensor::rpc_info::basket_info::BasketHolding` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BasketHoldingRecord {
    /// The C field `netuid` of this record.
    pub netuid: NetUid,
    /// The initialized bytes of this C layout gap.
    pub padding_before_alpha: [u8; 6],
    /// The C field `alpha` of this record.
    pub alpha: AlphaBalance,
    /// The C field `spot_tao` of this record.
    pub spot_tao: TaoBalance,
    /// The C field `realizable_tao` of this record.
    pub realizable_tao: TaoBalance,
}

const _: () = assert!(
    size_of::<BasketHoldingRecord>() == 32 && align_of::<BasketHoldingRecord>() == 8,
    "every output byte is initialized"
);

impl From<BasketHolding> for BasketHoldingRecord {
    fn from(value: BasketHolding) -> Self {
        Self {
            netuid: value.netuid,
            padding_before_alpha: [0; 6],
            alpha: value.alpha,
            spot_tao: value.spot_tao,
            realizable_tao: value.realizable_tao,
        }
    }
}

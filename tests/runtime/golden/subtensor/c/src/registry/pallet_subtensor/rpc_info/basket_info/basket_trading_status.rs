//! The type `pallet_subtensor::rpc_info::basket_info::BasketTradingStatus`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::basket_trading_status::BasketTradingStatus;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C representation of `pallet_subtensor::rpc_info::basket_info::BasketTradingStatus`
/// with initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BasketTradingStatusRecord {
    /// The C field `enabled` of this record.
    pub enabled: u8,
    /// The C field `frozen` of this record.
    pub frozen: u8,
    /// The initialized bytes of this C layout gap.
    pub padding_before_refill_blocks: [u8; 6],
    /// The C field `refill_blocks` of this record.
    pub refill_blocks: u64,
    /// The C field `tao_available` of this record.
    pub tao_available: TaoBalance,
    /// The C field `budget_tao` of this record.
    pub budget_tao: TaoBalance,
}

const _: () = assert!(
    size_of::<BasketTradingStatusRecord>() == 32 && align_of::<BasketTradingStatusRecord>() == 8,
    "every output byte is initialized"
);

impl From<BasketTradingStatus> for BasketTradingStatusRecord {
    fn from(value: BasketTradingStatus) -> Self {
        Self {
            enabled: value.enabled,
            frozen: value.frozen,
            padding_before_refill_blocks: [0; 6],
            refill_blocks: value.refill_blocks,
            tao_available: value.tao_available,
            budget_tao: value.budget_tao,
        }
    }
}

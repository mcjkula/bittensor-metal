//! The type `pallet_subtensor.rpc_info.basket_info.BasketSummary`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::basket_summary::BasketSummary;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::sequence::Cursor;

/// The fixed C fields of the `BasketSummaryRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BasketSummaryRecord {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `nav_tao` field of this event.
    pub nav_tao: TaoBalance,
    /// The `spot_nav_tao` field of this event.
    pub spot_nav_tao: TaoBalance,
    /// The `shares` field of this event.
    pub shares: u64,
    /// The `deposited_tao` field of this event.
    pub deposited_tao: TaoBalance,
    /// The `redeemed_tao` field of this event.
    pub redeemed_tao: TaoBalance,
    /// The `holdings` field of this event.
    pub holdings: Cursor<796>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<BasketSummaryRecord>() == if size_of::<usize>() == 4 { 96 } else { 112 }
        && align_of::<BasketSummaryRecord>() == 8,
    "the initialized payload"
);

impl From<BasketSummary<'_>> for BasketSummaryRecord {
    fn from(decoded: BasketSummary<'_>) -> Self {
        let BasketSummary {
            hotkey,
            nav_tao,
            spot_nav_tao,
            shares,
            deposited_tao,
            redeemed_tao,
            holdings,
        } = decoded;
        Self {
            hotkey,
            nav_tao,
            spot_nav_tao,
            shares,
            deposited_tao,
            redeemed_tao,
            holdings: Cursor::<796>::start_counted(&holdings.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}

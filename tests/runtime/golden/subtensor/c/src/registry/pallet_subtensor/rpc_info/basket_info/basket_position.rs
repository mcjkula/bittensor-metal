//! The type `pallet_subtensor::rpc_info::basket_info::BasketPosition`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::basket_position::BasketPosition;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The C representation of an optional
/// `pallet_subtensor::rpc_info::basket_info::BasketPosition`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalBasketPosition {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: BasketPosition,
}

const _: () = assert!(
    size_of::<OptionalBasketPosition>() == 80 && align_of::<OptionalBasketPosition>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<BasketPosition>> for OptionalBasketPosition {
    fn from(value: Option<BasketPosition>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                BasketPosition {
                    hotkey: AccountId32 { value: [0; 32] },
                    beta: 0,
                    beta_total: 0,
                    nav_tao: TaoBalance { value: 0 },
                    value_tao: TaoBalance { value: 0 },
                    spot_value_tao: TaoBalance { value: 0 },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

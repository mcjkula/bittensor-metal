//! The type `pallet_subtensor::rpc_info::basket_info::BetaPosition`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::beta_position::BetaPosition;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C representation of `pallet_subtensor::rpc_info::basket_info::BetaPosition` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaPositionRecord {
    /// The C field `hotkey` of this record.
    pub hotkey: AccountId32,
    /// The C field `beta` of this record.
    pub beta: u64,
    /// The C field `display_beta` of this record.
    pub display_beta: FixedU128,
    /// The C field `display_price` of this record.
    pub display_price: FixedU128,
    /// The C field `value_tao` of this record.
    pub value_tao: TaoBalance,
    /// The C field `spot_value_tao` of this record.
    pub spot_value_tao: TaoBalance,
    /// The C field `provisional` of this record.
    pub provisional: u8,
    /// The initialized bytes of this C layout gap.
    pub tail_padding: [u8; 7],
}

const _: () = assert!(
    size_of::<BetaPositionRecord>() == 96 && align_of::<BetaPositionRecord>() == 8,
    "every output byte is initialized"
);

impl From<BetaPosition> for BetaPositionRecord {
    fn from(value: BetaPosition) -> Self {
        Self {
            hotkey: value.hotkey,
            beta: value.beta,
            display_beta: value.display_beta,
            display_price: value.display_price,
            value_tao: value.value_tao,
            spot_value_tao: value.spot_value_tao,
            provisional: value.provisional,
            tail_padding: [0; 7],
        }
    }
}

/// The C representation of an optional `pallet_subtensor::rpc_info::basket_info::BetaPosition`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalBetaPosition {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: BetaPositionRecord,
}

const _: () = assert!(
    size_of::<OptionalBetaPosition>() == 104 && align_of::<OptionalBetaPosition>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<BetaPosition>> for OptionalBetaPosition {
    fn from(value: Option<BetaPosition>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                BetaPosition {
                    hotkey: AccountId32 { value: [0; 32] },
                    beta: 0,
                    display_beta: FixedU128 { bits: [0; 16] },
                    display_price: FixedU128 { bits: [0; 16] },
                    value_tao: TaoBalance { value: 0 },
                    spot_value_tao: TaoBalance { value: 0 },
                    provisional: 0,
                },
            ),
        };
        Self { kind, padding: [0; 7], value: BetaPositionRecord::from(value) }
    }
}

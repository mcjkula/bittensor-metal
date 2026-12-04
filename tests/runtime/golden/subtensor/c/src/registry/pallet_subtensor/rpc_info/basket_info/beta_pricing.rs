//! The type `pallet_subtensor::rpc_info::basket_info::BetaPricing`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::beta_pricing::BetaPricing;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C representation of `pallet_subtensor::rpc_info::basket_info::BetaPricing` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaPricingRecord {
    /// The C field `hotkey` of this record.
    pub hotkey: AccountId32,
    /// The C field `spot_price` of this record.
    pub spot_price: FixedU128,
    /// The C field `display_price` of this record.
    pub display_price: FixedU128,
    /// The C field `stake_price` of this record.
    pub stake_price: FixedU128,
    /// The C field `staker_yield` of this record.
    pub staker_yield: FixedU128,
    /// The C field `staker_twr` of this record.
    pub staker_twr: FixedU128,
    /// The C field `bag_index` of this record.
    pub bag_index: FixedU128,
    /// The C field `stake_index` of this record.
    pub stake_index: FixedU128,
    /// The C field `first_block` of this record.
    pub first_block: u64,
    /// The C field `provisional` of this record.
    pub provisional: u8,
    /// The initialized bytes of this C layout gap.
    pub padding_before_spot_nav_tao: [u8; 7],
    /// The C field `spot_nav_tao` of this record.
    pub spot_nav_tao: TaoBalance,
    /// The C field `shares` of this record.
    pub shares: u64,
    /// The C field `display_shares` of this record.
    pub display_shares: FixedU128,
}

const _: () = assert!(
    size_of::<BetaPricingRecord>() == 192 && align_of::<BetaPricingRecord>() == 8,
    "every output byte is initialized"
);

impl From<BetaPricing> for BetaPricingRecord {
    fn from(value: BetaPricing) -> Self {
        Self {
            hotkey: value.hotkey,
            spot_price: value.spot_price,
            display_price: value.display_price,
            stake_price: value.stake_price,
            staker_yield: value.staker_yield,
            staker_twr: value.staker_twr,
            bag_index: value.bag_index,
            stake_index: value.stake_index,
            first_block: value.first_block,
            provisional: value.provisional,
            padding_before_spot_nav_tao: [0; 7],
            spot_nav_tao: value.spot_nav_tao,
            shares: value.shares,
            display_shares: value.display_shares,
        }
    }
}

/// The C representation of an optional `pallet_subtensor::rpc_info::basket_info::BetaPricing`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalBetaPricing {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: BetaPricingRecord,
}

const _: () = assert!(
    size_of::<OptionalBetaPricing>() == 200 && align_of::<OptionalBetaPricing>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<BetaPricing>> for OptionalBetaPricing {
    fn from(value: Option<BetaPricing>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                BetaPricing {
                    hotkey: AccountId32 { value: [0; 32] },
                    spot_price: FixedU128 { bits: [0; 16] },
                    display_price: FixedU128 { bits: [0; 16] },
                    stake_price: FixedU128 { bits: [0; 16] },
                    staker_yield: FixedU128 { bits: [0; 16] },
                    staker_twr: FixedU128 { bits: [0; 16] },
                    bag_index: FixedU128 { bits: [0; 16] },
                    stake_index: FixedU128 { bits: [0; 16] },
                    first_block: 0,
                    provisional: 0,
                    spot_nav_tao: TaoBalance { value: 0 },
                    shares: 0,
                    display_shares: FixedU128 { bits: [0; 16] },
                },
            ),
        };
        Self { kind, padding: [0; 7], value: BetaPricingRecord::from(value) }
    }
}

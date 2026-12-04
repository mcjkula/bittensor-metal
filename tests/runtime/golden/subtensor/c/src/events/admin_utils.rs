//! The events of the `AdminUtils` pallet.

use core::ptr::NonNull;

use c::slice::Slice;
use c::status::Status;
use runtime_interface::events::admin_utils::{self, Event};

use crate::events::admin_utils::alternatives_0::{
    BasketConcentrationCapSet, BasketTradingToggled, BondsResetToggled, BurnHalfLifeSet,
    BurnIncreaseMultSet, CollateralDrainRatioSet, CollateralLockShareSet, PrecompileUpdated,
    SubnetEmissionEnabledSet, Yuma3EnableToggled,
};
use crate::events::admin_utils::alternatives_1::{
    BasketClaimDustSet, BasketDailyTurnoverCapSet, BasketLiquidityCapSet, BasketMinTradeTaoSet,
    BasketTradingFrozenSet, GammaEnabledSet, HashedAccountRegistrationDepositSet,
    HashedAccountsToggled, SubnetGammaEnabledSet, TaoUsdPriceOracleSet,
};
use crate::events::admin_utils::alternatives_2::{
    BasketTradeMaxSlippageBpsSet, BasketTradePriceReferenceSet, BasketTradeRefillBlocksSet,
    CommitBurnConfigSet, SubnetEmissionWeightsRateLimitSet, SubnetGammaEmissionWhitelistedSet,
};
use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::{decode, status};

mod alternatives_0;
mod alternatives_1;
mod alternatives_2;

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
union Payload {
    /// The `PrecompileUpdated` payload.
    precompile_updated: PrecompileUpdated,
    /// The `Yuma3EnableToggled` payload.
    yuma3_enable_toggled: Yuma3EnableToggled,
    /// The `BondsResetToggled` payload.
    bonds_reset_toggled: BondsResetToggled,
    /// The `BurnHalfLifeSet` payload.
    burn_half_life_set: BurnHalfLifeSet,
    /// The `BurnIncreaseMultSet` payload.
    burn_increase_mult_set: BurnIncreaseMultSet,
    /// The `SubnetEmissionEnabledSet` payload.
    subnet_emission_enabled_set: SubnetEmissionEnabledSet,
    /// The `CollateralLockShareSet` payload.
    collateral_lock_share_set: CollateralLockShareSet,
    /// The `CollateralDrainRatioSet` payload.
    collateral_drain_ratio_set: CollateralDrainRatioSet,
    /// The `BasketConcentrationCapSet` payload.
    basket_concentration_cap_set: BasketConcentrationCapSet,
    /// The `BasketTradingToggled` payload.
    basket_trading_toggled: BasketTradingToggled,
    /// The `BasketTradingFrozenSet` payload.
    basket_trading_frozen_set: BasketTradingFrozenSet,
    /// The `BasketDailyTurnoverCapSet` payload.
    basket_daily_turnover_cap_set: BasketDailyTurnoverCapSet,
    /// The `BasketLiquidityCapSet` payload.
    basket_liquidity_cap_set: BasketLiquidityCapSet,
    /// The `BasketClaimDustSet` payload.
    basket_claim_dust_set: BasketClaimDustSet,
    /// The `BasketMinTradeTaoSet` payload.
    basket_min_trade_tao_set: BasketMinTradeTaoSet,
    /// The `HashedAccountsToggled` payload.
    hashed_accounts_toggled: HashedAccountsToggled,
    /// The `TaoUsdPriceOracleSet` payload.
    tao_usd_price_oracle_set: TaoUsdPriceOracleSet,
    /// The `SubnetGammaEnabledSet` payload.
    subnet_gamma_enabled_set: SubnetGammaEnabledSet,
    /// The `GammaEnabledSet` payload.
    gamma_enabled_set: GammaEnabledSet,
    /// The `HashedAccountRegistrationDepositSet` payload.
    hashed_account_registration_deposit_set: HashedAccountRegistrationDepositSet,
    /// The `SubnetGammaEmissionWhitelistedSet` payload.
    subnet_gamma_emission_whitelisted_set: SubnetGammaEmissionWhitelistedSet,
    /// The `BasketTradeMaxSlippageBpsSet` payload.
    basket_trade_max_slippage_bps_set: BasketTradeMaxSlippageBpsSet,
    /// The `BasketTradeRefillBlocksSet` payload.
    basket_trade_refill_blocks_set: BasketTradeRefillBlocksSet,
    /// The `BasketTradePriceReferenceSet` payload.
    basket_trade_price_reference_set: BasketTradePriceReferenceSet,
    /// The `SubnetEmissionWeightsRateLimitSet` payload.
    subnet_emission_weights_rate_limit_set: SubnetEmissionWeightsRateLimitSet,
    /// The `CommitBurnConfigSet` payload.
    commit_burn_config_set: CommitBurnConfigSet,
    /// The initialized storage for the fieldless variants.
    inactive: [u8; 40],
}

const _: () = assert!(
    size_of::<Payload>() == 40 && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct EventRecord {
    /// The SCALE variant index.
    kind: u8,
    /// The initialized bytes before the payload.
    padding: [u8; 7],
    /// The selected variant payload.
    value: Payload,
}

const _: () = assert!(
    size_of::<EventRecord>() == 48
        && align_of::<EventRecord>() == 8
        && core::mem::offset_of!(EventRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<Event> for EventRecord {
    #[expect(
        clippy::too_many_lines,
        reason = "one arm for each runtime_interface::events::admin_utils::Event variant"
    )]
    fn from(event: Event) -> Self {
        let (kind, value) = match event {
            Event::PrecompileUpdated { precompile_id, enabled } => (
                0,
                Payload {
                    precompile_updated: PrecompileUpdated {
                        precompile_id,
                        enabled,
                        padding: [0; 38],
                    },
                },
            ),
            Event::Yuma3EnableToggled { netuid, enabled } => (
                1,
                Payload {
                    yuma3_enable_toggled: Yuma3EnableToggled { netuid, enabled, padding: [0; 37] },
                },
            ),
            Event::BondsResetToggled { netuid, enabled } => (
                2,
                Payload {
                    bonds_reset_toggled: BondsResetToggled { netuid, enabled, padding: [0; 37] },
                },
            ),
            Event::BurnHalfLifeSet { netuid, burn_half_life } => (
                3,
                Payload {
                    burn_half_life_set: BurnHalfLifeSet {
                        netuid,
                        burn_half_life,
                        padding: [0; 36],
                    },
                },
            ),
            Event::BurnIncreaseMultSet { netuid, burn_increase_mult } => (
                4,
                Payload {
                    burn_increase_mult_set: BurnIncreaseMultSet {
                        netuid,
                        burn_increase_mult,
                        padding: [0; 22],
                    },
                },
            ),
            Event::SubnetEmissionEnabledSet { netuid, enabled } => (
                5,
                Payload {
                    subnet_emission_enabled_set: SubnetEmissionEnabledSet {
                        netuid,
                        enabled,
                        padding: [0; 37],
                    },
                },
            ),
            Event::CollateralLockShareSet { netuid, lock_share } => (
                6,
                Payload {
                    collateral_lock_share_set: CollateralLockShareSet {
                        netuid,
                        lock_share,
                        padding: [0; 36],
                    },
                },
            ),
            Event::CollateralDrainRatioSet { netuid, drain_ratio } => (
                7,
                Payload {
                    collateral_drain_ratio_set: CollateralDrainRatioSet {
                        netuid,
                        drain_ratio,
                        padding: [0; 22],
                    },
                },
            ),
            Event::BasketConcentrationCapSet { cap } => (
                8,
                Payload {
                    basket_concentration_cap_set: BasketConcentrationCapSet {
                        cap,
                        padding: [0; 38],
                    },
                },
            ),
            Event::BasketTradingToggled { enabled } => (
                9,
                Payload {
                    basket_trading_toggled: BasketTradingToggled { enabled, padding: [0; 39] },
                },
            ),
            Event::BasketTradingFrozenSet { hotkey, frozen } => (
                10,
                Payload {
                    basket_trading_frozen_set: BasketTradingFrozenSet {
                        hotkey,
                        frozen,
                        padding: [0; 7],
                    },
                },
            ),
            Event::BasketDailyTurnoverCapSet { cap } => (
                11,
                Payload {
                    basket_daily_turnover_cap_set: BasketDailyTurnoverCapSet {
                        cap,
                        padding: [0; 38],
                    },
                },
            ),
            Event::BasketLiquidityCapSet { cap } => (
                12,
                Payload {
                    basket_liquidity_cap_set: BasketLiquidityCapSet { cap, padding: [0; 38] },
                },
            ),
            Event::BasketClaimDustSet { row_cap_rao, row_bps, slice_rao, forfeit_cap_rao } => (
                13,
                Payload {
                    basket_claim_dust_set: BasketClaimDustSet {
                        row_cap_rao,
                        row_bps,
                        padding_slice_rao: [0; 6],
                        slice_rao,
                        forfeit_cap_rao,
                        padding: [0; 8],
                    },
                },
            ),
            Event::BasketMinTradeTaoSet { min_trade_rao } => (
                14,
                Payload {
                    basket_min_trade_tao_set: BasketMinTradeTaoSet {
                        min_trade_rao,
                        padding: [0; 32],
                    },
                },
            ),
            Event::HashedAccountsToggled { enabled } => (
                15,
                Payload {
                    hashed_accounts_toggled: HashedAccountsToggled { enabled, padding: [0; 39] },
                },
            ),
            Event::TaoUsdPriceOracleSet { oracle } => (
                16,
                Payload {
                    tao_usd_price_oracle_set: TaoUsdPriceOracleSet {
                        oracle: OptionalAccountId32::from(oracle),
                        padding: [0; 7],
                    },
                },
            ),
            Event::SubnetGammaEnabledSet { netuid, enabled } => (
                17,
                Payload {
                    subnet_gamma_enabled_set: SubnetGammaEnabledSet {
                        netuid,
                        enabled,
                        padding: [0; 37],
                    },
                },
            ),
            Event::GammaEnabledSet { enabled } => {
                (18, Payload { gamma_enabled_set: GammaEnabledSet { enabled, padding: [0; 39] } })
            }
            Event::HashedAccountRegistrationDepositSet { value } => {
                (
                    19,
                    Payload {
                        hashed_account_registration_deposit_set:
                            HashedAccountRegistrationDepositSet { value, padding: [0; 32] },
                    },
                )
            }
            Event::SubnetGammaEmissionWhitelistedSet { netuid, whitelisted } => (
                20,
                Payload {
                    subnet_gamma_emission_whitelisted_set: SubnetGammaEmissionWhitelistedSet {
                        netuid,
                        whitelisted,
                        padding: [0; 37],
                    },
                },
            ),
            Event::BasketTradeMaxSlippageBpsSet { bps } => (
                21,
                Payload {
                    basket_trade_max_slippage_bps_set: BasketTradeMaxSlippageBpsSet {
                        bps,
                        padding: [0; 38],
                    },
                },
            ),
            Event::BasketTradeRefillBlocksSet { blocks } => (
                22,
                Payload {
                    basket_trade_refill_blocks_set: BasketTradeRefillBlocksSet {
                        blocks,
                        padding: [0; 32],
                    },
                },
            ),
            Event::BasketTradePriceReferenceSet { reference } => (
                23,
                Payload {
                    basket_trade_price_reference_set: BasketTradePriceReferenceSet {
                        reference,
                        padding: [0; 39],
                    },
                },
            ),
            Event::SubnetEmissionWeightsRateLimitSet { rate_limit } => (
                24,
                Payload {
                    subnet_emission_weights_rate_limit_set: SubnetEmissionWeightsRateLimitSet {
                        rate_limit,
                        padding: [0; 32],
                    },
                },
            ),
            Event::CommitBurnConfigSet { netuid, mecid, channel } => (
                25,
                Payload {
                    commit_burn_config_set: CommitBurnConfigSet {
                        netuid,
                        mecid,
                        channel,
                        padding: [0; 36],
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

/// Decodes the complete SCALE event of the `AdminUtils` pallet.
///
/// # Safety
///
/// A non-null nonempty input is valid for a read. A non-null destination holds one writable
/// event.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bittensor_metal_node_subtensor_event_admin_utils_decode(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Status {
    // SAFETY: the caller lends the input and the writable event.
    status::from_result(unsafe { decode_output(encoded, output_value) })
}

/// Admits the destination and decodes the event.
///
/// # Safety
///
/// The caller lends the input and writable event.
unsafe fn decode_output(
    encoded: Slice,
    output_value: Option<NonNull<EventRecord>>,
) -> Result<(), Status> {
    // SAFETY: the caller lends the input and the writable event.
    unsafe {
        decode::read_layout(encoded, output_value, |input| {
            admin_utils::decode(input).map(EventRecord::from)
        })
    }
}

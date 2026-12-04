//! The events of the `AdminUtils` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;
use crate::registry::pallet_subtensor::pallet::basket_trade_price_reference::BasketTradePriceReference;
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The events of the `AdminUtils` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// The upstream `PrecompileUpdated` variant.
    PrecompileUpdated {
        /// The `precompile_id` field of this event.
        precompile_id: PrecompileEnum,
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `Yuma3EnableToggled` variant.
    Yuma3EnableToggled {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `BondsResetToggled` variant.
    BondsResetToggled {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `BurnHalfLifeSet` variant.
    BurnHalfLifeSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `burn_half_life` field of this event.
        burn_half_life: u16,
    },
    /// The upstream `BurnIncreaseMultSet` variant.
    BurnIncreaseMultSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `burn_increase_mult` field of this event.
        burn_increase_mult: FixedU128,
    },
    /// The upstream `SubnetEmissionEnabledSet` variant.
    SubnetEmissionEnabledSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `CollateralLockShareSet` variant.
    CollateralLockShareSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `lock_share` field of this event.
        lock_share: u16,
    },
    /// The upstream `CollateralDrainRatioSet` variant.
    CollateralDrainRatioSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `drain_ratio` field of this event.
        drain_ratio: FixedU128,
    },
    /// The upstream `BasketConcentrationCapSet` variant.
    BasketConcentrationCapSet {
        /// The `cap` field of this event.
        cap: u16,
    },
    /// The upstream `BasketTradingToggled` variant.
    BasketTradingToggled {
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `BasketTradingFrozenSet` variant.
    BasketTradingFrozenSet {
        /// The `hotkey` field of this event.
        hotkey: AccountId32,
        /// The `frozen` field of this event.
        frozen: u8,
    },
    /// The upstream `BasketDailyTurnoverCapSet` variant.
    BasketDailyTurnoverCapSet {
        /// The `cap` field of this event.
        cap: u16,
    },
    /// The upstream `BasketLiquidityCapSet` variant.
    BasketLiquidityCapSet {
        /// The `cap` field of this event.
        cap: u16,
    },
    /// The upstream `BasketClaimDustSet` variant.
    BasketClaimDustSet {
        /// The `row_cap_rao` field of this event.
        row_cap_rao: u64,
        /// The `row_bps` field of this event.
        row_bps: u16,
        /// The `slice_rao` field of this event.
        slice_rao: u64,
        /// The `forfeit_cap_rao` field of this event.
        forfeit_cap_rao: u64,
    },
    /// The upstream `BasketMinTradeTaoSet` variant.
    BasketMinTradeTaoSet {
        /// The `min_trade_rao` field of this event.
        min_trade_rao: u64,
    },
    /// The upstream `HashedAccountsToggled` variant.
    HashedAccountsToggled {
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `TaoUsdPriceOracleSet` variant.
    TaoUsdPriceOracleSet {
        /// The `oracle` field of this event.
        oracle: Option<AccountId32>,
    },
    /// The upstream `SubnetGammaEnabledSet` variant.
    SubnetGammaEnabledSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `GammaEnabledSet` variant.
    GammaEnabledSet {
        /// The `enabled` field of this event.
        enabled: u8,
    },
    /// The upstream `HashedAccountRegistrationDepositSet` variant.
    HashedAccountRegistrationDepositSet {
        /// The `value` field of this event.
        value: TaoBalance,
    },
    /// The upstream `SubnetGammaEmissionWhitelistedSet` variant.
    SubnetGammaEmissionWhitelistedSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `whitelisted` field of this event.
        whitelisted: u8,
    },
    /// The upstream `BasketTradeMaxSlippageBpsSet` variant.
    BasketTradeMaxSlippageBpsSet {
        /// The `bps` field of this event.
        bps: u16,
    },
    /// The upstream `BasketTradeRefillBlocksSet` variant.
    BasketTradeRefillBlocksSet {
        /// The `blocks` field of this event.
        blocks: u64,
    },
    /// The upstream `BasketTradePriceReferenceSet` variant.
    BasketTradePriceReferenceSet {
        /// The `reference` field of this event.
        reference: BasketTradePriceReference,
    },
    /// The upstream `SubnetEmissionWeightsRateLimitSet` variant.
    SubnetEmissionWeightsRateLimitSet {
        /// The `rate_limit` field of this event.
        rate_limit: u64,
    },
    /// The upstream `CommitBurnConfigSet` variant.
    CommitBurnConfigSet {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `mecid` field of this event.
        mecid: MechId,
        /// The `channel` field of this event.
        channel: u8,
    },
}

/// Decodes the complete SCALE event.
pub fn decode(encoded: &[u8]) -> Result<Event, DecodeError> {
    fixed::complete(encoded, read)
}

/// Reads the tagged value at the front of the encoding.
pub fn read(input: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => read_0(rest),
        1 => read_1(rest),
        2 => read_2(rest),
        3 => read_3(rest),
        4 => read_4(rest),
        5 => read_5(rest),
        6 => read_6(rest),
        7 => read_7(rest),
        8 => read_8(rest),
        9 => read_9(rest),
        10 => read_10(rest),
        11 => read_11(rest),
        12 => read_12(rest),
        13 => read_13(rest),
        14 => read_14(rest),
        15 => read_15(rest),
        16 => read_16(rest),
        17 => read_17(rest),
        18 => read_18(rest),
        19 => read_19(rest),
        20 => read_20(rest),
        21 => read_21(rest),
        22 => read_22(rest),
        23 => read_23(rest),
        24 => read_24(rest),
        25 => read_25(rest),
        _ => Err(DecodeError::InvalidTag),
    }
}

/// Reads the fields of `PrecompileUpdated`.
fn read_0(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (precompile_id, rest) = PrecompileEnum::read(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::PrecompileUpdated { precompile_id, enabled }, rest))
}

/// Reads the fields of `Yuma3EnableToggled`.
fn read_1(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::Yuma3EnableToggled { netuid, enabled }, rest))
}

/// Reads the fields of `BondsResetToggled`.
fn read_2(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::BondsResetToggled { netuid, enabled }, rest))
}

/// Reads the fields of `BurnHalfLifeSet`.
fn read_3(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (burn_half_life, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BurnHalfLifeSet { netuid, burn_half_life }, rest))
}

/// Reads the fields of `BurnIncreaseMultSet`.
fn read_4(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (burn_increase_mult, rest) = FixedU128::decode(rest)?;
    Ok((Event::BurnIncreaseMultSet { netuid, burn_increase_mult }, rest))
}

/// Reads the fields of `SubnetEmissionEnabledSet`.
fn read_5(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::SubnetEmissionEnabledSet { netuid, enabled }, rest))
}

/// Reads the fields of `CollateralLockShareSet`.
fn read_6(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (lock_share, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::CollateralLockShareSet { netuid, lock_share }, rest))
}

/// Reads the fields of `CollateralDrainRatioSet`.
fn read_7(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (drain_ratio, rest) = FixedU128::decode(rest)?;
    Ok((Event::CollateralDrainRatioSet { netuid, drain_ratio }, rest))
}

/// Reads the fields of `BasketConcentrationCapSet`.
fn read_8(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (cap, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BasketConcentrationCapSet { cap }, rest))
}

/// Reads the fields of `BasketTradingToggled`.
fn read_9(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::BasketTradingToggled { enabled }, rest))
}

/// Reads the fields of `BasketTradingFrozenSet`.
fn read_10(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (hotkey, rest) = AccountId32::decode(rest)?;
    let (frozen, rest) = fixed::boolean(rest)?;
    Ok((Event::BasketTradingFrozenSet { hotkey, frozen }, rest))
}

/// Reads the fields of `BasketDailyTurnoverCapSet`.
fn read_11(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (cap, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BasketDailyTurnoverCapSet { cap }, rest))
}

/// Reads the fields of `BasketLiquidityCapSet`.
fn read_12(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (cap, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BasketLiquidityCapSet { cap }, rest))
}

/// Reads the fields of `BasketClaimDustSet`.
fn read_13(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (row_cap_rao, rest) = fixed::scalar::<u64>(rest)?;
    let (row_bps, rest) = fixed::scalar::<u16>(rest)?;
    let (slice_rao, rest) = fixed::scalar::<u64>(rest)?;
    let (forfeit_cap_rao, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BasketClaimDustSet { row_cap_rao, row_bps, slice_rao, forfeit_cap_rao }, rest))
}

/// Reads the fields of `BasketMinTradeTaoSet`.
fn read_14(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (min_trade_rao, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BasketMinTradeTaoSet { min_trade_rao }, rest))
}

/// Reads the fields of `HashedAccountsToggled`.
fn read_15(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::HashedAccountsToggled { enabled }, rest))
}

/// Reads the fields of `TaoUsdPriceOracleSet`.
fn read_16(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (oracle, rest) = account_id32::read_optional(rest)?;
    Ok((Event::TaoUsdPriceOracleSet { oracle }, rest))
}

/// Reads the fields of `SubnetGammaEnabledSet`.
fn read_17(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::SubnetGammaEnabledSet { netuid, enabled }, rest))
}

/// Reads the fields of `GammaEnabledSet`.
fn read_18(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (enabled, rest) = fixed::boolean(rest)?;
    Ok((Event::GammaEnabledSet { enabled }, rest))
}

/// Reads the fields of `HashedAccountRegistrationDepositSet`.
fn read_19(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (value, rest) = TaoBalance::decode(rest)?;
    Ok((Event::HashedAccountRegistrationDepositSet { value }, rest))
}

/// Reads the fields of `SubnetGammaEmissionWhitelistedSet`.
fn read_20(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (whitelisted, rest) = fixed::boolean(rest)?;
    Ok((Event::SubnetGammaEmissionWhitelistedSet { netuid, whitelisted }, rest))
}

/// Reads the fields of `BasketTradeMaxSlippageBpsSet`.
fn read_21(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (bps, rest) = fixed::scalar::<u16>(rest)?;
    Ok((Event::BasketTradeMaxSlippageBpsSet { bps }, rest))
}

/// Reads the fields of `BasketTradeRefillBlocksSet`.
fn read_22(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (blocks, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::BasketTradeRefillBlocksSet { blocks }, rest))
}

/// Reads the fields of `BasketTradePriceReferenceSet`.
fn read_23(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (reference, rest) = BasketTradePriceReference::read(rest)?;
    Ok((Event::BasketTradePriceReferenceSet { reference }, rest))
}

/// Reads the fields of `SubnetEmissionWeightsRateLimitSet`.
fn read_24(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (rate_limit, rest) = fixed::scalar::<u64>(rest)?;
    Ok((Event::SubnetEmissionWeightsRateLimitSet { rate_limit }, rest))
}

/// Reads the fields of `CommitBurnConfigSet`.
fn read_25(rest: &[u8]) -> Result<(Event, &[u8]), DecodeError> {
    let (netuid, rest) = NetUid::decode(rest)?;
    let (mecid, rest) = MechId::decode(rest)?;
    let (channel, rest) = fixed::scalar::<u8>(rest)?;
    Ok((Event::CommitBurnConfigSet { netuid, mecid, channel }, rest))
}

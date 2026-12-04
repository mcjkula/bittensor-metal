//! The C alternatives of `Event`.

use runtime_interface::registry::pallet_subtensor::pallet::basket_trade_price_reference::BasketTradePriceReference;
use runtime_interface::registry::subtensor_runtime_common::mech_id::MechId;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fixed C fields of the `SubnetGammaEmissionWhitelistedSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetGammaEmissionWhitelistedSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `whitelisted` field of this event.
    pub whitelisted: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 37],
}

const _: () = assert!(
    size_of::<SubnetGammaEmissionWhitelistedSet>() == 40
        && align_of::<SubnetGammaEmissionWhitelistedSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketTradeMaxSlippageBpsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketTradeMaxSlippageBpsSet {
    /// The `bps` field of this event.
    pub bps: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 38],
}

const _: () = assert!(
    size_of::<BasketTradeMaxSlippageBpsSet>() == 40
        && align_of::<BasketTradeMaxSlippageBpsSet>() == 2,
    "the initialized payload"
);

/// The fixed C fields of the `BasketTradeRefillBlocksSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketTradeRefillBlocksSet {
    /// The `blocks` field of this event.
    pub blocks: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<BasketTradeRefillBlocksSet>() == 40 && align_of::<BasketTradeRefillBlocksSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `BasketTradePriceReferenceSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketTradePriceReferenceSet {
    /// The `reference` field of this event.
    pub reference: BasketTradePriceReference,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 39],
}

const _: () = assert!(
    size_of::<BasketTradePriceReferenceSet>() == 40
        && align_of::<BasketTradePriceReferenceSet>() == 1,
    "the initialized payload"
);

/// The fixed C fields of the `SubnetEmissionWeightsRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetEmissionWeightsRateLimitSet {
    /// The `rate_limit` field of this event.
    pub rate_limit: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 32],
}

const _: () = assert!(
    size_of::<SubnetEmissionWeightsRateLimitSet>() == 40
        && align_of::<SubnetEmissionWeightsRateLimitSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `CommitBurnConfigSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CommitBurnConfigSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `mecid` field of this event.
    pub mecid: MechId,
    /// The `channel` field of this event.
    pub channel: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 36],
}

const _: () = assert!(
    size_of::<CommitBurnConfigSet>() == 40 && align_of::<CommitBurnConfigSet>() == 2,
    "the initialized payload"
);

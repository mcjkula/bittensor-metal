//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_18, payloads_19, payloads_20};
use runtime_interface::registry::pallet_subtensor::pallet::epoch_consensus::EpochConsensus;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::sp_runtime::dispatch_error::DispatchErrorRecord;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::OptionalGammaBalance;
use crate::sequence::Cursor;

/// The fixed C fields of the `BasketSwapped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketSwapped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `origin_netuid` field of this event.
    pub origin_netuid: NetUid,
    /// The `destination_netuid` field of this event.
    pub destination_netuid: NetUid,
    /// The initialized bytes before `alpha_sold`.
    pub padding_alpha_sold: [u8; 4],
    /// The `alpha_sold` field of this event.
    pub alpha_sold: AlphaBalance,
    /// The `tao_mid` field of this event.
    pub tao_mid: TaoBalance,
    /// The `alpha_bought` field of this event.
    pub alpha_bought: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 200 } else { 368 }],
}

const _: () = assert!(
    size_of::<BasketSwapped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketSwapped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketSwapped` variant.
pub(crate) fn publish_151(fields: &payloads_18::BasketSwapped) -> EventRecord {
    let payloads_18::BasketSwapped {
        hotkey,
        origin_netuid,
        destination_netuid,
        alpha_sold,
        tao_mid,
        alpha_bought,
    } = *fields;
    EventRecord {
        kind: 151,
        padding: [0; 7],
        value: Payload {
            basket_swapped: BasketSwapped {
                hotkey,
                origin_netuid,
                destination_netuid,
                padding_alpha_sold: [0; 4],
                alpha_sold,
                tao_mid,
                alpha_bought,
                padding: [0; if size_of::<usize>() == 4 { 200 } else { 368 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketClaimDustSkipped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketClaimDustSkipped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `rows` field of this event.
    pub rows: u32,
    /// The initialized bytes before `forfeited_tao_est`.
    pub padding_forfeited_tao_est: [u8; 4],
    /// The `forfeited_tao_est` field of this event.
    pub forfeited_tao_est: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<BasketClaimDustSkipped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketClaimDustSkipped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketClaimDustSkipped` variant.
pub(crate) fn publish_152(fields: &payloads_19::BasketClaimDustSkipped) -> EventRecord {
    let payloads_19::BasketClaimDustSkipped { hotkey, coldkey, rows, forfeited_tao_est } = *fields;
    EventRecord {
        kind: 152,
        padding: [0; 7],
        value: Payload {
            basket_claim_dust_skipped: BasketClaimDustSkipped {
                hotkey,
                coldkey,
                rows,
                padding_forfeited_tao_est: [0; 4],
                forfeited_tao_est,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkRegistrationCancelled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkRegistrationCancelled {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `lock_id` field of this event.
    pub lock_id: u32,
    /// The `error` field of this event.
    pub error: DispatchErrorRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 190 } else { 358 }],
}

const _: () = assert!(
    size_of::<NetworkRegistrationCancelled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkRegistrationCancelled>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkRegistrationCancelled` variant.
pub(crate) fn publish_153(fields: &payloads_19::NetworkRegistrationCancelled) -> EventRecord {
    let payloads_19::NetworkRegistrationCancelled { coldkey, hotkey, lock_id, error } = *fields;
    EventRecord {
        kind: 153,
        padding: [0; 7],
        value: Payload {
            network_registration_cancelled: NetworkRegistrationCancelled {
                coldkey,
                hotkey,
                lock_id,
                error: DispatchErrorRecord::from(error),
                padding: [0; if size_of::<usize>() == 4 { 190 } else { 358 }],
            },
        },
    }
}

/// The fixed C fields of the `EpochConsensusSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EpochConsensusSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: EpochConsensus,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<EpochConsensusSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<EpochConsensusSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `EpochConsensusSet` variant.
pub(crate) fn publish_154(fields: payloads_19::EpochConsensusSet) -> EventRecord {
    let payloads_19::EpochConsensusSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 154,
        padding: [0; 7],
        value: Payload {
            epoch_consensus_set: EpochConsensusSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `NullUidsPruningProgress` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NullUidsPruningProgress {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `target` field of this event.
    pub target: u16,
    /// The `remaining` field of this event.
    pub remaining: u16,
    /// The `removed` field of this event.
    pub removed: u16,
    /// The `cleared_commits` field of this event.
    pub cleared_commits: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 252 } else { 420 }],
}

const _: () = assert!(
    size_of::<NullUidsPruningProgress>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NullUidsPruningProgress>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NullUidsPruningProgress` variant.
pub(crate) fn publish_155(fields: payloads_19::NullUidsPruningProgress) -> EventRecord {
    let payloads_19::NullUidsPruningProgress {
        netuid,
        target,
        remaining,
        removed,
        cleared_commits,
    } = fields;
    EventRecord {
        kind: 155,
        padding: [0; 7],
        value: Payload {
            null_uids_pruning_progress: NullUidsPruningProgress {
                netuid,
                target,
                remaining,
                removed,
                cleared_commits,
                padding: [0; if size_of::<usize>() == 4 { 252 } else { 420 }],
            },
        },
    }
}

/// The fixed C fields of the `RejectStakingHotkeyGrowthUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RejectStakingHotkeyGrowthUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 231 } else { 399 }],
}

const _: () = assert!(
    size_of::<RejectStakingHotkeyGrowthUpdated>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RejectStakingHotkeyGrowthUpdated>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RejectStakingHotkeyGrowthUpdated` variant.
pub(crate) fn publish_156(fields: &payloads_19::RejectStakingHotkeyGrowthUpdated) -> EventRecord {
    let payloads_19::RejectStakingHotkeyGrowthUpdated { coldkey, enabled } = *fields;
    EventRecord {
        kind: 156,
        padding: [0; 7],
        value: Payload {
            reject_staking_hotkey_growth_updated: RejectStakingHotkeyGrowthUpdated {
                coldkey,
                enabled,
                padding: [0; if size_of::<usize>() == 4 { 231 } else { 399 }],
            },
        },
    }
}

/// The fixed C fields of the `HotkeySwapStakeRetained` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HotkeySwapStakeRetained {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `old_hotkey` field of this event.
    pub old_hotkey: AccountId32,
    /// The `new_hotkey` field of this event.
    pub new_hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 166 } else { 334 }],
}

const _: () = assert!(
    size_of::<HotkeySwapStakeRetained>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<HotkeySwapStakeRetained>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `HotkeySwapStakeRetained` variant.
pub(crate) fn publish_157(fields: &payloads_19::HotkeySwapStakeRetained) -> EventRecord {
    let payloads_19::HotkeySwapStakeRetained { coldkey, old_hotkey, new_hotkey, netuid } = *fields;
    EventRecord {
        kind: 157,
        padding: [0; 7],
        value: Payload {
            hotkey_swap_stake_retained: HotkeySwapStakeRetained {
                coldkey,
                old_hotkey,
                new_hotkey,
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 166 } else { 334 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetEmissionWeightsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetEmissionWeightsSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `weights`.
    pub padding_weights: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `weights` field of this event.
    pub weights: Cursor<64>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 240 } else { 384 }],
}

const _: () = assert!(
    size_of::<SubnetEmissionWeightsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetEmissionWeightsSet>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetEmissionWeightsSet` variant.
pub(crate) fn publish_158(fields: &payloads_19::SubnetEmissionWeightsSet<'_>) -> EventRecord {
    let payloads_19::SubnetEmissionWeightsSet { netuid, weights } = *fields;
    EventRecord {
        kind: 158,
        padding: [0; 7],
        value: Payload {
            subnet_emission_weights_set: SubnetEmissionWeightsSet {
                netuid,
                padding_weights: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                weights: Cursor::<64>::start_counted(&weights.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 240 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `TaoUsdPriceFed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TaoUsdPriceFed {
    /// The `price` field of this event.
    pub price: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<TaoUsdPriceFed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TaoUsdPriceFed>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TaoUsdPriceFed` variant.
pub(crate) fn publish_159(fields: payloads_19::TaoUsdPriceFed) -> EventRecord {
    let payloads_19::TaoUsdPriceFed { price } = fields;
    EventRecord {
        kind: 159,
        padding: [0; 7],
        value: Payload {
            tao_usd_price_fed: TaoUsdPriceFed {
                price,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `GammaMinted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GammaMinted {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `daily_spend_cap`.
    pub padding_daily_spend_cap: [u8; 6],
    /// The `daily_spend_cap` field of this event.
    pub daily_spend_cap: OptionalGammaBalance,
    /// The `tao` field of this event.
    pub tao: TaoBalance,
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The `gamma` field of this event.
    pub gamma: GammaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 144 } else { 312 }],
}

const _: () = assert!(
    size_of::<GammaMinted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<GammaMinted>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `GammaMinted` variant.
pub(crate) fn publish_160(fields: &payloads_20::GammaMinted) -> EventRecord {
    let payloads_20::GammaMinted {
        netuid,
        coldkey,
        hotkey,
        daily_spend_cap,
        tao,
        alpha,
        value,
        gamma,
    } = *fields;
    EventRecord {
        kind: 160,
        padding: [0; 7],
        value: Payload {
            gamma_minted: GammaMinted {
                netuid,
                coldkey,
                hotkey,
                padding_daily_spend_cap: [0; 6],
                daily_spend_cap: OptionalGammaBalance::from(daily_spend_cap),
                tao,
                alpha,
                value,
                gamma,
                padding: [0; if size_of::<usize>() == 4 { 144 } else { 312 }],
            },
        },
    }
}

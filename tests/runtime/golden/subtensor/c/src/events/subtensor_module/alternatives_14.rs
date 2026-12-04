//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_17, payloads_18};
use runtime_interface::registry::pallet_subtensor::pallet::consensus_mode::ConsensusMode;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::variants::pallet_subtensor_pallet_event_view_network_registration_queued_identity::OptionKindRecord;

/// The fixed C fields of the `NetworkRegistrationQueued` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkRegistrationQueued {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `mechid` field of this event.
    pub mechid: u16,
    /// The initialized bytes before `identity`.
    pub padding_identity: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `identity` field of this event.
    pub identity: OptionKindRecord,
    /// The `lock_amount` field of this event.
    pub lock_amount: TaoBalance,
    /// The `median_subnet_alpha_price` field of this event.
    pub median_subnet_alpha_price: FixedU128,
    /// The `registration_block` field of this event.
    pub registration_block: u64,
}

const _: () = assert!(
    size_of::<NetworkRegistrationQueued>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkRegistrationQueued>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkRegistrationQueued` variant.
pub(crate) fn publish_141(fields: &payloads_17::NetworkRegistrationQueued<'_>) -> EventRecord {
    let payloads_17::NetworkRegistrationQueued {
        coldkey,
        hotkey,
        mechid,
        identity,
        lock_amount,
        median_subnet_alpha_price,
        registration_block,
    } = *fields;
    EventRecord {
        kind: 141,
        padding: [0; 7],
        value: Payload {
            network_registration_queued: NetworkRegistrationQueued {
                coldkey,
                hotkey,
                mechid,
                padding_identity: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                identity: OptionKindRecord::from(identity),
                lock_amount,
                median_subnet_alpha_price,
                registration_block,
            },
        },
    }
}

/// The fixed C fields of the `RejectLockedAlphaUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RejectLockedAlphaUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 231 } else { 399 }],
}

const _: () = assert!(
    size_of::<RejectLockedAlphaUpdated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RejectLockedAlphaUpdated>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RejectLockedAlphaUpdated` variant.
pub(crate) fn publish_142(fields: &payloads_17::RejectLockedAlphaUpdated) -> EventRecord {
    let payloads_17::RejectLockedAlphaUpdated { coldkey, enabled } = *fields;
    EventRecord {
        kind: 142,
        padding: [0; 7],
        value: Payload {
            reject_locked_alpha_updated: RejectLockedAlphaUpdated {
                coldkey,
                enabled,
                padding: [0; if size_of::<usize>() == 4 { 231 } else { 399 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeAndHotkeyTransferred` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeAndHotkeyTransferred {
    /// The `origin_coldkey` field of this event.
    pub origin_coldkey: AccountId32,
    /// The `destination_coldkey` field of this event.
    pub destination_coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The `origin_netuid` field of this event.
    pub origin_netuid: NetUid,
    /// The `destination_netuid` field of this event.
    pub destination_netuid: NetUid,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 4],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 120 } else { 288 }],
}

const _: () = assert!(
    size_of::<StakeAndHotkeyTransferred>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeAndHotkeyTransferred>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeAndHotkeyTransferred` variant.
pub(crate) fn publish_143(fields: &payloads_17::StakeAndHotkeyTransferred) -> EventRecord {
    let payloads_17::StakeAndHotkeyTransferred {
        origin_coldkey,
        destination_coldkey,
        origin_hotkey,
        destination_hotkey,
        origin_netuid,
        destination_netuid,
        amount,
    } = *fields;
    EventRecord {
        kind: 143,
        padding: [0; 7],
        value: Payload {
            stake_and_hotkey_transferred: StakeAndHotkeyTransferred {
                origin_coldkey,
                destination_coldkey,
                origin_hotkey,
                destination_hotkey,
                origin_netuid,
                destination_netuid,
                padding_amount: [0; 4],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 120 } else { 288 }],
            },
        },
    }
}

/// The fixed C fields of the `CollateralLocked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CollateralLocked {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `locked`.
    pub padding_locked: [u8; 6],
    /// The `locked` field of this event.
    pub locked: AlphaBalance,
    /// The `total_locked` field of this event.
    pub total_locked: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 376 }],
}

const _: () = assert!(
    size_of::<CollateralLocked>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<CollateralLocked>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CollateralLocked` variant.
pub(crate) fn publish_144(fields: &payloads_18::CollateralLocked) -> EventRecord {
    let payloads_18::CollateralLocked { netuid, hotkey, locked, total_locked } = *fields;
    EventRecord {
        kind: 144,
        padding: [0; 7],
        value: Payload {
            collateral_locked: CollateralLocked {
                netuid,
                hotkey,
                padding_locked: [0; 6],
                locked,
                total_locked,
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 376 }],
            },
        },
    }
}

/// The fixed C fields of the `MinCollateralSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinCollateralSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes before `min_locked`.
    pub padding_min_locked: [u8; 6],
    /// The `min_locked` field of this event.
    pub min_locked: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<MinCollateralSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinCollateralSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinCollateralSet` variant.
pub(crate) fn publish_145(fields: &payloads_18::MinCollateralSet) -> EventRecord {
    let payloads_18::MinCollateralSet { netuid, hotkey, min_locked } = *fields;
    EventRecord {
        kind: 145,
        padding: [0; 7],
        value: Payload {
            min_collateral_set: MinCollateralSet {
                netuid,
                hotkey,
                padding_min_locked: [0; 6],
                min_locked,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `LiquidAlphaConsensusModeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct LiquidAlphaConsensusModeSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: ConsensusMode,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<LiquidAlphaConsensusModeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<LiquidAlphaConsensusModeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `LiquidAlphaConsensusModeSet` variant.
pub(crate) fn publish_146(fields: payloads_18::LiquidAlphaConsensusModeSet) -> EventRecord {
    let payloads_18::LiquidAlphaConsensusModeSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 146,
        padding: [0; 7],
        value: Payload {
            liquid_alpha_consensus_mode_set: LiquidAlphaConsensusModeSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `BetaBaselineStamped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BetaBaselineStamped {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 232 } else { 400 }],
}

const _: () = assert!(
    size_of::<BetaBaselineStamped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BetaBaselineStamped>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BetaBaselineStamped` variant.
pub(crate) fn publish_147(fields: &payloads_18::BetaBaselineStamped) -> EventRecord {
    let payloads_18::BetaBaselineStamped { hotkey } = *fields;
    EventRecord {
        kind: 147,
        padding: [0; 7],
        value: Payload {
            beta_baseline_stamped: BetaBaselineStamped {
                hotkey,
                padding: [0; if size_of::<usize>() == 4 { 232 } else { 400 }],
            },
        },
    }
}

/// The fixed C fields of the `BasketAlphaWrittenOff` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BasketAlphaWrittenOff {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `alpha`.
    pub padding_alpha: [u8; 6],
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<BasketAlphaWrittenOff>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BasketAlphaWrittenOff>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BasketAlphaWrittenOff` variant.
pub(crate) fn publish_148(fields: &payloads_18::BasketAlphaWrittenOff) -> EventRecord {
    let payloads_18::BasketAlphaWrittenOff { hotkey, netuid, alpha } = *fields;
    EventRecord {
        kind: 148,
        padding: [0; 7],
        value: Payload {
            basket_alpha_written_off: BasketAlphaWrittenOff {
                hotkey,
                netuid,
                padding_alpha: [0; 6],
                alpha,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetLeaseDividendSkipped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetLeaseDividendSkipped {
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `contributor` field of this event.
    pub contributor: AccountId32,
    /// The initialized bytes before `alpha`.
    pub padding_alpha: [u8; 4],
    /// The `alpha` field of this event.
    pub alpha: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<SubnetLeaseDividendSkipped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetLeaseDividendSkipped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetLeaseDividendSkipped` variant.
pub(crate) fn publish_149(fields: &payloads_18::SubnetLeaseDividendSkipped) -> EventRecord {
    let payloads_18::SubnetLeaseDividendSkipped { lease_id, contributor, alpha } = *fields;
    EventRecord {
        kind: 149,
        padding: [0; 7],
        value: Payload {
            subnet_lease_dividend_skipped: SubnetLeaseDividendSkipped {
                lease_id,
                contributor,
                padding_alpha: [0; 4],
                alpha,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `SharePoolDenominatorReconciled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SharePoolDenominatorReconciled {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<SharePoolDenominatorReconciled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SharePoolDenominatorReconciled>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SharePoolDenominatorReconciled` variant.
pub(crate) fn publish_150(fields: &payloads_18::SharePoolDenominatorReconciled) -> EventRecord {
    let payloads_18::SharePoolDenominatorReconciled { hotkey, netuid } = *fields;
    EventRecord {
        kind: 150,
        padding: [0; 7],
        value: Payload {
            share_pool_denominator_reconciled: SharePoolDenominatorReconciled {
                hotkey,
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

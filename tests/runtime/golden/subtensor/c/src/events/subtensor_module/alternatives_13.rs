//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_16, payloads_17};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `AutoParentDelegationEnabledSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AutoParentDelegationEnabledSet {
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 231 } else { 399 }],
}

const _: () = assert!(
    size_of::<AutoParentDelegationEnabledSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AutoParentDelegationEnabledSet>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AutoParentDelegationEnabledSet` variant.
pub(crate) fn publish_131(fields: &payloads_16::AutoParentDelegationEnabledSet) -> EventRecord {
    let payloads_16::AutoParentDelegationEnabledSet { hotkey, enabled } = *fields;
    EventRecord {
        kind: 131,
        padding: [0; 7],
        value: Payload {
            auto_parent_delegation_enabled_set: AutoParentDelegationEnabledSet {
                hotkey,
                enabled,
                padding: [0; if size_of::<usize>() == 4 { 231 } else { 399 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeLocked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeLocked {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<StakeLocked>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeLocked>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeLocked` variant.
pub(crate) fn publish_132(fields: &payloads_16::StakeLocked) -> EventRecord {
    let payloads_16::StakeLocked { coldkey, hotkey, netuid, amount } = *fields;
    EventRecord {
        kind: 132,
        padding: [0; 7],
        value: Payload {
            stake_locked: StakeLocked {
                coldkey,
                hotkey,
                netuid,
                padding_amount: [0; 6],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeUnlocked` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeUnlocked {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<StakeUnlocked>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeUnlocked>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeUnlocked` variant.
pub(crate) fn publish_133(fields: &payloads_16::StakeUnlocked) -> EventRecord {
    let payloads_16::StakeUnlocked { coldkey, hotkey, netuid, amount } = *fields;
    EventRecord {
        kind: 133,
        padding: [0; 7],
        value: Payload {
            stake_unlocked: StakeUnlocked {
                coldkey,
                hotkey,
                netuid,
                padding_amount: [0; 6],
                amount,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `LockMoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct LockMoved {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `origin_hotkey` field of this event.
    pub origin_hotkey: AccountId32,
    /// The `destination_hotkey` field of this event.
    pub destination_hotkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 166 } else { 334 }],
}

const _: () = assert!(
    size_of::<LockMoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<LockMoved>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `LockMoved` variant.
pub(crate) fn publish_134(fields: &payloads_16::LockMoved) -> EventRecord {
    let payloads_16::LockMoved { coldkey, origin_hotkey, destination_hotkey, netuid } = *fields;
    EventRecord {
        kind: 134,
        padding: [0; 7],
        value: Payload {
            lock_moved: LockMoved {
                coldkey,
                origin_hotkey,
                destination_hotkey,
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 166 } else { 334 }],
            },
        },
    }
}

/// The fixed C fields of the `ActivityCutoffFactorMilliSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ActivityCutoffFactorMilliSet {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `factor_milli`.
    pub padding_factor_milli: [u8; 2],
    /// The `factor_milli` field of this event.
    pub factor_milli: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<ActivityCutoffFactorMilliSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ActivityCutoffFactorMilliSet>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ActivityCutoffFactorMilliSet` variant.
pub(crate) fn publish_135(fields: payloads_16::ActivityCutoffFactorMilliSet) -> EventRecord {
    let payloads_16::ActivityCutoffFactorMilliSet { netuid, factor_milli } = fields;
    EventRecord {
        kind: 135,
        padding: [0; 7],
        value: Payload {
            activity_cutoff_factor_milli_set: ActivityCutoffFactorMilliSet {
                netuid,
                padding_factor_milli: [0; 2],
                factor_milli,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `EpochTriggered` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EpochTriggered {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `by` field of this event.
    pub by: AccountId32,
    /// The initialized bytes before `fires_at`.
    pub padding_fires_at: [u8; 6],
    /// The `fires_at` field of this event.
    pub fires_at: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<EpochTriggered>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<EpochTriggered>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `EpochTriggered` variant.
pub(crate) fn publish_136(fields: &payloads_17::EpochTriggered) -> EventRecord {
    let payloads_17::EpochTriggered { netuid, by, fires_at } = *fields;
    EventRecord {
        kind: 136,
        padding: [0; 7],
        value: Payload {
            epoch_triggered: EpochTriggered {
                netuid,
                by,
                padding_fires_at: [0; 6],
                fires_at,
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `EpochDeferred` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EpochDeferred {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `from_block`.
    pub padding_from_block: [u8; 6],
    /// The `from_block` field of this event.
    pub from_block: u64,
    /// The `to_block` field of this event.
    pub to_block: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 240 } else { 408 }],
}

const _: () = assert!(
    size_of::<EpochDeferred>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<EpochDeferred>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `EpochDeferred` variant.
pub(crate) fn publish_137(fields: &payloads_17::EpochDeferred) -> EventRecord {
    let payloads_17::EpochDeferred { netuid, from_block, to_block } = *fields;
    EventRecord {
        kind: 137,
        padding: [0; 7],
        value: Payload {
            epoch_deferred: EpochDeferred {
                netuid,
                padding_from_block: [0; 6],
                from_block,
                to_block,
                padding: [0; if size_of::<usize>() == 4 { 240 } else { 408 }],
            },
        },
    }
}

/// The fixed C fields of the `EpochSkipped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct EpochSkipped {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `block`.
    pub padding_block: [u8; 6],
    /// The `block` field of this event.
    pub block: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<EpochSkipped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<EpochSkipped>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `EpochSkipped` variant.
pub(crate) fn publish_138(fields: payloads_17::EpochSkipped) -> EventRecord {
    let payloads_17::EpochSkipped { netuid, block } = fields;
    EventRecord {
        kind: 138,
        padding: [0; 7],
        value: Payload {
            epoch_skipped: EpochSkipped {
                netuid,
                padding_block: [0; 6],
                block,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetOwnerChanged` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetOwnerChanged {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `old_coldkey` field of this event.
    pub old_coldkey: AccountId32,
    /// The `new_coldkey` field of this event.
    pub new_coldkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<SubnetOwnerChanged>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetOwnerChanged>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetOwnerChanged` variant.
pub(crate) fn publish_139(fields: &payloads_17::SubnetOwnerChanged) -> EventRecord {
    let payloads_17::SubnetOwnerChanged { netuid, old_coldkey, new_coldkey } = *fields;
    EventRecord {
        kind: 139,
        padding: [0; 7],
        value: Payload {
            subnet_owner_changed: SubnetOwnerChanged {
                netuid,
                old_coldkey,
                new_coldkey,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `PerpetualLockUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PerpetualLockUpdated {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `enabled` field of this event.
    pub enabled: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 229 } else { 397 }],
}

const _: () = assert!(
    size_of::<PerpetualLockUpdated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<PerpetualLockUpdated>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `PerpetualLockUpdated` variant.
pub(crate) fn publish_140(fields: &payloads_17::PerpetualLockUpdated) -> EventRecord {
    let payloads_17::PerpetualLockUpdated { coldkey, netuid, enabled } = *fields;
    EventRecord {
        kind: 140,
        padding: [0; 7],
        value: Payload {
            perpetual_lock_updated: PerpetualLockUpdated {
                coldkey,
                netuid,
                enabled,
                padding: [0; if size_of::<usize>() == 4 { 229 } else { 397 }],
            },
        },
    }
}

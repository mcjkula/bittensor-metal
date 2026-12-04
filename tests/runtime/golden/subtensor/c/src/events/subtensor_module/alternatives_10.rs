//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_12, payloads_13};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::variants::pallet_subtensor_pallet_event_view_subnet_lease_created_end_block::OptionKindRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `CommitRevealPeriodsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CommitRevealPeriodsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<CommitRevealPeriodsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<CommitRevealPeriodsSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CommitRevealPeriodsSet` variant.
pub(crate) fn publish_101(fields: payloads_12::CommitRevealPeriodsSet) -> EventRecord {
    let payloads_12::CommitRevealPeriodsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 101,
        padding: [0; 7],
        value: Payload {
            commit_reveal_periods_set: CommitRevealPeriodsSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `CommitRevealEnabled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CommitRevealEnabled {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<CommitRevealEnabled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<CommitRevealEnabled>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CommitRevealEnabled` variant.
pub(crate) fn publish_102(fields: payloads_12::CommitRevealEnabled) -> EventRecord {
    let payloads_12::CommitRevealEnabled { field_0, field_1 } = fields;
    EventRecord {
        kind: 102,
        padding: [0; 7],
        value: Payload {
            commit_reveal_enabled: CommitRevealEnabled {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `HotkeySwappedOnSubnet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HotkeySwappedOnSubnet {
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
    size_of::<HotkeySwappedOnSubnet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<HotkeySwappedOnSubnet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `HotkeySwappedOnSubnet` variant.
pub(crate) fn publish_103(fields: &payloads_12::HotkeySwappedOnSubnet) -> EventRecord {
    let payloads_12::HotkeySwappedOnSubnet { coldkey, old_hotkey, new_hotkey, netuid } = *fields;
    EventRecord {
        kind: 103,
        padding: [0; 7],
        value: Payload {
            hotkey_swapped_on_subnet: HotkeySwappedOnSubnet {
                coldkey,
                old_hotkey,
                new_hotkey,
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 166 } else { 334 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetLeaseCreated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetLeaseCreated {
    /// The `beneficiary` field of this event.
    pub beneficiary: AccountId32,
    /// The `lease_id` field of this event.
    pub lease_id: u32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `end_block`.
    pub padding_end_block: [u8; 2],
    /// The `end_block` field of this event.
    pub end_block: OptionKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 216 } else { 384 }],
}

const _: () = assert!(
    size_of::<SubnetLeaseCreated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetLeaseCreated>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetLeaseCreated` variant.
pub(crate) fn publish_104(fields: &payloads_13::SubnetLeaseCreated) -> EventRecord {
    let payloads_13::SubnetLeaseCreated { beneficiary, lease_id, netuid, end_block } = *fields;
    EventRecord {
        kind: 104,
        padding: [0; 7],
        value: Payload {
            subnet_lease_created: SubnetLeaseCreated {
                beneficiary,
                lease_id,
                netuid,
                padding_end_block: [0; 2],
                end_block: OptionKindRecord::from(end_block),
                padding: [0; if size_of::<usize>() == 4 { 216 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetLeaseTerminated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetLeaseTerminated {
    /// The `beneficiary` field of this event.
    pub beneficiary: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<SubnetLeaseTerminated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetLeaseTerminated>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetLeaseTerminated` variant.
pub(crate) fn publish_105(fields: &payloads_13::SubnetLeaseTerminated) -> EventRecord {
    let payloads_13::SubnetLeaseTerminated { beneficiary, netuid } = *fields;
    EventRecord {
        kind: 105,
        padding: [0; 7],
        value: Payload {
            subnet_lease_terminated: SubnetLeaseTerminated {
                beneficiary,
                netuid,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

/// The fixed C fields of the `SymbolUpdated` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SymbolUpdated {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `symbol`.
    pub padding_symbol: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `symbol` field of this event.
    pub symbol: Cursor<16>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 240 } else { 384 }],
}

const _: () = assert!(
    size_of::<SymbolUpdated>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SymbolUpdated>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `SymbolUpdated` variant.
pub(crate) fn publish_106(fields: &payloads_13::SymbolUpdated<'_>) -> EventRecord {
    let payloads_13::SymbolUpdated { netuid, symbol } = *fields;
    EventRecord {
        kind: 106,
        padding: [0; 7],
        value: Payload {
            symbol_updated: SymbolUpdated {
                netuid,
                padding_symbol: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                symbol: Cursor::<16>::start_counted(&symbol.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 240 } else { 384 }],
            },
        },
    }
}

/// The fixed C fields of the `CommitRevealVersionSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct CommitRevealVersionSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<CommitRevealVersionSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<CommitRevealVersionSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CommitRevealVersionSet` variant.
pub(crate) fn publish_107(fields: payloads_13::CommitRevealVersionSet) -> EventRecord {
    let payloads_13::CommitRevealVersionSet { value } = fields;
    EventRecord {
        kind: 107,
        padding: [0; 7],
        value: Payload {
            commit_reveal_version_set: CommitRevealVersionSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `TimelockedWeightsCommitted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TimelockedWeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
    /// The initialized bytes before `field_3`.
    pub padding_field_3: [u8; 6],
    /// The `field_3` field of this event.
    pub field_3: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 184 } else { 352 }],
}

const _: () = assert!(
    size_of::<TimelockedWeightsCommitted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TimelockedWeightsCommitted>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TimelockedWeightsCommitted` variant.
pub(crate) fn publish_108(fields: &payloads_13::TimelockedWeightsCommitted) -> EventRecord {
    let payloads_13::TimelockedWeightsCommitted { field_0, field_1, field_2, field_3 } = *fields;
    EventRecord {
        kind: 108,
        padding: [0; 7],
        value: Payload {
            timelocked_weights_committed: TimelockedWeightsCommitted {
                field_0,
                field_1,
                field_2,
                padding_field_3: [0; 6],
                field_3,
                padding: [0; if size_of::<usize>() == 4 { 184 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `TimelockedWeightsRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TimelockedWeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: NetUidStorageIndex,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<TimelockedWeightsRevealed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TimelockedWeightsRevealed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TimelockedWeightsRevealed` variant.
pub(crate) fn publish_109(fields: &payloads_13::TimelockedWeightsRevealed) -> EventRecord {
    let payloads_13::TimelockedWeightsRevealed { field_0, field_1 } = *fields;
    EventRecord {
        kind: 109,
        padding: [0; 7],
        value: Payload {
            timelocked_weights_revealed: TimelockedWeightsRevealed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

/// The fixed C fields of the `AutoStakeAdded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AutoStakeAdded {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `destination` field of this event.
    pub destination: AccountId32,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
    /// The `owner` field of this event.
    pub owner: AccountId32,
    /// The initialized bytes before `incentive`.
    pub padding_incentive: [u8; 6],
    /// The `incentive` field of this event.
    pub incentive: AlphaBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 152 } else { 320 }],
}

const _: () = assert!(
    size_of::<AutoStakeAdded>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AutoStakeAdded>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AutoStakeAdded` variant.
pub(crate) fn publish_110(fields: &payloads_13::AutoStakeAdded) -> EventRecord {
    let payloads_13::AutoStakeAdded { netuid, destination, hotkey, owner, incentive } = *fields;
    EventRecord {
        kind: 110,
        padding: [0; 7],
        value: Payload {
            auto_stake_added: AutoStakeAdded {
                netuid,
                destination,
                hotkey,
                owner,
                padding_incentive: [0; 6],
                incentive,
                padding: [0; if size_of::<usize>() == 4 { 152 } else { 320 }],
            },
        },
    }
}

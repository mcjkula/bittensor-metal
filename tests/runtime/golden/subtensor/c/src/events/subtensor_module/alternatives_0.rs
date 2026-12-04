//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_0, payloads_1};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `NetworkAdded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkAdded {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<NetworkAdded>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkAdded>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkAdded` variant.
pub(crate) fn publish_0(fields: payloads_0::NetworkAdded) -> EventRecord {
    let payloads_0::NetworkAdded { field_0, field_1 } = fields;
    EventRecord {
        kind: 0,
        padding: [0; 7],
        value: Payload {
            network_added: NetworkAdded {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkRemoved {
    /// The `value` field of this event.
    pub value: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<NetworkRemoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkRemoved>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkRemoved` variant.
pub(crate) fn publish_1(fields: payloads_0::NetworkRemoved) -> EventRecord {
    let payloads_0::NetworkRemoved { value } = fields;
    EventRecord {
        kind: 1,
        padding: [0; 7],
        value: Payload {
            network_removed: NetworkRemoved {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeAdded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeAdded {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: TaoBalance,
    /// The `field_3` field of this event.
    pub field_3: AlphaBalance,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The initialized bytes before `field_5`.
    pub padding_field_5: [u8; 6],
    /// The `field_5` field of this event.
    pub field_5: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 168 } else { 336 }],
}

const _: () = assert!(
    size_of::<StakeAdded>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeAdded>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeAdded` variant.
pub(crate) fn publish_2(fields: &payloads_0::StakeAdded) -> EventRecord {
    let payloads_0::StakeAdded { field_0, field_1, field_2, field_3, field_4, field_5 } = *fields;
    EventRecord {
        kind: 2,
        padding: [0; 7],
        value: Payload {
            stake_added: StakeAdded {
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                padding_field_5: [0; 6],
                field_5,
                padding: [0; if size_of::<usize>() == 4 { 168 } else { 336 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeRemoved {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: TaoBalance,
    /// The `field_3` field of this event.
    pub field_3: AlphaBalance,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The initialized bytes before `field_5`.
    pub padding_field_5: [u8; 6],
    /// The `field_5` field of this event.
    pub field_5: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 168 } else { 336 }],
}

const _: () = assert!(
    size_of::<StakeRemoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeRemoved>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeRemoved` variant.
pub(crate) fn publish_3(fields: &payloads_0::StakeRemoved) -> EventRecord {
    let payloads_0::StakeRemoved { field_0, field_1, field_2, field_3, field_4, field_5 } = *fields;
    EventRecord {
        kind: 3,
        padding: [0; 7],
        value: Payload {
            stake_removed: StakeRemoved {
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                padding_field_5: [0; 6],
                field_5,
                padding: [0; if size_of::<usize>() == 4 { 168 } else { 336 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeMoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeMoved {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: NetUid,
    /// The `field_3` field of this event.
    pub field_3: AccountId32,
    /// The `field_4` field of this event.
    pub field_4: NetUid,
    /// The initialized bytes before `field_5`.
    pub padding_field_5: [u8; 4],
    /// The `field_5` field of this event.
    pub field_5: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 152 } else { 320 }],
}

const _: () = assert!(
    size_of::<StakeMoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeMoved>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeMoved` variant.
pub(crate) fn publish_4(fields: &payloads_0::StakeMoved) -> EventRecord {
    let payloads_0::StakeMoved { field_0, field_1, field_2, field_3, field_4, field_5 } = *fields;
    EventRecord {
        kind: 4,
        padding: [0; 7],
        value: Payload {
            stake_moved: StakeMoved {
                field_0,
                field_1,
                field_2,
                field_3,
                field_4,
                padding_field_5: [0; 4],
                field_5,
                padding: [0; if size_of::<usize>() == 4 { 152 } else { 320 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUidStorageIndex,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<WeightsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsSet` variant.
pub(crate) fn publish_5(fields: payloads_0::WeightsSet) -> EventRecord {
    let payloads_0::WeightsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 5,
        padding: [0; 7],
        value: Payload {
            weights_set: WeightsSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `RootWeightsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RootWeightsSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<RootWeightsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RootWeightsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RootWeightsSet` variant.
pub(crate) fn publish_6(fields: payloads_0::RootWeightsSet) -> EventRecord {
    let payloads_0::RootWeightsSet { value } = fields;
    EventRecord {
        kind: 6,
        padding: [0; 7],
        value: Payload {
            root_weights_set: RootWeightsSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `NeuronRegistered` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NeuronRegistered {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The `field_2` field of this event.
    pub field_2: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 228 } else { 396 }],
}

const _: () = assert!(
    size_of::<NeuronRegistered>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NeuronRegistered>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NeuronRegistered` variant.
pub(crate) fn publish_7(fields: &payloads_0::NeuronRegistered) -> EventRecord {
    let payloads_0::NeuronRegistered { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 7,
        padding: [0; 7],
        value: Payload {
            neuron_registered: NeuronRegistered {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 228 } else { 396 }],
            },
        },
    }
}

/// The fixed C fields of the `BulkNeuronsRegistered` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BulkNeuronsRegistered {
    /// The `field_0` field of this event.
    pub field_0: u16,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<BulkNeuronsRegistered>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BulkNeuronsRegistered>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BulkNeuronsRegistered` variant.
pub(crate) fn publish_8(fields: payloads_1::BulkNeuronsRegistered) -> EventRecord {
    let payloads_1::BulkNeuronsRegistered { field_0, field_1 } = fields;
    EventRecord {
        kind: 8,
        padding: [0; 7],
        value: Payload {
            bulk_neurons_registered: BulkNeuronsRegistered {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `BulkBalancesSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BulkBalancesSet {
    /// The `field_0` field of this event.
    pub field_0: u16,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<BulkBalancesSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BulkBalancesSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BulkBalancesSet` variant.
pub(crate) fn publish_9(fields: payloads_1::BulkBalancesSet) -> EventRecord {
    let payloads_1::BulkBalancesSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 9,
        padding: [0; 7],
        value: Payload {
            bulk_balances_set: BulkBalancesSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

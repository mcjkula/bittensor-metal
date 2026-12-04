//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_10, payloads_11};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;
use runtime_interface::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::sequence::Cursor;

/// The fixed C fields of the `SubnetIdentityRemoved` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetIdentityRemoved {
    /// The `value` field of this event.
    pub value: NetUid,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<SubnetIdentityRemoved>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetIdentityRemoved>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetIdentityRemoved` variant.
pub(crate) fn publish_80(fields: payloads_10::SubnetIdentityRemoved) -> EventRecord {
    let payloads_10::SubnetIdentityRemoved { value } = fields;
    EventRecord {
        kind: 80,
        padding: [0; 7],
        value: Payload {
            subnet_identity_removed: SubnetIdentityRemoved {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `DissolveNetworkScheduled` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DissolveNetworkScheduled {
    /// The `account` field of this event.
    pub account: AccountId32,
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The initialized bytes before `execution_block`.
    pub padding_execution_block: [u8; 2],
    /// The `execution_block` field of this event.
    pub execution_block: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 224 } else { 392 }],
}

const _: () = assert!(
    size_of::<DissolveNetworkScheduled>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<DissolveNetworkScheduled>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `DissolveNetworkScheduled` variant.
pub(crate) fn publish_81(fields: &payloads_10::DissolveNetworkScheduled) -> EventRecord {
    let payloads_10::DissolveNetworkScheduled { account, netuid, execution_block } = *fields;
    EventRecord {
        kind: 81,
        padding: [0; 7],
        value: Payload {
            dissolve_network_scheduled: DissolveNetworkScheduled {
                account,
                netuid,
                padding_execution_block: [0; 2],
                execution_block,
                padding: [0; if size_of::<usize>() == 4 { 224 } else { 392 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapAnnouncementDelaySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapAnnouncementDelaySet {
    /// The `value` field of this event.
    pub value: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapAnnouncementDelaySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapAnnouncementDelaySet>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapAnnouncementDelaySet` variant.
pub(crate) fn publish_82(fields: payloads_10::ColdkeySwapAnnouncementDelaySet) -> EventRecord {
    let payloads_10::ColdkeySwapAnnouncementDelaySet { value } = fields;
    EventRecord {
        kind: 82,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_announcement_delay_set: ColdkeySwapAnnouncementDelaySet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `ColdkeySwapReannouncementDelaySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ColdkeySwapReannouncementDelaySet {
    /// The `value` field of this event.
    pub value: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<ColdkeySwapReannouncementDelaySet>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ColdkeySwapReannouncementDelaySet>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ColdkeySwapReannouncementDelaySet` variant.
pub(crate) fn publish_83(fields: payloads_10::ColdkeySwapReannouncementDelaySet) -> EventRecord {
    let payloads_10::ColdkeySwapReannouncementDelaySet { value } = fields;
    EventRecord {
        kind: 83,
        padding: [0; 7],
        value: Payload {
            coldkey_swap_reannouncement_delay_set: ColdkeySwapReannouncementDelaySet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `DissolveNetworkScheduleDurationSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DissolveNetworkScheduleDurationSet {
    /// The `value` field of this event.
    pub value: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<DissolveNetworkScheduleDurationSet>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<DissolveNetworkScheduleDurationSet>() == 4,
    "the initialized payload"
);

/// Publishes the C event of the upstream `DissolveNetworkScheduleDurationSet` variant.
pub(crate) fn publish_84(fields: payloads_10::DissolveNetworkScheduleDurationSet) -> EventRecord {
    let payloads_10::DissolveNetworkScheduleDurationSet { value } = fields;
    EventRecord {
        kind: 84,
        padding: [0; 7],
        value: Payload {
            dissolve_network_schedule_duration_set: DissolveNetworkScheduleDurationSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `CRV3WeightsCommitted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Crv3WeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<Crv3WeightsCommitted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<Crv3WeightsCommitted>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `CRV3WeightsCommitted` variant.
pub(crate) fn publish_85(fields: &payloads_10::Crv3WeightsCommitted) -> EventRecord {
    let payloads_10::Crv3WeightsCommitted { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 85,
        padding: [0; 7],
        value: Payload {
            crv3_weights_committed: Crv3WeightsCommitted {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsCommitted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsCommitted {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<WeightsCommitted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsCommitted>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsCommitted` variant.
pub(crate) fn publish_86(fields: &payloads_10::WeightsCommitted) -> EventRecord {
    let payloads_10::WeightsCommitted { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 86,
        padding: [0; 7],
        value: Payload {
            weights_committed: WeightsCommitted {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsRevealed {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUidStorageIndex,
    /// The `field_2` field of this event.
    pub field_2: h256::H256,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<WeightsRevealed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsRevealed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsRevealed` variant.
pub(crate) fn publish_87(fields: &payloads_10::WeightsRevealed) -> EventRecord {
    let payloads_10::WeightsRevealed { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 87,
        padding: [0; 7],
        value: Payload {
            weights_revealed: WeightsRevealed {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsBatchRevealed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsBatchRevealed {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: NetUid,
    /// The initialized bytes before `field_2`.
    pub padding_field_2: [u8; if size_of::<usize>() == 4 { 2 } else { 6 }],
    /// The `field_2` field of this event.
    pub field_2: Cursor<52>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 208 } else { 352 }],
}

const _: () = assert!(
    size_of::<WeightsBatchRevealed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsBatchRevealed>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsBatchRevealed` variant.
pub(crate) fn publish_88(fields: &payloads_11::WeightsBatchRevealed<'_>) -> EventRecord {
    let payloads_11::WeightsBatchRevealed { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 88,
        padding: [0; 7],
        value: Payload {
            weights_batch_revealed: WeightsBatchRevealed {
                field_0,
                field_1,
                padding_field_2: [0; if size_of::<usize>() == 4 { 2 } else { 6 }],
                field_2: Cursor::<52>::start_counted(&field_2.remaining()),
                padding: [0; if size_of::<usize>() == 4 { 208 } else { 352 }],
            },
        },
    }
}

/// The fixed C fields of the `BatchWeightsCompleted` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BatchWeightsCompleted {
    /// The `field_0` field of this event.
    pub field_0: Cursor<53>,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 212 } else { 360 }],
}

const _: () = assert!(
    size_of::<BatchWeightsCompleted>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BatchWeightsCompleted>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

/// Publishes the C event of the upstream `BatchWeightsCompleted` variant.
pub(crate) fn publish_89(fields: &payloads_11::BatchWeightsCompleted<'_>) -> EventRecord {
    let payloads_11::BatchWeightsCompleted { field_0, field_1 } = *fields;
    EventRecord {
        kind: 89,
        padding: [0; 7],
        value: Payload {
            batch_weights_completed: BatchWeightsCompleted {
                field_0: Cursor::<53>::start_counted(&field_0.remaining()),
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 212 } else { 360 }],
            },
        },
    }
}

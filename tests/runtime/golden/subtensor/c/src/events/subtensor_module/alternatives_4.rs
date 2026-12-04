//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_5, payloads_6};
use runtime_interface::registry::sp_arithmetic::per_things::per_u16::PerU16;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `MaxEpochsPerBlockSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxEpochsPerBlockSet {
    /// The `value` field of this event.
    pub value: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 263 } else { 431 }],
}

const _: () = assert!(
    size_of::<MaxEpochsPerBlockSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxEpochsPerBlockSet>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxEpochsPerBlockSet` variant.
pub(crate) fn publish_40(fields: payloads_5::MaxEpochsPerBlockSet) -> EventRecord {
    let payloads_5::MaxEpochsPerBlockSet { value } = fields;
    EventRecord {
        kind: 40,
        padding: [0; 7],
        value: Payload {
            max_epochs_per_block_set: MaxEpochsPerBlockSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 263 } else { 431 }],
            },
        },
    }
}

/// The fixed C fields of the `TxRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TxRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<TxRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TxRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TxRateLimitSet` variant.
pub(crate) fn publish_41(fields: payloads_5::TxRateLimitSet) -> EventRecord {
    let payloads_5::TxRateLimitSet { value } = fields;
    EventRecord {
        kind: 41,
        padding: [0; 7],
        value: Payload {
            tx_rate_limit_set: TxRateLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `TxDelegateTakeRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TxDelegateTakeRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<TxDelegateTakeRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TxDelegateTakeRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TxDelegateTakeRateLimitSet` variant.
pub(crate) fn publish_42(fields: payloads_5::TxDelegateTakeRateLimitSet) -> EventRecord {
    let payloads_5::TxDelegateTakeRateLimitSet { value } = fields;
    EventRecord {
        kind: 42,
        padding: [0; 7],
        value: Payload {
            tx_delegate_take_rate_limit_set: TxDelegateTakeRateLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `TxChildKeyTakeRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TxChildKeyTakeRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<TxChildKeyTakeRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TxChildKeyTakeRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TxChildKeyTakeRateLimitSet` variant.
pub(crate) fn publish_43(fields: payloads_5::TxChildKeyTakeRateLimitSet) -> EventRecord {
    let payloads_5::TxChildKeyTakeRateLimitSet { value } = fields;
    EventRecord {
        kind: 43,
        padding: [0; 7],
        value: Payload {
            tx_child_key_take_rate_limit_set: TxChildKeyTakeRateLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `AdminFreezeWindowSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AdminFreezeWindowSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<AdminFreezeWindowSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AdminFreezeWindowSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AdminFreezeWindowSet` variant.
pub(crate) fn publish_44(fields: payloads_5::AdminFreezeWindowSet) -> EventRecord {
    let payloads_5::AdminFreezeWindowSet { value } = fields;
    EventRecord {
        kind: 44,
        padding: [0; 7],
        value: Payload {
            admin_freeze_window_set: AdminFreezeWindowSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `OwnerHyperparamRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct OwnerHyperparamRateLimitSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<OwnerHyperparamRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<OwnerHyperparamRateLimitSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `OwnerHyperparamRateLimitSet` variant.
pub(crate) fn publish_45(fields: payloads_5::OwnerHyperparamRateLimitSet) -> EventRecord {
    let payloads_5::OwnerHyperparamRateLimitSet { value } = fields;
    EventRecord {
        kind: 45,
        padding: [0; 7],
        value: Payload {
            owner_hyperparam_rate_limit_set: OwnerHyperparamRateLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `MinChildKeyTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinChildKeyTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<MinChildKeyTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinChildKeyTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinChildKeyTakeSet` variant.
pub(crate) fn publish_46(fields: payloads_5::MinChildKeyTakeSet) -> EventRecord {
    let payloads_5::MinChildKeyTakeSet { value } = fields;
    EventRecord {
        kind: 46,
        padding: [0; 7],
        value: Payload {
            min_child_key_take_set: MinChildKeyTakeSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `MinChildKeyTakePerSubnetSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinChildKeyTakePerSubnetSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MinChildKeyTakePerSubnetSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinChildKeyTakePerSubnetSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinChildKeyTakePerSubnetSet` variant.
pub(crate) fn publish_47(fields: payloads_5::MinChildKeyTakePerSubnetSet) -> EventRecord {
    let payloads_5::MinChildKeyTakePerSubnetSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 47,
        padding: [0; 7],
        value: Payload {
            min_child_key_take_per_subnet_set: MinChildKeyTakePerSubnetSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxChildKeyTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxChildKeyTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<MaxChildKeyTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxChildKeyTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxChildKeyTakeSet` variant.
pub(crate) fn publish_48(fields: payloads_6::MaxChildKeyTakeSet) -> EventRecord {
    let payloads_6::MaxChildKeyTakeSet { value } = fields;
    EventRecord {
        kind: 48,
        padding: [0; 7],
        value: Payload {
            max_child_key_take_set: MaxChildKeyTakeSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `ChildKeyTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ChildKeyTakeSet {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<ChildKeyTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ChildKeyTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ChildKeyTakeSet` variant.
pub(crate) fn publish_49(fields: &payloads_6::ChildKeyTakeSet) -> EventRecord {
    let payloads_6::ChildKeyTakeSet { field_0, field_1 } = *fields;
    EventRecord {
        kind: 49,
        padding: [0; 7],
        value: Payload {
            child_key_take_set: ChildKeyTakeSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_3, payloads_4};
use runtime_interface::registry::sp_arithmetic::per_things::per_u16::PerU16;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `PrometheusServed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PrometheusServed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<PrometheusServed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<PrometheusServed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `PrometheusServed` variant.
pub(crate) fn publish_30(fields: &payloads_3::PrometheusServed) -> EventRecord {
    let payloads_3::PrometheusServed { field_0, field_1 } = *fields;
    EventRecord {
        kind: 30,
        padding: [0; 7],
        value: Payload {
            prometheus_served: PrometheusServed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

/// The fixed C fields of the `DelegateAdded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DelegateAdded {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The `field_2` field of this event.
    pub field_2: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 198 } else { 366 }],
}

const _: () = assert!(
    size_of::<DelegateAdded>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<DelegateAdded>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `DelegateAdded` variant.
pub(crate) fn publish_31(fields: &payloads_3::DelegateAdded) -> EventRecord {
    let payloads_3::DelegateAdded { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 31,
        padding: [0; 7],
        value: Payload {
            delegate_added: DelegateAdded {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `DefaultTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DefaultTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<DefaultTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<DefaultTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `DefaultTakeSet` variant.
pub(crate) fn publish_32(fields: payloads_4::DefaultTakeSet) -> EventRecord {
    let payloads_4::DefaultTakeSet { value } = fields;
    EventRecord {
        kind: 32,
        padding: [0; 7],
        value: Payload {
            default_take_set: DefaultTakeSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsVersionKeySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsVersionKeySet {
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
    size_of::<WeightsVersionKeySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsVersionKeySet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsVersionKeySet` variant.
pub(crate) fn publish_33(fields: payloads_4::WeightsVersionKeySet) -> EventRecord {
    let payloads_4::WeightsVersionKeySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 33,
        padding: [0; 7],
        value: Payload {
            weights_version_key_set: WeightsVersionKeySet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `MinDifficultySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinDifficultySet {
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
    size_of::<MinDifficultySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinDifficultySet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinDifficultySet` variant.
pub(crate) fn publish_34(fields: payloads_4::MinDifficultySet) -> EventRecord {
    let payloads_4::MinDifficultySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 34,
        padding: [0; 7],
        value: Payload {
            min_difficulty_set: MinDifficultySet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxDifficultySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxDifficultySet {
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
    size_of::<MaxDifficultySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxDifficultySet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxDifficultySet` variant.
pub(crate) fn publish_35(fields: payloads_4::MaxDifficultySet) -> EventRecord {
    let payloads_4::MaxDifficultySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 35,
        padding: [0; 7],
        value: Payload {
            max_difficulty_set: MaxDifficultySet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `ServingRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ServingRateLimitSet {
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
    size_of::<ServingRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ServingRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ServingRateLimitSet` variant.
pub(crate) fn publish_36(fields: payloads_4::ServingRateLimitSet) -> EventRecord {
    let payloads_4::ServingRateLimitSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 36,
        padding: [0; 7],
        value: Payload {
            serving_rate_limit_set: ServingRateLimitSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `BurnSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<BurnSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BurnSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BurnSet` variant.
pub(crate) fn publish_37(fields: payloads_4::BurnSet) -> EventRecord {
    let payloads_4::BurnSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 37,
        padding: [0; 7],
        value: Payload {
            burn_set: BurnSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxBurnSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxBurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<MaxBurnSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxBurnSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxBurnSet` variant.
pub(crate) fn publish_38(fields: payloads_4::MaxBurnSet) -> EventRecord {
    let payloads_4::MaxBurnSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 38,
        padding: [0; 7],
        value: Payload {
            max_burn_set: MaxBurnSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `MinBurnSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinBurnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; 6],
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 248 } else { 416 }],
}

const _: () = assert!(
    size_of::<MinBurnSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinBurnSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinBurnSet` variant.
pub(crate) fn publish_39(fields: payloads_4::MinBurnSet) -> EventRecord {
    let payloads_4::MinBurnSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 39,
        padding: [0; 7],
        value: Payload {
            min_burn_set: MinBurnSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_7, payloads_8};
use runtime_interface::registry::sp_arithmetic::per_things::per_u16::PerU16;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `NetworkImmunityPeriodSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkImmunityPeriodSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<NetworkImmunityPeriodSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkImmunityPeriodSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkImmunityPeriodSet` variant.
pub(crate) fn publish_60(fields: payloads_7::NetworkImmunityPeriodSet) -> EventRecord {
    let payloads_7::NetworkImmunityPeriodSet { value } = fields;
    EventRecord {
        kind: 60,
        padding: [0; 7],
        value: Payload {
            network_immunity_period_set: NetworkImmunityPeriodSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `StartCallDelaySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StartCallDelaySet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<StartCallDelaySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StartCallDelaySet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StartCallDelaySet` variant.
pub(crate) fn publish_61(fields: payloads_7::StartCallDelaySet) -> EventRecord {
    let payloads_7::StartCallDelaySet { value } = fields;
    EventRecord {
        kind: 61,
        padding: [0; 7],
        value: Payload {
            start_call_delay_set: StartCallDelaySet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkMinLockCostSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkMinLockCostSet {
    /// The `value` field of this event.
    pub value: TaoBalance,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<NetworkMinLockCostSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkMinLockCostSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkMinLockCostSet` variant.
pub(crate) fn publish_62(fields: payloads_7::NetworkMinLockCostSet) -> EventRecord {
    let payloads_7::NetworkMinLockCostSet { value } = fields;
    EventRecord {
        kind: 62,
        padding: [0; 7],
        value: Payload {
            network_min_lock_cost_set: NetworkMinLockCostSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetLimitSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<SubnetLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetLimitSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetLimitSet` variant.
pub(crate) fn publish_63(fields: payloads_7::SubnetLimitSet) -> EventRecord {
    let payloads_7::SubnetLimitSet { value } = fields;
    EventRecord {
        kind: 63,
        padding: [0; 7],
        value: Payload {
            subnet_limit_set: SubnetLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkLockCostReductionIntervalSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkLockCostReductionIntervalSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<NetworkLockCostReductionIntervalSet>()
        == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkLockCostReductionIntervalSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkLockCostReductionIntervalSet` variant.
pub(crate) fn publish_64(fields: payloads_8::NetworkLockCostReductionIntervalSet) -> EventRecord {
    let payloads_8::NetworkLockCostReductionIntervalSet { value } = fields;
    EventRecord {
        kind: 64,
        padding: [0; 7],
        value: Payload {
            network_lock_cost_reduction_interval_set: NetworkLockCostReductionIntervalSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `TakeDecreased` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TakeDecreased {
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
    size_of::<TakeDecreased>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TakeDecreased>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TakeDecreased` variant.
pub(crate) fn publish_65(fields: &payloads_8::TakeDecreased) -> EventRecord {
    let payloads_8::TakeDecreased { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 65,
        padding: [0; 7],
        value: Payload {
            take_decreased: TakeDecreased {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `TakeIncreased` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TakeIncreased {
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
    size_of::<TakeIncreased>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TakeIncreased>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TakeIncreased` variant.
pub(crate) fn publish_66(fields: &payloads_8::TakeIncreased) -> EventRecord {
    let payloads_8::TakeIncreased { field_0, field_1, field_2 } = *fields;
    EventRecord {
        kind: 66,
        padding: [0; 7],
        value: Payload {
            take_increased: TakeIncreased {
                field_0,
                field_1,
                field_2,
                padding: [0; if size_of::<usize>() == 4 { 198 } else { 366 }],
            },
        },
    }
}

/// The fixed C fields of the `HotkeySwapped` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct HotkeySwapped {
    /// The `coldkey` field of this event.
    pub coldkey: AccountId32,
    /// The `old_hotkey` field of this event.
    pub old_hotkey: AccountId32,
    /// The `new_hotkey` field of this event.
    pub new_hotkey: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 168 } else { 336 }],
}

const _: () = assert!(
    size_of::<HotkeySwapped>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<HotkeySwapped>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `HotkeySwapped` variant.
pub(crate) fn publish_67(fields: &payloads_8::HotkeySwapped) -> EventRecord {
    let payloads_8::HotkeySwapped { coldkey, old_hotkey, new_hotkey } = *fields;
    EventRecord {
        kind: 67,
        padding: [0; 7],
        value: Payload {
            hotkey_swapped: HotkeySwapped {
                coldkey,
                old_hotkey,
                new_hotkey,
                padding: [0; if size_of::<usize>() == 4 { 168 } else { 336 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxDelegateTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxDelegateTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<MaxDelegateTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxDelegateTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxDelegateTakeSet` variant.
pub(crate) fn publish_68(fields: payloads_8::MaxDelegateTakeSet) -> EventRecord {
    let payloads_8::MaxDelegateTakeSet { value } = fields;
    EventRecord {
        kind: 68,
        padding: [0; 7],
        value: Payload {
            max_delegate_take_set: MaxDelegateTakeSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `MinDelegateTakeSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinDelegateTakeSet {
    /// The `value` field of this event.
    pub value: PerU16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<MinDelegateTakeSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinDelegateTakeSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinDelegateTakeSet` variant.
pub(crate) fn publish_69(fields: payloads_8::MinDelegateTakeSet) -> EventRecord {
    let payloads_8::MinDelegateTakeSet { value } = fields;
    EventRecord {
        kind: 69,
        padding: [0; 7],
        value: Payload {
            min_delegate_take_set: MinDelegateTakeSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

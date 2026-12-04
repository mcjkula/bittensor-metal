//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_6, payloads_7};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::ResultKindRecord;

/// The fixed C fields of the `Sudid` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Sudid {
    /// The `value` field of this event.
    pub value: ResultKindRecord,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 257 } else { 425 }],
}

const _: () = assert!(
    size_of::<Sudid>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<Sudid>() == 1,
    "the initialized payload"
);

/// Publishes the C event of the upstream `Sudid` variant.
pub(crate) fn publish_50(fields: payloads_6::Sudid) -> EventRecord {
    let payloads_6::Sudid { value } = fields;
    EventRecord {
        kind: 50,
        padding: [0; 7],
        value: Payload {
            sudid: Sudid {
                value: ResultKindRecord::from(value),
                padding: [0; if size_of::<usize>() == 4 { 257 } else { 425 }],
            },
        },
    }
}

/// The fixed C fields of the `RegistrationAllowed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RegistrationAllowed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<RegistrationAllowed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RegistrationAllowed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RegistrationAllowed` variant.
pub(crate) fn publish_51(fields: payloads_6::RegistrationAllowed) -> EventRecord {
    let payloads_6::RegistrationAllowed { field_0, field_1 } = fields;
    EventRecord {
        kind: 51,
        padding: [0; 7],
        value: Payload {
            registration_allowed: RegistrationAllowed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `PowRegistrationAllowed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct PowRegistrationAllowed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<PowRegistrationAllowed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<PowRegistrationAllowed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `PowRegistrationAllowed` variant.
pub(crate) fn publish_52(fields: payloads_6::PowRegistrationAllowed) -> EventRecord {
    let payloads_6::PowRegistrationAllowed { field_0, field_1 } = fields;
    EventRecord {
        kind: 52,
        padding: [0; 7],
        value: Payload {
            pow_registration_allowed: PowRegistrationAllowed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `TempoSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct TempoSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<TempoSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<TempoSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `TempoSet` variant.
pub(crate) fn publish_53(fields: payloads_6::TempoSet) -> EventRecord {
    let payloads_6::TempoSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 53,
        padding: [0; 7],
        value: Payload {
            tempo_set: TempoSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `RAORecycledForRegistrationSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RaoRecycledForRegistrationSet {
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
    size_of::<RaoRecycledForRegistrationSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RaoRecycledForRegistrationSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RAORecycledForRegistrationSet` variant.
pub(crate) fn publish_54(fields: payloads_6::RaoRecycledForRegistrationSet) -> EventRecord {
    let payloads_6::RaoRecycledForRegistrationSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 54,
        padding: [0; 7],
        value: Payload {
            rao_recycled_for_registration_set: RaoRecycledForRegistrationSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `StakeThresholdSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct StakeThresholdSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<StakeThresholdSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<StakeThresholdSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `StakeThresholdSet` variant.
pub(crate) fn publish_55(fields: payloads_6::StakeThresholdSet) -> EventRecord {
    let payloads_6::StakeThresholdSet { value } = fields;
    EventRecord {
        kind: 55,
        padding: [0; 7],
        value: Payload {
            stake_threshold_set: StakeThresholdSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

/// The fixed C fields of the `AdjustmentAlphaSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AdjustmentAlphaSet {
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
    size_of::<AdjustmentAlphaSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AdjustmentAlphaSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AdjustmentAlphaSet` variant.
pub(crate) fn publish_56(fields: payloads_7::AdjustmentAlphaSet) -> EventRecord {
    let payloads_7::AdjustmentAlphaSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 56,
        padding: [0; 7],
        value: Payload {
            adjustment_alpha_set: AdjustmentAlphaSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `Faucet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Faucet {
    /// The `field_0` field of this event.
    pub field_0: AccountId32,
    /// The `field_1` field of this event.
    pub field_1: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 224 } else { 392 }],
}

const _: () = assert!(
    size_of::<Faucet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<Faucet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `Faucet` variant.
pub(crate) fn publish_57(fields: &payloads_7::Faucet) -> EventRecord {
    let payloads_7::Faucet { field_0, field_1 } = *fields;
    EventRecord {
        kind: 57,
        padding: [0; 7],
        value: Payload {
            faucet: Faucet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 224 } else { 392 }],
            },
        },
    }
}

/// The fixed C fields of the `SubnetOwnerCutSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct SubnetOwnerCutSet {
    /// The `value` field of this event.
    pub value: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 262 } else { 430 }],
}

const _: () = assert!(
    size_of::<SubnetOwnerCutSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<SubnetOwnerCutSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `SubnetOwnerCutSet` variant.
pub(crate) fn publish_58(fields: payloads_7::SubnetOwnerCutSet) -> EventRecord {
    let payloads_7::SubnetOwnerCutSet { value } = fields;
    EventRecord {
        kind: 58,
        padding: [0; 7],
        value: Payload {
            subnet_owner_cut_set: SubnetOwnerCutSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 262 } else { 430 }],
            },
        },
    }
}

/// The fixed C fields of the `NetworkRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct NetworkRateLimitSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 256 } else { 424 }],
}

const _: () = assert!(
    size_of::<NetworkRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<NetworkRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `NetworkRateLimitSet` variant.
pub(crate) fn publish_59(fields: payloads_7::NetworkRateLimitSet) -> EventRecord {
    let payloads_7::NetworkRateLimitSet { value } = fields;
    EventRecord {
        kind: 59,
        padding: [0; 7],
        value: Payload {
            network_rate_limit_set: NetworkRateLimitSet {
                value,
                padding: [0; if size_of::<usize>() == 4 { 256 } else { 424 }],
            },
        },
    }
}

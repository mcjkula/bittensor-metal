//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_2, payloads_3};
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `MinAllowedWeightSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MinAllowedWeightSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MinAllowedWeightSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MinAllowedWeightSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MinAllowedWeightSet` variant.
pub(crate) fn publish_20(fields: payloads_2::MinAllowedWeightSet) -> EventRecord {
    let payloads_2::MinAllowedWeightSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 20,
        padding: [0; 7],
        value: Payload {
            min_allowed_weight_set: MinAllowedWeightSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `ValidatorPruneLenSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ValidatorPruneLenSet {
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
    size_of::<ValidatorPruneLenSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ValidatorPruneLenSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ValidatorPruneLenSet` variant.
pub(crate) fn publish_21(fields: payloads_2::ValidatorPruneLenSet) -> EventRecord {
    let payloads_2::ValidatorPruneLenSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 21,
        padding: [0; 7],
        value: Payload {
            validator_prune_len_set: ValidatorPruneLenSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `ScalingLawPowerSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ScalingLawPowerSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<ScalingLawPowerSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ScalingLawPowerSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ScalingLawPowerSet` variant.
pub(crate) fn publish_22(fields: payloads_2::ScalingLawPowerSet) -> EventRecord {
    let payloads_2::ScalingLawPowerSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 22,
        padding: [0; 7],
        value: Payload {
            scaling_law_power_set: ScalingLawPowerSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `WeightsSetRateLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct WeightsSetRateLimitSet {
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
    size_of::<WeightsSetRateLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<WeightsSetRateLimitSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `WeightsSetRateLimitSet` variant.
pub(crate) fn publish_23(fields: payloads_2::WeightsSetRateLimitSet) -> EventRecord {
    let payloads_2::WeightsSetRateLimitSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 23,
        padding: [0; 7],
        value: Payload {
            weights_set_rate_limit_set: WeightsSetRateLimitSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `ImmunityPeriodSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ImmunityPeriodSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<ImmunityPeriodSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ImmunityPeriodSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ImmunityPeriodSet` variant.
pub(crate) fn publish_24(fields: payloads_3::ImmunityPeriodSet) -> EventRecord {
    let payloads_3::ImmunityPeriodSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 24,
        padding: [0; 7],
        value: Payload {
            immunity_period_set: ImmunityPeriodSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `BondsMovingAverageSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BondsMovingAverageSet {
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
    size_of::<BondsMovingAverageSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BondsMovingAverageSet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BondsMovingAverageSet` variant.
pub(crate) fn publish_25(fields: payloads_3::BondsMovingAverageSet) -> EventRecord {
    let payloads_3::BondsMovingAverageSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 25,
        padding: [0; 7],
        value: Payload {
            bonds_moving_average_set: BondsMovingAverageSet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `BondsPenaltySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BondsPenaltySet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<BondsPenaltySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BondsPenaltySet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BondsPenaltySet` variant.
pub(crate) fn publish_26(fields: payloads_3::BondsPenaltySet) -> EventRecord {
    let payloads_3::BondsPenaltySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 26,
        padding: [0; 7],
        value: Payload {
            bonds_penalty_set: BondsPenaltySet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `BondsResetOnSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct BondsResetOnSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 261 } else { 429 }],
}

const _: () = assert!(
    size_of::<BondsResetOnSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<BondsResetOnSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `BondsResetOnSet` variant.
pub(crate) fn publish_27(fields: payloads_3::BondsResetOnSet) -> EventRecord {
    let payloads_3::BondsResetOnSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 27,
        padding: [0; 7],
        value: Payload {
            bonds_reset_on_set: BondsResetOnSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 261 } else { 429 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxAllowedValidatorsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxAllowedValidatorsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MaxAllowedValidatorsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxAllowedValidatorsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxAllowedValidatorsSet` variant.
pub(crate) fn publish_28(fields: payloads_3::MaxAllowedValidatorsSet) -> EventRecord {
    let payloads_3::MaxAllowedValidatorsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 28,
        padding: [0; 7],
        value: Payload {
            max_allowed_validators_set: MaxAllowedValidatorsSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `AxonServed` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AxonServed {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: AccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 230 } else { 398 }],
}

const _: () = assert!(
    size_of::<AxonServed>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AxonServed>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AxonServed` variant.
pub(crate) fn publish_29(fields: &payloads_3::AxonServed) -> EventRecord {
    let payloads_3::AxonServed { field_0, field_1 } = *fields;
    EventRecord {
        kind: 29,
        padding: [0; 7],
        value: Payload {
            axon_served: AxonServed {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 230 } else { 398 }],
            },
        },
    }
}

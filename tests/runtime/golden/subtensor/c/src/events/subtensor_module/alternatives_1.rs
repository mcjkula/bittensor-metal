//! The C alternatives of `Event`.

use runtime_interface::events::subtensor_module::{payloads_1, payloads_2};
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

use crate::events::subtensor_module::{EventRecord, Payload};

/// The fixed C fields of the `MaxAllowedUidsSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxAllowedUidsSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MaxAllowedUidsSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxAllowedUidsSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxAllowedUidsSet` variant.
pub(crate) fn publish_10(fields: payloads_1::MaxAllowedUidsSet) -> EventRecord {
    let payloads_1::MaxAllowedUidsSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 10,
        padding: [0; 7],
        value: Payload {
            max_allowed_uids_set: MaxAllowedUidsSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxWeightLimitSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxWeightLimitSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MaxWeightLimitSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxWeightLimitSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxWeightLimitSet` variant.
pub(crate) fn publish_11(fields: payloads_1::MaxWeightLimitSet) -> EventRecord {
    let payloads_1::MaxWeightLimitSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 11,
        padding: [0; 7],
        value: Payload {
            max_weight_limit_set: MaxWeightLimitSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `DifficultySet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct DifficultySet {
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
    size_of::<DifficultySet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<DifficultySet>() == 8,
    "the initialized payload"
);

/// Publishes the C event of the upstream `DifficultySet` variant.
pub(crate) fn publish_12(fields: payloads_1::DifficultySet) -> EventRecord {
    let payloads_1::DifficultySet { field_0, field_1 } = fields;
    EventRecord {
        kind: 12,
        padding: [0; 7],
        value: Payload {
            difficulty_set: DifficultySet {
                field_0,
                padding_field_1: [0; 6],
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 248 } else { 416 }],
            },
        },
    }
}

/// The fixed C fields of the `AdjustmentIntervalSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AdjustmentIntervalSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<AdjustmentIntervalSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AdjustmentIntervalSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AdjustmentIntervalSet` variant.
pub(crate) fn publish_13(fields: payloads_1::AdjustmentIntervalSet) -> EventRecord {
    let payloads_1::AdjustmentIntervalSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 13,
        padding: [0; 7],
        value: Payload {
            adjustment_interval_set: AdjustmentIntervalSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `RegistrationPerIntervalSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RegistrationPerIntervalSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<RegistrationPerIntervalSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RegistrationPerIntervalSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RegistrationPerIntervalSet` variant.
pub(crate) fn publish_14(fields: payloads_1::RegistrationPerIntervalSet) -> EventRecord {
    let payloads_1::RegistrationPerIntervalSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 14,
        padding: [0; 7],
        value: Payload {
            registration_per_interval_set: RegistrationPerIntervalSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `MaxRegistrationsPerBlockSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxRegistrationsPerBlockSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<MaxRegistrationsPerBlockSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<MaxRegistrationsPerBlockSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `MaxRegistrationsPerBlockSet` variant.
pub(crate) fn publish_15(fields: payloads_1::MaxRegistrationsPerBlockSet) -> EventRecord {
    let payloads_1::MaxRegistrationsPerBlockSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 15,
        padding: [0; 7],
        value: Payload {
            max_registrations_per_block_set: MaxRegistrationsPerBlockSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `ActivityCutoffSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ActivityCutoffSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<ActivityCutoffSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<ActivityCutoffSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `ActivityCutoffSet` variant.
pub(crate) fn publish_16(fields: payloads_2::ActivityCutoffSet) -> EventRecord {
    let payloads_2::ActivityCutoffSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 16,
        padding: [0; 7],
        value: Payload {
            activity_cutoff_set: ActivityCutoffSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `RhoSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct RhoSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<RhoSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<RhoSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `RhoSet` variant.
pub(crate) fn publish_17(fields: payloads_2::RhoSet) -> EventRecord {
    let payloads_2::RhoSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 17,
        padding: [0; 7],
        value: Payload {
            rho_set: RhoSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `AlphaSigmoidSteepnessSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct AlphaSigmoidSteepnessSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: i16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<AlphaSigmoidSteepnessSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<AlphaSigmoidSteepnessSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `AlphaSigmoidSteepnessSet` variant.
pub(crate) fn publish_18(fields: payloads_2::AlphaSigmoidSteepnessSet) -> EventRecord {
    let payloads_2::AlphaSigmoidSteepnessSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 18,
        padding: [0; 7],
        value: Payload {
            alpha_sigmoid_steepness_set: AlphaSigmoidSteepnessSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

/// The fixed C fields of the `KappaSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct KappaSet {
    /// The `field_0` field of this event.
    pub field_0: NetUid,
    /// The `field_1` field of this event.
    pub field_1: u16,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 260 } else { 428 }],
}

const _: () = assert!(
    size_of::<KappaSet>() == if size_of::<usize>() == 4 { 264 } else { 432 }
        && align_of::<KappaSet>() == 2,
    "the initialized payload"
);

/// Publishes the C event of the upstream `KappaSet` variant.
pub(crate) fn publish_19(fields: payloads_2::KappaSet) -> EventRecord {
    let payloads_2::KappaSet { field_0, field_1 } = fields;
    EventRecord {
        kind: 19,
        padding: [0; 7],
        value: Payload {
            kappa_set: KappaSet {
                field_0,
                field_1,
                padding: [0; if size_of::<usize>() == 4 { 260 } else { 428 }],
            },
        },
    }
}

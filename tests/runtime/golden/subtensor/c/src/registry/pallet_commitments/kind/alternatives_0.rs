//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_0, payloads_1};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw1` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw1 {
    /// The `value` field of this event.
    pub value: u8,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 127],
}

const _: () =
    assert!(size_of::<Raw1>() == 128 && align_of::<Raw1>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw1` variant.
pub(crate) fn publish_2(fields: payloads_0::Raw1) -> KindRecord {
    let payloads_0::Raw1 { value } = fields;
    KindRecord {
        kind: 2,
        padding: [0; 7],
        value: Payload { raw1: Raw1 { value, padding: [0; 127] } },
    }
}

/// The fixed C fields of the `Raw2` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw2 {
    /// The `value` field of this event.
    pub value: [u8; 2],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 126],
}

const _: () =
    assert!(size_of::<Raw2>() == 128 && align_of::<Raw2>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw2` variant.
pub(crate) fn publish_3(fields: payloads_0::Raw2) -> KindRecord {
    let payloads_0::Raw2 { value } = fields;
    KindRecord {
        kind: 3,
        padding: [0; 7],
        value: Payload { raw2: Raw2 { value, padding: [0; 126] } },
    }
}

/// The fixed C fields of the `Raw3` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw3 {
    /// The `value` field of this event.
    pub value: [u8; 3],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 125],
}

const _: () =
    assert!(size_of::<Raw3>() == 128 && align_of::<Raw3>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw3` variant.
pub(crate) fn publish_4(fields: payloads_0::Raw3) -> KindRecord {
    let payloads_0::Raw3 { value } = fields;
    KindRecord {
        kind: 4,
        padding: [0; 7],
        value: Payload { raw3: Raw3 { value, padding: [0; 125] } },
    }
}

/// The fixed C fields of the `Raw4` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw4 {
    /// The `value` field of this event.
    pub value: [u8; 4],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 124],
}

const _: () =
    assert!(size_of::<Raw4>() == 128 && align_of::<Raw4>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw4` variant.
pub(crate) fn publish_5(fields: payloads_0::Raw4) -> KindRecord {
    let payloads_0::Raw4 { value } = fields;
    KindRecord {
        kind: 5,
        padding: [0; 7],
        value: Payload { raw4: Raw4 { value, padding: [0; 124] } },
    }
}

/// The fixed C fields of the `Raw5` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw5 {
    /// The `value` field of this event.
    pub value: [u8; 5],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 123],
}

const _: () =
    assert!(size_of::<Raw5>() == 128 && align_of::<Raw5>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw5` variant.
pub(crate) fn publish_6(fields: payloads_0::Raw5) -> KindRecord {
    let payloads_0::Raw5 { value } = fields;
    KindRecord {
        kind: 6,
        padding: [0; 7],
        value: Payload { raw5: Raw5 { value, padding: [0; 123] } },
    }
}

/// The fixed C fields of the `Raw6` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw6 {
    /// The `value` field of this event.
    pub value: [u8; 6],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 122],
}

const _: () =
    assert!(size_of::<Raw6>() == 128 && align_of::<Raw6>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw6` variant.
pub(crate) fn publish_7(fields: payloads_0::Raw6) -> KindRecord {
    let payloads_0::Raw6 { value } = fields;
    KindRecord {
        kind: 7,
        padding: [0; 7],
        value: Payload { raw6: Raw6 { value, padding: [0; 122] } },
    }
}

/// The fixed C fields of the `Raw7` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw7 {
    /// The `value` field of this event.
    pub value: [u8; 7],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 121],
}

const _: () =
    assert!(size_of::<Raw7>() == 128 && align_of::<Raw7>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw7` variant.
pub(crate) fn publish_8(fields: payloads_1::Raw7) -> KindRecord {
    let payloads_1::Raw7 { value } = fields;
    KindRecord {
        kind: 8,
        padding: [0; 7],
        value: Payload { raw7: Raw7 { value, padding: [0; 121] } },
    }
}

/// The fixed C fields of the `Raw8` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw8 {
    /// The `value` field of this event.
    pub value: [u8; 8],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 120],
}

const _: () =
    assert!(size_of::<Raw8>() == 128 && align_of::<Raw8>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw8` variant.
pub(crate) fn publish_9(fields: payloads_1::Raw8) -> KindRecord {
    let payloads_1::Raw8 { value } = fields;
    KindRecord {
        kind: 9,
        padding: [0; 7],
        value: Payload { raw8: Raw8 { value, padding: [0; 120] } },
    }
}

/// The fixed C fields of the `Raw9` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw9 {
    /// The `value` field of this event.
    pub value: [u8; 9],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 119],
}

const _: () =
    assert!(size_of::<Raw9>() == 128 && align_of::<Raw9>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw9` variant.
pub(crate) fn publish_10(fields: payloads_1::Raw9) -> KindRecord {
    let payloads_1::Raw9 { value } = fields;
    KindRecord {
        kind: 10,
        padding: [0; 7],
        value: Payload { raw9: Raw9 { value, padding: [0; 119] } },
    }
}

/// The fixed C fields of the `Raw10` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw10 {
    /// The `value` field of this event.
    pub value: [u8; 10],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 118],
}

const _: () =
    assert!(size_of::<Raw10>() == 128 && align_of::<Raw10>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw10` variant.
pub(crate) fn publish_11(fields: payloads_1::Raw10) -> KindRecord {
    let payloads_1::Raw10 { value } = fields;
    KindRecord {
        kind: 11,
        padding: [0; 7],
        value: Payload { raw10: Raw10 { value, padding: [0; 118] } },
    }
}

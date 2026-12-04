//! The C alternatives of `Kind`.

use runtime_interface::registry::pallet_commitments::kind::{payloads_1, payloads_2};

use crate::registry::pallet_commitments::kind::{KindRecord, Payload};

/// The fixed C fields of the `Raw11` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw11 {
    /// The `value` field of this event.
    pub value: [u8; 11],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 117],
}

const _: () =
    assert!(size_of::<Raw11>() == 128 && align_of::<Raw11>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw11` variant.
pub(crate) fn publish_12(fields: payloads_1::Raw11) -> KindRecord {
    let payloads_1::Raw11 { value } = fields;
    KindRecord {
        kind: 12,
        padding: [0; 7],
        value: Payload { raw11: Raw11 { value, padding: [0; 117] } },
    }
}

/// The fixed C fields of the `Raw12` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw12 {
    /// The `value` field of this event.
    pub value: [u8; 12],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 116],
}

const _: () =
    assert!(size_of::<Raw12>() == 128 && align_of::<Raw12>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw12` variant.
pub(crate) fn publish_13(fields: payloads_1::Raw12) -> KindRecord {
    let payloads_1::Raw12 { value } = fields;
    KindRecord {
        kind: 13,
        padding: [0; 7],
        value: Payload { raw12: Raw12 { value, padding: [0; 116] } },
    }
}

/// The fixed C fields of the `Raw13` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw13 {
    /// The `value` field of this event.
    pub value: [u8; 13],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 115],
}

const _: () =
    assert!(size_of::<Raw13>() == 128 && align_of::<Raw13>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw13` variant.
pub(crate) fn publish_14(fields: payloads_1::Raw13) -> KindRecord {
    let payloads_1::Raw13 { value } = fields;
    KindRecord {
        kind: 14,
        padding: [0; 7],
        value: Payload { raw13: Raw13 { value, padding: [0; 115] } },
    }
}

/// The fixed C fields of the `Raw14` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw14 {
    /// The `value` field of this event.
    pub value: [u8; 14],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 114],
}

const _: () =
    assert!(size_of::<Raw14>() == 128 && align_of::<Raw14>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw14` variant.
pub(crate) fn publish_15(fields: payloads_1::Raw14) -> KindRecord {
    let payloads_1::Raw14 { value } = fields;
    KindRecord {
        kind: 15,
        padding: [0; 7],
        value: Payload { raw14: Raw14 { value, padding: [0; 114] } },
    }
}

/// The fixed C fields of the `Raw15` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw15 {
    /// The `value` field of this event.
    pub value: [u8; 15],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 113],
}

const _: () =
    assert!(size_of::<Raw15>() == 128 && align_of::<Raw15>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw15` variant.
pub(crate) fn publish_16(fields: payloads_2::Raw15) -> KindRecord {
    let payloads_2::Raw15 { value } = fields;
    KindRecord {
        kind: 16,
        padding: [0; 7],
        value: Payload { raw15: Raw15 { value, padding: [0; 113] } },
    }
}

/// The fixed C fields of the `Raw16` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw16 {
    /// The `value` field of this event.
    pub value: [u8; 16],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 112],
}

const _: () =
    assert!(size_of::<Raw16>() == 128 && align_of::<Raw16>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw16` variant.
pub(crate) fn publish_17(fields: payloads_2::Raw16) -> KindRecord {
    let payloads_2::Raw16 { value } = fields;
    KindRecord {
        kind: 17,
        padding: [0; 7],
        value: Payload { raw16: Raw16 { value, padding: [0; 112] } },
    }
}

/// The fixed C fields of the `Raw17` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw17 {
    /// The `value` field of this event.
    pub value: [u8; 17],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 111],
}

const _: () =
    assert!(size_of::<Raw17>() == 128 && align_of::<Raw17>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw17` variant.
pub(crate) fn publish_18(fields: &payloads_2::Raw17) -> KindRecord {
    let payloads_2::Raw17 { value } = *fields;
    KindRecord {
        kind: 18,
        padding: [0; 7],
        value: Payload { raw17: Raw17 { value, padding: [0; 111] } },
    }
}

/// The fixed C fields of the `Raw18` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw18 {
    /// The `value` field of this event.
    pub value: [u8; 18],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 110],
}

const _: () =
    assert!(size_of::<Raw18>() == 128 && align_of::<Raw18>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw18` variant.
pub(crate) fn publish_19(fields: &payloads_2::Raw18) -> KindRecord {
    let payloads_2::Raw18 { value } = *fields;
    KindRecord {
        kind: 19,
        padding: [0; 7],
        value: Payload { raw18: Raw18 { value, padding: [0; 110] } },
    }
}

/// The fixed C fields of the `Raw19` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw19 {
    /// The `value` field of this event.
    pub value: [u8; 19],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 109],
}

const _: () =
    assert!(size_of::<Raw19>() == 128 && align_of::<Raw19>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw19` variant.
pub(crate) fn publish_20(fields: &payloads_2::Raw19) -> KindRecord {
    let payloads_2::Raw19 { value } = *fields;
    KindRecord {
        kind: 20,
        padding: [0; 7],
        value: Payload { raw19: Raw19 { value, padding: [0; 109] } },
    }
}

/// The fixed C fields of the `Raw20` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct Raw20 {
    /// The `value` field of this event.
    pub value: [u8; 20],
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 108],
}

const _: () =
    assert!(size_of::<Raw20>() == 128 && align_of::<Raw20>() == 1, "the initialized payload");

/// Publishes the C event of the upstream `Raw20` variant.
pub(crate) fn publish_21(fields: &payloads_2::Raw20) -> KindRecord {
    let payloads_2::Raw20 { value } = *fields;
    KindRecord {
        kind: 21,
        padding: [0; 7],
        value: Payload { raw20: Raw20 { value, padding: [0; 108] } },
    }
}

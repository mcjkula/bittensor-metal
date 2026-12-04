//! The C alternatives of `Event`.

/// The fixed C fields of the `MaxExtrinsicWeightSet` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct MaxExtrinsicWeightSet {
    /// The `value` field of this event.
    pub value: u64,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 56],
}

const _: () = assert!(
    size_of::<MaxExtrinsicWeightSet>() == 64 && align_of::<MaxExtrinsicWeightSet>() == 8,
    "the initialized payload"
);

/// The fixed C fields of the `ExtrinsicWeightExceeded` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct ExtrinsicWeightExceeded {
    /// The `index` field of this event.
    pub index: u32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 60],
}

const _: () = assert!(
    size_of::<ExtrinsicWeightExceeded>() == 64 && align_of::<ExtrinsicWeightExceeded>() == 4,
    "the initialized payload"
);

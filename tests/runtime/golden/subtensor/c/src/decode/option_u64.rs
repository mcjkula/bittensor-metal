//! The C layout of an optional unsigned integer.

/// The C representation of an optional `u64`.
#[repr(C)]
pub struct OptionalU64 {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; size_of::<u64>() - 1],
    /// The integer payload.
    pub value: u64,
}

const _: () = assert!(
    size_of::<OptionalU64>() == 2 * size_of::<u64>()
        && align_of::<OptionalU64>() == align_of::<u64>()
        && core::mem::offset_of!(OptionalU64, value) == size_of::<u64>(),
    "the tag and aligned integer"
);

impl From<Option<u64>> for OptionalU64 {
    fn from(value: Option<u64>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, 0),
        };
        Self { kind, padding: [0; size_of::<u64>() - 1], value }
    }
}

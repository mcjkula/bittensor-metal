//! The C layout of an optional unsigned integer.

/// The C representation of an optional `u32`.
#[repr(C)]
pub struct OptionalU32 {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; size_of::<u32>() - 1],
    /// The integer payload.
    pub value: u32,
}

const _: () = assert!(
    size_of::<OptionalU32>() == 2 * size_of::<u32>()
        && align_of::<OptionalU32>() == align_of::<u32>()
        && core::mem::offset_of!(OptionalU32, value) == size_of::<u32>(),
    "the tag and aligned integer"
);

impl From<Option<u32>> for OptionalU32 {
    fn from(value: Option<u32>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, 0),
        };
        Self { kind, padding: [0; size_of::<u32>() - 1], value }
    }
}

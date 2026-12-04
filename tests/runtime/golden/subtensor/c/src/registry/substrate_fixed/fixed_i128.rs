//! The type `substrate_fixed::FixedI128`.

use runtime_interface::registry::substrate_fixed::fixed_i128::FixedI128;

/// The C representation of an optional `substrate_fixed::FixedI128`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalFixedI128 {
    /// The SCALE variant index.
    pub kind: u8,
    /// The payload bytes, all zero for tag zero.
    pub value: FixedI128,
}

const _: () = assert!(
    size_of::<OptionalFixedI128>() == 17 && align_of::<OptionalFixedI128>() == 1,
    "the tag and its aligned payload"
);

impl From<Option<FixedI128>> for OptionalFixedI128 {
    fn from(value: Option<FixedI128>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, FixedI128 { bits: [0; 16] }),
        };
        Self { kind, value }
    }
}

//! The type `sp_arithmetic::per_things::Permill`.

use runtime_interface::registry::sp_arithmetic::per_things::permill::Permill;

/// The C representation of an optional `sp_arithmetic::per_things::Permill`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalPermill {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 3],
    /// The payload bytes, all zero for tag zero.
    pub value: Permill,
}

const _: () = assert!(
    size_of::<OptionalPermill>() == 8 && align_of::<OptionalPermill>() == 4,
    "the tag and its aligned payload"
);

impl From<Option<Permill>> for OptionalPermill {
    fn from(value: Option<Permill>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, Permill { value: 0 }),
        };
        Self { kind, padding: [0; 3], value }
    }
}

//! The type `primitive_types::H160`.

use runtime_interface::registry::primitive_types::h160;

/// The C representation of an optional `primitive_types::H160`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalH160 {
    /// The SCALE variant index.
    pub kind: u8,
    /// The payload bytes, all zero for tag zero.
    pub value: h160::H160,
}

const _: () = assert!(
    size_of::<OptionalH160>() == 21 && align_of::<OptionalH160>() == 1,
    "the tag and its aligned payload"
);

impl From<Option<h160::H160>> for OptionalH160 {
    fn from(value: Option<h160::H160>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, h160::H160 { value: [0; 20] }),
        };
        Self { kind, value }
    }
}

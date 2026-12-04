//! The type `substrate_fixed::FixedI64`.

use crate::fixed::{self, DecodeError};

/// The layout of `substrate_fixed::FixedI64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FixedI64 {
    /// The field `bits`, of type `i64`.
    pub bits: i64,
}

const _: () = assert!(
    size_of::<FixedI64>() == 8,
    "`BittensorMetalNodeSubtensorSubstrateFixedFixedI64` is 8 bytes"
);
const _: () = assert!(
    align_of::<FixedI64>() == 8,
    "`BittensorMetalNodeSubtensorSubstrateFixedFixedI64` is aligned to 8"
);

impl FixedI64 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bits, rest) = fixed::scalar::<i64>(rest)?;
        Ok((Self { bits }, rest))
    }
}

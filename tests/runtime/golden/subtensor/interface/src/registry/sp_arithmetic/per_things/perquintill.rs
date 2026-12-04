//! The type `sp_arithmetic::per_things::Perquintill`.

use crate::fixed::{self, DecodeError};

/// The layout of `sp_arithmetic::per_things::Perquintill`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Perquintill {
    /// The field `value`, of type `u64`.
    pub value: u64,
}

const _: () = assert!(
    size_of::<Perquintill>() == 8,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPerquintill` is 8 bytes"
);
const _: () = assert!(
    align_of::<Perquintill>() == 8,
    "`BittensorMetalNodeSubtensorSpArithmeticPerThingsPerquintill` is aligned to 8"
);

impl Perquintill {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { value }, rest))
    }
}

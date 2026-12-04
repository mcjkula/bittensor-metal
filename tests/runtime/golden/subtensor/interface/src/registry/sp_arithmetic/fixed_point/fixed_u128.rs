//! The type `sp_arithmetic::fixed_point::FixedU128`.

use crate::fixed::{self, DecodeError};

/// The layout of `sp_arithmetic::fixed_point::FixedU128`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FixedU128 {
    /// The field `value`, of type `u128`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<FixedU128>() == 16,
    "`BittensorMetalNodeSubtensorSpArithmeticFixedPointFixedU128` is 16 bytes"
);
const _: () = assert!(
    align_of::<FixedU128>() == 1,
    "`BittensorMetalNodeSubtensorSpArithmeticFixedPointFixedU128` is aligned to 1"
);

impl FixedU128 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        Ok((Self { value }, rest))
    }
}

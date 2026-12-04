//! The type `share_pool::SafeFloat`.

use crate::fixed::{self, DecodeError};

/// The layout of `share_pool::SafeFloat`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SafeFloat {
    /// The field `mantissa`, of type `u128`.
    pub mantissa: [u8; Self::MANTISSA_BYTES],
    /// The field `exponent`, of type `i64`.
    pub exponent: i64,
}

const _: () = assert!(
    size_of::<SafeFloat>() == 24,
    "`BittensorMetalNodeSubtensorSharePoolSafeFloat` is 24 bytes"
);
const _: () = assert!(
    align_of::<SafeFloat>() == 8,
    "`BittensorMetalNodeSubtensorSharePoolSafeFloat` is aligned to 8"
);

impl SafeFloat {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// The elements of the field `mantissa`.
    pub const MANTISSA_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (mantissa, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        let (exponent, rest) = fixed::scalar::<i64>(rest)?;
        Ok((Self { mantissa, exponent }, rest))
    }
}

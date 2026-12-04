//! The type `ethbloom::Bloom`.

use crate::fixed::{self, DecodeError};

/// The layout of `ethbloom::Bloom`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Bloom {
    /// The field `value`, of type `[u8; 256]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () =
    assert!(size_of::<Bloom>() == 256, "`BittensorMetalNodeSubtensorEthbloomBloom` is 256 bytes");
const _: () =
    assert!(align_of::<Bloom>() == 1, "`BittensorMetalNodeSubtensorEthbloomBloom` is aligned to 1");

impl Bloom {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 256;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 256;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 256])?;
        Ok((Self { value }, rest))
    }
}

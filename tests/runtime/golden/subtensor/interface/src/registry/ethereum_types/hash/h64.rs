//! The type `ethereum_types::hash::H64`.

use crate::fixed::{self, DecodeError};

/// The layout of `ethereum_types::hash::H64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct H64 {
    /// The field `value`, of type `[u8; 8]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () =
    assert!(size_of::<H64>() == 8, "`BittensorMetalNodeSubtensorEthereumTypesHashH64` is 8 bytes");
const _: () = assert!(
    align_of::<H64>() == 1,
    "`BittensorMetalNodeSubtensorEthereumTypesHashH64` is aligned to 1"
);

impl H64 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
        Ok((Self { value }, rest))
    }
}

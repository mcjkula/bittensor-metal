//! The type `sp_core::crypto::KeyTypeId`.

use crate::fixed::{self, DecodeError};

/// The layout of `sp_core::crypto::KeyTypeId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct KeyTypeId {
    /// The field `value`, of type `[u8; 4]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<KeyTypeId>() == 4,
    "`BittensorMetalNodeSubtensorSpCoreCryptoKeyTypeId` is 4 bytes"
);
const _: () = assert!(
    align_of::<KeyTypeId>() == 1,
    "`BittensorMetalNodeSubtensorSpCoreCryptoKeyTypeId` is aligned to 1"
);

impl KeyTypeId {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 4])?;
        Ok((Self { value }, rest))
    }
}

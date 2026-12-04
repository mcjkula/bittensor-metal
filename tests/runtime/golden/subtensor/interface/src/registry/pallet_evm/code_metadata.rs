//! The type `pallet_evm::CodeMetadata`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The layout of `pallet_evm::CodeMetadata`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CodeMetadata {
    /// The field `size`, of type `u64`.
    pub size: u64,
    /// The field `hash`, of type `primitive_types::H256`.
    pub hash: h256::H256,
}

const _: () = assert!(
    size_of::<CodeMetadata>() == 40,
    "`BittensorMetalNodeSubtensorPalletEvmCodeMetadata` is 40 bytes"
);
const _: () = assert!(
    align_of::<CodeMetadata>() == 8,
    "`BittensorMetalNodeSubtensorPalletEvmCodeMetadata` is aligned to 8"
);

impl CodeMetadata {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (size, rest) = fixed::scalar::<u64>(rest)?;
        let (hash, rest) = h256::H256::decode(rest)?;
        Ok((Self { size, hash }, rest))
    }
}

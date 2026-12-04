//! The type `evm::backend::Basic`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::u256;

/// The layout of `evm::backend::Basic`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Basic {
    /// The field `balance`, of type `primitive_types::U256`.
    pub balance: u256::U256,
    /// The field `nonce`, of type `primitive_types::U256`.
    pub nonce: u256::U256,
}

const _: () =
    assert!(size_of::<Basic>() == 64, "`BittensorMetalNodeSubtensorEvmBackendBasic` is 64 bytes");
const _: () = assert!(
    align_of::<Basic>() == 8,
    "`BittensorMetalNodeSubtensorEvmBackendBasic` is aligned to 8"
);

impl Basic {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 64;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (balance, rest) = u256::U256::decode(rest)?;
        let (nonce, rest) = u256::U256::decode(rest)?;
        Ok((Self { balance, nonce }, rest))
    }
}

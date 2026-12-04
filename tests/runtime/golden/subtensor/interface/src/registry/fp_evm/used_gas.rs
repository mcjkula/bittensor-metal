//! The type `fp_evm::UsedGas`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::u256;

/// The layout of `fp_evm::UsedGas`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct UsedGas {
    /// The field `standard`, of type `primitive_types::U256`.
    pub standard: u256::U256,
    /// The field `effective`, of type `primitive_types::U256`.
    pub effective: u256::U256,
}

const _: () =
    assert!(size_of::<UsedGas>() == 64, "`BittensorMetalNodeSubtensorFpEvmUsedGas` is 64 bytes");
const _: () = assert!(
    align_of::<UsedGas>() == 8,
    "`BittensorMetalNodeSubtensorFpEvmUsedGas` is aligned to 8"
);

impl UsedGas {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 64;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (standard, rest) = u256::U256::decode(rest)?;
        let (effective, rest) = u256::U256::decode(rest)?;
        Ok((Self { standard, effective }, rest))
    }
}

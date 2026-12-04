//! The type `pallet_contracts_uapi::flags::ReturnFlags`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_contracts_uapi::flags::ReturnFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ReturnFlags {
    /// The field `bits`, of type `u32`.
    pub bits: u32,
}

const _: () = assert!(
    size_of::<ReturnFlags>() == 4,
    "`BittensorMetalNodeSubtensorPalletContractsUapiFlagsReturnFlags` is 4 bytes"
);
const _: () = assert!(
    align_of::<ReturnFlags>() == 4,
    "`BittensorMetalNodeSubtensorPalletContractsUapiFlagsReturnFlags` is aligned to 4"
);

impl ReturnFlags {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bits, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { bits }, rest))
    }
}

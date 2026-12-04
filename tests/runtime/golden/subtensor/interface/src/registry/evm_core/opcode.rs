//! The type `evm_core::opcode::Opcode`.

use crate::fixed::{self, DecodeError};

/// The layout of `evm_core::opcode::Opcode`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Opcode {
    /// The field `value`, of type `u8`.
    pub value: u8,
}

const _: () = assert!(
    size_of::<Opcode>() == 1,
    "`BittensorMetalNodeSubtensorEvmCoreOpcodeOpcode` is 1 bytes"
);
const _: () = assert!(
    align_of::<Opcode>() == 1,
    "`BittensorMetalNodeSubtensorEvmCoreOpcodeOpcode` is aligned to 1"
);

impl Opcode {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 1;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u8>(rest)?;
        Ok((Self { value }, rest))
    }
}

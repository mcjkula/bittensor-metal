//! The type `sp_runtime::ModuleError`.

use crate::fixed::{self, DecodeError};

/// The layout of `sp_runtime::ModuleError`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ModuleError {
    /// The field `index`, of type `u8`.
    pub index: u8,
    /// The field `error`, of type `[u8; 4]`.
    pub error: [u8; Self::ERROR_BYTES],
}

const _: () = assert!(
    size_of::<ModuleError>() == 5,
    "`BittensorMetalNodeSubtensorSpRuntimeModuleError` is 5 bytes"
);
const _: () = assert!(
    align_of::<ModuleError>() == 1,
    "`BittensorMetalNodeSubtensorSpRuntimeModuleError` is aligned to 1"
);

impl ModuleError {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 5;

    /// The elements of the field `error`.
    pub const ERROR_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (index, rest) = fixed::scalar::<u8>(rest)?;
        let (error, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 4])?;
        Ok((Self { index, error }, rest))
    }
}

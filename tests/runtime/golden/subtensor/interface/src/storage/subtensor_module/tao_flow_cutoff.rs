//! The storage entry `SubtensorModule::TaoFlowCutoff`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.TaoFlowCutoff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleTaoFlowCutoffFields {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<SubtensorModuleTaoFlowCutoffFields>() == 16,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.TaoFlowCutoff` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleTaoFlowCutoffFields>() == 1,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.TaoFlowCutoff` is aligned to 1"
);

impl SubtensorModuleTaoFlowCutoffFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `bits`.
    pub const BITS_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (bits, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        Ok((Self { bits }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.TaoFlowCutoff`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleTaoFlowCutoff {
    /// The field `value`, of type `substrate_fixed::FixedI128`.
    pub value: SubtensorModuleTaoFlowCutoffFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleTaoFlowCutoff>() == 16,
    "`BittensorMetalNodeSubtensorSubtensorModuleTaoFlowCutoff` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleTaoFlowCutoff>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleTaoFlowCutoff` is aligned to 1"
);

impl SubtensorModuleTaoFlowCutoff {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleTaoFlowCutoffFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The key of the storage entry `SubtensorModule::TaoFlowCutoff`.
pub const KEY: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x7A, 0xFF, 0xF8, 0x6A, 0x9F, 0x45, 0x06, 0x6D, 0xE6, 0xC2, 0xBB, 0x63, 0x2B, 0xF9, 0x6C, 0x0C,
];

/// Writes the storage key of `SubtensorModule::TaoFlowCutoff` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `SubtensorModule::TaoFlowCutoff`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleTaoFlowCutoff, DecodeError> {
    fixed::complete(input, SubtensorModuleTaoFlowCutoff::decode)
}

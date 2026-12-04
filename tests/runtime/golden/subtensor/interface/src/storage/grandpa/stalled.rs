//! The storage entry `Grandpa::Stalled`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of the field `value` of the value of the storage entry `Grandpa.Stalled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GrandpaStalledFields {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<GrandpaStalledFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `Grandpa.Stalled` is 8 bytes"
);
const _: () = assert!(
    align_of::<GrandpaStalledFields>() == 4,
    "the C struct of the field `value` of the value of the storage entry `Grandpa.Stalled` is aligned to 4"
);

impl GrandpaStalledFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u32>(rest)?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `Grandpa.Stalled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GrandpaStalled {
    /// The field `value`, of type `(u32, u32)`.
    pub value: GrandpaStalledFields,
}

const _: () = assert!(
    size_of::<GrandpaStalled>() == 8,
    "`BittensorMetalNodeSubtensorGrandpaStalled` is 8 bytes"
);
const _: () = assert!(
    align_of::<GrandpaStalled>() == 4,
    "`BittensorMetalNodeSubtensorGrandpaStalled` is aligned to 4"
);

impl GrandpaStalled {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = GrandpaStalledFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The key of the storage entry `Grandpa::Stalled`.
pub const KEY: [u8; 32] = [
    0x5F, 0x9C, 0xC4, 0x5B, 0x7A, 0x00, 0xC5, 0x89, 0x93, 0x61, 0xE1, 0xC6, 0x09, 0x96, 0x78, 0xDC,
    0x7D, 0xDD, 0x01, 0x34, 0x61, 0xB7, 0x2C, 0x30, 0x04, 0xF9, 0xC0, 0xCA, 0x3F, 0xAF, 0x9E, 0xBE,
];

/// Writes the storage key of `Grandpa::Stalled` and returns its length.
pub fn encode_into(output: &mut [u8]) -> Result<usize, EncodeError> {
    let slot = output.first_chunk_mut::<{ KEY.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *slot = KEY;
    Ok(KEY.len())
}
/// Decodes the entire encoded value of `Grandpa::Stalled`.
pub fn decode(input: &[u8]) -> Result<GrandpaStalled, DecodeError> {
    fixed::complete(input, GrandpaStalled::decode)
}

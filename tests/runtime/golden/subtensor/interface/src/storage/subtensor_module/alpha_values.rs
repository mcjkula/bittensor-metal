//! The storage entry `SubtensorModule::AlphaValues`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `SubtensorModule::AlphaValues`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
}

const _: () = assert!(
    size_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleAlphaValuesKey` is 2 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleAlphaValuesKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 2;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        Ok(rest)
    }
}

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.AlphaValues`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAlphaValuesFields {
    /// The field `field_0`, of type `u16`.
    pub field_0: u16,
    /// The field `field_1`, of type `u16`.
    pub field_1: u16,
}

const _: () = assert!(
    size_of::<SubtensorModuleAlphaValuesFields>() == 4,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.AlphaValues` is 4 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAlphaValuesFields>() == 2,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.AlphaValues` is aligned to 2"
);

impl SubtensorModuleAlphaValuesFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u16>(rest)?;
        let (field_1, rest) = fixed::scalar::<u16>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.AlphaValues`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAlphaValues {
    /// The field `value`, of type `(u16, u16)`.
    pub value: SubtensorModuleAlphaValuesFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleAlphaValues>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleAlphaValues` is 4 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAlphaValues>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleAlphaValues` is aligned to 2"
);

impl SubtensorModuleAlphaValues {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleAlphaValuesFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 34;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x3A, 0x16, 0x4C, 0x89, 0xCC, 0x5B, 0x42, 0x4C, 0x9F, 0x35, 0x32, 0xE6, 0x79, 0x3E, 0x16, 0xAE,
];

/// Writes the storage key of `SubtensorModule::AlphaValues` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..34).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `SubtensorModule::AlphaValues`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleAlphaValues, DecodeError> {
    fixed::complete(input, SubtensorModuleAlphaValues::decode)
}

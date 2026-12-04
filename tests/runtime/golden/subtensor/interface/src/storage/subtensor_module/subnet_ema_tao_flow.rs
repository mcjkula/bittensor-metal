//! The storage entry `SubtensorModule::SubnetEmaTaoFlow`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `SubtensorModule::SubnetEmaTaoFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
}

const _: () = assert!(
    size_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaTaoFlowKey` is 2 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaTaoFlowKey` is aligned to 2"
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

/// The layout of the field `field_1` of the field `value` of the value of the storage entry
/// `SubtensorModule.SubnetEmaTaoFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaTaoFlowFieldsField1 {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaTaoFlowFieldsField1>() == 16,
    "the C struct of the field `field_1` of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaTaoFlow` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaTaoFlowFieldsField1>() == 1,
    "the C struct of the field `field_1` of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaTaoFlow` is aligned to 1"
);

impl SubtensorModuleSubnetEmaTaoFlowFieldsField1 {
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

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.SubnetEmaTaoFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaTaoFlowFields {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
    /// The field `field_1`, of type `substrate_fixed::FixedI128`.
    pub field_1: SubtensorModuleSubnetEmaTaoFlowFieldsField1,
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaTaoFlowFields>() == 24,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaTaoFlow` is 24 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaTaoFlowFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaTaoFlow` is aligned to 8"
);

impl SubtensorModuleSubnetEmaTaoFlowFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u64>(rest)?;
        let (field_1, rest) = SubtensorModuleSubnetEmaTaoFlowFieldsField1::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.SubnetEmaTaoFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaTaoFlow {
    /// The field `value`, of type `(u64, substrate_fixed::FixedI128)`.
    pub value: SubtensorModuleSubnetEmaTaoFlowFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaTaoFlow>() == 24,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaTaoFlow` is 24 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaTaoFlow>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaTaoFlow` is aligned to 8"
);

impl SubtensorModuleSubnetEmaTaoFlow {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleSubnetEmaTaoFlowFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 34;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x9F, 0x25, 0xBD, 0x6B, 0x25, 0x73, 0x10, 0xB7, 0x2A, 0x93, 0x10, 0x52, 0x0B, 0x27, 0xA6, 0x26,
];

/// Writes the storage key of `SubtensorModule::SubnetEmaTaoFlow` and returns its length.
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
/// Decodes the entire encoded value of `SubtensorModule::SubnetEmaTaoFlow`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleSubnetEmaTaoFlow, DecodeError> {
    fixed::complete(input, SubtensorModuleSubnetEmaTaoFlow::decode)
}

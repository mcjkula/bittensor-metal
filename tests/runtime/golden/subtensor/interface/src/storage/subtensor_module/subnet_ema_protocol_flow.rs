//! The storage entry `SubtensorModule::SubnetEmaProtocolFlow`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `SubtensorModule::SubnetEmaProtocolFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
}

const _: () = assert!(
    size_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaProtocolFlowKey` is 2 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaProtocolFlowKey` is aligned to 2"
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
/// `SubtensorModule.SubnetEmaProtocolFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaProtocolFlowFieldsField1 {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaProtocolFlowFieldsField1>() == 16,
    "the C struct of the field `field_1` of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaProtocolFlow` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaProtocolFlowFieldsField1>() == 1,
    "the C struct of the field `field_1` of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaProtocolFlow` is aligned to 1"
);

impl SubtensorModuleSubnetEmaProtocolFlowFieldsField1 {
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
/// `SubtensorModule.SubnetEmaProtocolFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaProtocolFlowFields {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
    /// The field `field_1`, of type `substrate_fixed::FixedI128`.
    pub field_1: SubtensorModuleSubnetEmaProtocolFlowFieldsField1,
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaProtocolFlowFields>() == 24,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaProtocolFlow` is 24 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaProtocolFlowFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.SubnetEmaProtocolFlow` is aligned to 8"
);

impl SubtensorModuleSubnetEmaProtocolFlowFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u64>(rest)?;
        let (field_1, rest) = SubtensorModuleSubnetEmaProtocolFlowFieldsField1::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.SubnetEmaProtocolFlow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleSubnetEmaProtocolFlow {
    /// The field `value`, of type `(u64, substrate_fixed::FixedI128)`.
    pub value: SubtensorModuleSubnetEmaProtocolFlowFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleSubnetEmaProtocolFlow>() == 24,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaProtocolFlow` is 24 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleSubnetEmaProtocolFlow>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSubnetEmaProtocolFlow` is aligned to 8"
);

impl SubtensorModuleSubnetEmaProtocolFlow {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 24;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleSubnetEmaProtocolFlowFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 34;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x8E, 0x79, 0xEA, 0x44, 0xAF, 0x45, 0x12, 0x5E, 0xF2, 0x32, 0xA2, 0xE2, 0x98, 0xB8, 0x06, 0xDD,
];

/// Writes the storage key of `SubtensorModule::SubnetEmaProtocolFlow` and returns its length.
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
/// Decodes the entire encoded value of `SubtensorModule::SubnetEmaProtocolFlow`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleSubnetEmaProtocolFlow, DecodeError> {
    fixed::complete(input, SubtensorModuleSubnetEmaProtocolFlow::decode)
}

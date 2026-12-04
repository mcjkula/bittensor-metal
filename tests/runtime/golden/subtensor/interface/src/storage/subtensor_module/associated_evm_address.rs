//! The storage entry `SubtensorModule::AssociatedEvmAddress`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h160;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `SubtensorModule::AssociatedEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `u16`.
    pub field_1: u16,
}

const _: () = assert!(
    size_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedEvmAddressKey` is 4 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedEvmAddressKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 4;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1.to_wire();
        rest = after_field_1;
        Ok(rest)
    }
}

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.AssociatedEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAssociatedEvmAddressFields {
    /// The field `field_0`, of type `primitive_types::H160`.
    pub field_0: h160::H160,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedEvmAddressFields>() == 32,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.AssociatedEvmAddress` is 32 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAssociatedEvmAddressFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.AssociatedEvmAddress` is aligned to 8"
);

impl SubtensorModuleAssociatedEvmAddressFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 28;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = h160::H160::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.AssociatedEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAssociatedEvmAddress {
    /// The field `value`, of type `(primitive_types::H160, u64)`.
    pub value: SubtensorModuleAssociatedEvmAddressFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedEvmAddress>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedEvmAddress` is 32 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAssociatedEvmAddress>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedEvmAddress` is aligned to 8"
);

impl SubtensorModuleAssociatedEvmAddress {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 28;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleAssociatedEvmAddressFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 52;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x2E, 0xE3, 0xEA, 0x5C, 0xC2, 0x8F, 0xB0, 0xBC, 0xD7, 0xE9, 0xC9, 0x00, 0x54, 0x4E, 0x35, 0xB2,
];

/// Writes the storage key of `SubtensorModule::AssociatedEvmAddress` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..42).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(2..4).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(42..52).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `SubtensorModule::AssociatedEvmAddress`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleAssociatedEvmAddress, DecodeError> {
    fixed::complete(input, SubtensorModuleAssociatedEvmAddress::decode)
}

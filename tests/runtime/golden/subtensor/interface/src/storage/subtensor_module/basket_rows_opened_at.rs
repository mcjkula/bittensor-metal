//! The storage entry `SubtensorModule::BasketRowsOpenedAt`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the key of the storage entry `SubtensorModule::BasketRowsOpenedAt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsOpenedAtKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsOpenedAtKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 32;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        Ok(rest)
    }
}

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.BasketRowsOpenedAt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleBasketRowsOpenedAtFields {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<SubtensorModuleBasketRowsOpenedAtFields>() == 16,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.BasketRowsOpenedAt` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleBasketRowsOpenedAtFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.BasketRowsOpenedAt` is aligned to 8"
);

impl SubtensorModuleBasketRowsOpenedAtFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u64>(rest)?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.BasketRowsOpenedAt`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleBasketRowsOpenedAt {
    /// The field `value`, of type `(u64, u32)`.
    pub value: SubtensorModuleBasketRowsOpenedAtFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleBasketRowsOpenedAt>() == 16,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsOpenedAt` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleBasketRowsOpenedAt>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleBasketRowsOpenedAt` is aligned to 8"
);

impl SubtensorModuleBasketRowsOpenedAt {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleBasketRowsOpenedAtFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 80;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xFA, 0xD2, 0xAF, 0x18, 0x3C, 0xA8, 0x28, 0x96, 0x74, 0xF6, 0xA8, 0x5C, 0xA6, 0xB3, 0x98, 0x1A,
];

/// Writes the storage key of `SubtensorModule::BasketRowsOpenedAt` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..80).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `SubtensorModule::BasketRowsOpenedAt`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleBasketRowsOpenedAt, DecodeError> {
    fixed::complete(input, SubtensorModuleBasketRowsOpenedAt::decode)
}

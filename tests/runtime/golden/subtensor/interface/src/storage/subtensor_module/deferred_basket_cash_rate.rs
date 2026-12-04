//! The storage entry `SubtensorModule::DeferredBasketCashRate`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the key of the storage entry `SubtensorModule::DeferredBasketCashRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketCashRateKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketCashRateKey` is aligned to 1"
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
/// `SubtensorModule.DeferredBasketCashRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketCashRateFields {
    /// The field `bits`, of type `i128`.
    pub bits: [u8; Self::BITS_BYTES],
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketCashRateFields>() == 16,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.DeferredBasketCashRate` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleDeferredBasketCashRateFields>() == 1,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.DeferredBasketCashRate` is aligned to 1"
);

impl SubtensorModuleDeferredBasketCashRateFields {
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

/// The layout of the value of the storage entry `SubtensorModule.DeferredBasketCashRate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketCashRate {
    /// The field `value`, of type `substrate_fixed::FixedI128`.
    pub value: SubtensorModuleDeferredBasketCashRateFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketCashRate>() == 16,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketCashRate` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleDeferredBasketCashRate>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketCashRate` is aligned to 1"
);

impl SubtensorModuleDeferredBasketCashRate {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleDeferredBasketCashRateFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 80;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x2A, 0x02, 0x04, 0x53, 0x3B, 0x20, 0x0A, 0x36, 0x96, 0x3D, 0x95, 0x0C, 0xD1, 0x1B, 0x7F, 0x0D,
];

/// Writes the storage key of `SubtensorModule::DeferredBasketCashRate` and returns its length.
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
/// Decodes the entire encoded value of `SubtensorModule::DeferredBasketCashRate`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleDeferredBasketCashRate, DecodeError> {
    fixed::complete(input, SubtensorModuleDeferredBasketCashRate::decode)
}

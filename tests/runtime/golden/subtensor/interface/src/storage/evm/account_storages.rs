//! The storage entry `EVM::AccountStorages`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::{h160, h256};

/// The layout of the key of the storage entry `EVM::AccountStorages`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `primitive_types::H160`.
    pub field_0: h160::H160,
    /// The field `field_1`, of type `primitive_types::H256`.
    pub field_1: h256::H256,
}

const _: () = assert!(
    size_of::<Key>() == 52,
    "`BittensorMetalNodeSubtensorEvmAccountStoragesKey` is 52 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorEvmAccountStoragesKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 52;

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
        rest = self.field_1.encode_into(rest)?;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 116;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5, 0xA1, 0x46,
    0xAB, 0x11, 0x60, 0x47, 0x1B, 0x14, 0x18, 0x77, 0x92, 0x39, 0xBA, 0x8E, 0x2B, 0x84, 0x7E, 0x42,
];

/// Writes the storage key of `EVM::AccountStorages` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..20).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..68).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(20..52).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(68..116).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `EVM::AccountStorages`.
pub fn decode(input: &[u8]) -> Result<h256::H256, DecodeError> {
    fixed::complete(input, h256::H256::decode)
}

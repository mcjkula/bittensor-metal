//! The storage entry `Contracts::CodeInfoOf`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::wasm::code::Code;
use crate::registry::primitive_types::h256;

/// The layout of the key of the storage entry `Contracts::CodeInfoOf`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `primitive_types::H256`.
    pub field_0: h256::H256,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorContractsCodeInfoOfKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorContractsCodeInfoOfKey` is aligned to 1"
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

/// Decodes all of the SCALE result of `Contracts::CodeInfoOf`.
pub fn decode(input: &[u8]) -> Result<Code, DecodeError> {
    fixed::complete(input, Code::read)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 64;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x43, 0x42, 0x19, 0x3E, 0x49, 0x6F, 0xAB, 0x7E, 0xC5, 0x9D, 0x61, 0x5E, 0xD0, 0xDC, 0x55, 0x30,
    0x08, 0x36, 0x29, 0x95, 0x83, 0x41, 0x69, 0x88, 0x5D, 0xE7, 0xF4, 0xFD, 0x67, 0x19, 0x6E, 0x67,
];

/// Writes the storage key of `Contracts::CodeInfoOf` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..64).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}

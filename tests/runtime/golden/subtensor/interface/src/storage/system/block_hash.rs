//! The storage entry `System::BlockHash`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;

/// The layout of the key of the storage entry `System::BlockHash`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
}

const _: () =
    assert!(size_of::<Key>() == 4, "`BittensorMetalNodeSubtensorSystemBlockHashKey` is 4 bytes");
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSystemBlockHashKey` is aligned to 4"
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
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0.to_wire();
        rest = after_field_0;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 44;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x26, 0xAA, 0x39, 0x4E, 0xEA, 0x56, 0x30, 0xE0, 0x7C, 0x48, 0xAE, 0x0C, 0x95, 0x58, 0xCE, 0xF7,
    0xA4, 0x47, 0x04, 0xB5, 0x68, 0xD2, 0x16, 0x67, 0x35, 0x6A, 0x5A, 0x05, 0x0C, 0x11, 0x87, 0x46,
];

/// Writes the storage key of `System::BlockHash` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..4).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..44).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `System::BlockHash`.
pub fn decode(input: &[u8]) -> Result<h256::H256, DecodeError> {
    fixed::complete(input, h256::H256::decode)
}

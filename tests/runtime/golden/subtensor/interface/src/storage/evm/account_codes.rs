//! The storage entry `EVM::AccountCodes`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::registry::primitive_types::h160;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the key of the storage entry `EVM::AccountCodes`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `primitive_types::H160`.
    pub field_0: h160::H160,
}

const _: () =
    assert!(size_of::<Key>() == 20, "`BittensorMetalNodeSubtensorEvmAccountCodesKey` is 20 bytes");
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorEvmAccountCodesKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 20;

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

/// Decodes the complete result of `EVM::AccountCodes`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 68;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x1D, 0xA5, 0x3B, 0x77, 0x5B, 0x27, 0x04, 0x00, 0xE7, 0xE6, 0x1E, 0xD5, 0xCB, 0xC5, 0xA1, 0x46,
    0xEA, 0x70, 0xF5, 0x3D, 0x5A, 0x33, 0x06, 0xCE, 0x02, 0xAA, 0xF9, 0x70, 0x49, 0xCF, 0x18, 0x1A,
];

/// Writes the storage key of `EVM::AccountCodes` and returns its length.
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
    Ok(KEY_BYTES)
}

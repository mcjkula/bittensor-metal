//! The storage entry `Preimage::PreimageFor`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::primitive_types::h256;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the field `field_0` of the key of the storage entry `Preimage::PreimageFor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct KeyField0 {
    /// The field `field_0`, of type `primitive_types::H256`.
    pub field_0: h256::H256,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<KeyField0>() == 36,
    "the C struct of the field `field_0` of the key of the storage entry `Preimage::PreimageFor` is 36 bytes"
);
const _: () = assert!(
    align_of::<KeyField0>() == 4,
    "the C struct of the field `field_0` of the key of the storage entry `Preimage::PreimageFor` is aligned to 4"
);

impl KeyField0 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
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

/// The layout of the key of the storage entry `Preimage::PreimageFor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `(primitive_types::H256, u32)`.
    pub field_0: KeyField0,
}

const _: () = assert!(
    size_of::<Key>() == 36,
    "`BittensorMetalNodeSubtensorPreimagePreimageForKey` is 36 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorPreimagePreimageForKey` is aligned to 4"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 36;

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

/// Decodes the complete result of `Preimage::PreimageFor`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}
/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 68;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xD8, 0xF3, 0x14, 0xB7, 0xF4, 0xE6, 0xB0, 0x95, 0xF0, 0xF8, 0xEE, 0x46, 0x56, 0xA4, 0x48, 0x25,
    0x7C, 0x7D, 0xDA, 0x85, 0xC9, 0xC2, 0x97, 0x99, 0x9F, 0xD0, 0x22, 0x15, 0xE8, 0xC8, 0xF9, 0xDE,
];

/// Writes the storage key of `Preimage::PreimageFor` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..36).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..68).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}

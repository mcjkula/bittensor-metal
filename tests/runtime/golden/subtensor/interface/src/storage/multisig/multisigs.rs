//! The storage entry `Multisig::Multisigs`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_multisig::multisig::Multisig;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Decodes the complete SCALE result of `Multisig::Multisigs`.
pub fn decode(input: &[u8]) -> Result<Multisig<'_>, DecodeError> {
    fixed::complete(input, Multisig::read)
}
/// The layout of the key of the storage entry `Multisig::Multisigs`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `[u8; 32]`.
    pub field_1: [u8; Self::FIELD_1_BYTES],
}

const _: () = assert!(
    size_of::<Key>() == 64,
    "`BittensorMetalNodeSubtensorMultisigMultisigsKey` is 64 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorMultisigMultisigsKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 64;

    /// The elements of the field `field_1`.
    pub const FIELD_1_BYTES: usize = 32;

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
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1;
        rest = after_field_1;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 120;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x74, 0x74, 0x44, 0x9C, 0xCA, 0x95, 0xDC, 0x5D, 0x0C, 0x00, 0xE7, 0x17, 0x35, 0xA6, 0xD1, 0x7D,
    0x3C, 0xD1, 0x5A, 0x3F, 0xD6, 0xE0, 0x4E, 0x47, 0xBE, 0xE3, 0x92, 0x2D, 0xBF, 0xA9, 0x2C, 0x8D,
];

/// Writes the storage key of `Multisig::Multisigs` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..72).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    let _: usize = storage::write_hashed_key(
        encoded.get(32..64).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(72..120).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}

//! The storage entry `AdminUtils::PrecompileEnable`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_admin_utils::pallet::precompile_enum::PrecompileEnum;

/// The input of the key of the storage entry `AdminUtils::PrecompileEnable`.
#[derive(Debug, Clone, Copy)]
pub struct Key {
    /// The field `field_0`, of type `pallet_admin_utils::pallet::PrecompileEnum`.
    pub field_0: PrecompileEnum,
}

impl Encode for Key {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 48;
        size = input::add(size, self.field_0.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let tail = input::write_bytes(
            &[
                0xB8, 0xC7, 0xF9, 0x6C, 0x13, 0x4E, 0xBB, 0x49, 0xEB, 0x7E, 0x77, 0xDF, 0x71, 0xF0,
                0x98, 0xAD, 0xFA, 0x36, 0x15, 0x30, 0xE7, 0x01, 0x2D, 0x5E, 0xD1, 0x67, 0x97, 0xD4,
                0xEC, 0x64, 0x92, 0x75,
            ],
            output,
        )?;
        let (digest, encoded) = tail.split_at_mut_checked(16).ok_or(EncodeError::OutputTooSmall)?;
        let capacity = encoded.len();
        let mut rest = &mut *encoded;
        rest = self.field_0.write(rest)?;
        let length = capacity.saturating_sub(rest.len());
        let (key, remainder) =
            encoded.split_at_mut_checked(length).ok_or(EncodeError::OutputTooSmall)?;
        let _: usize = storage::write_digest(key, StorageHasher::Blake2_128Concat, digest)
            .ok_or(EncodeError::OutputTooSmall)?;
        Ok(remainder)
    }
}

/// Decodes the entire encoded value of `AdminUtils::PrecompileEnable`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}

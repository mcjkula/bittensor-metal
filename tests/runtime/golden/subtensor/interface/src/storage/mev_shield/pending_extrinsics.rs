//! The storage entry `MevShield::PendingExtrinsics`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_shield::pallet::pending_extrinsic::PendingExtrinsic;

/// Decodes the complete SCALE result of `MevShield::PendingExtrinsics`.
pub fn decode(input: &[u8]) -> Result<PendingExtrinsic<'_>, DecodeError> {
    fixed::complete(input, PendingExtrinsic::read)
}
/// The layout of the key of the storage entry `MevShield::PendingExtrinsics`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
}

const _: () = assert!(
    size_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorMevShieldPendingExtrinsicsKey` is 4 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorMevShieldPendingExtrinsicsKey` is aligned to 4"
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
pub const KEY_BYTES: usize = 36;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x9E, 0x94, 0xFC, 0x9E, 0xCF, 0x3C, 0x8D, 0x51, 0xC7, 0xBA, 0xBA, 0x39, 0x08, 0x0F, 0xB4, 0x33,
    0x84, 0xB2, 0x1B, 0x9C, 0x30, 0xDB, 0x67, 0x60, 0x4B, 0x13, 0x80, 0x71, 0xBF, 0x3D, 0x3D, 0x9E,
];

/// Writes the storage key of `MevShield::PendingExtrinsics` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..4).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..36).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}

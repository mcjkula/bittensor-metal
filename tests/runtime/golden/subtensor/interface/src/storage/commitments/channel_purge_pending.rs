//! The storage entry `Commitments::ChannelPurgePending`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `Commitments::ChannelPurgePending`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
}

const _: () = assert!(
    size_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsChannelPurgePendingKey` is 2 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsChannelPurgePendingKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 2;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    fn encode_parts_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.field_0.encode_into(rest)?;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 34;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0xC0, 0x14, 0xCF, 0x3A, 0xF0, 0xEE, 0x68, 0x69, 0x2E, 0x75, 0x85, 0xF0, 0x85, 0xB9, 0x8C, 0x0F,
];

/// Writes the storage key of `Commitments::ChannelPurgePending` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..34).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Commitments::ChannelPurgePending`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}

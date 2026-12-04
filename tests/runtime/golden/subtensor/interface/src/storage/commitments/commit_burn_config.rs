//! The storage entry `Commitments::CommitBurnConfig`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::commit_burn_parameters::CommitBurnParameters;
use crate::registry::subtensor_runtime_common::net_uid_storage_index::NetUidStorageIndex;

/// The layout of the field `field_0` of the key of the storage entry
/// `Commitments::CommitBurnConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct KeyField0 {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUidStorageIndex`.
    pub field_0: NetUidStorageIndex,
    /// The field `field_1`, of type `u8`.
    pub field_1: u8,
}

const _: () = assert!(
    size_of::<KeyField0>() == 4,
    "the C struct of the field `field_0` of the key of the storage entry `Commitments::CommitBurnConfig` is 4 bytes"
);
const _: () = assert!(
    align_of::<KeyField0>() == 2,
    "the C struct of the field `field_0` of the key of the storage entry `Commitments::CommitBurnConfig` is aligned to 2"
);

impl KeyField0 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 3;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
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

/// The layout of the key of the storage entry `Commitments::CommitBurnConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `(subtensor_runtime_common::NetUidStorageIndex, u8)`.
    pub field_0: KeyField0,
}

const _: () = assert!(
    size_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorCommitmentsCommitBurnConfigKey` is 4 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsCommitBurnConfigKey` is aligned to 2"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 3;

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
pub const KEY_BYTES: usize = 35;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xCA, 0x40, 0x72, 0x06, 0xEC, 0x1A, 0xB7, 0x26, 0xB2, 0x63, 0x6C, 0x4B, 0x14, 0x5A, 0xC2, 0x87,
    0x8E, 0x60, 0x11, 0x9D, 0x5F, 0xB7, 0x11, 0xD8, 0x74, 0x9D, 0x63, 0x5A, 0x1F, 0xE1, 0xBF, 0x95,
];

/// Writes the storage key of `Commitments::CommitBurnConfig` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..3).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..35).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Commitments::CommitBurnConfig`.
pub fn decode(input: &[u8]) -> Result<CommitBurnParameters, DecodeError> {
    fixed::complete(input, CommitBurnParameters::decode)
}

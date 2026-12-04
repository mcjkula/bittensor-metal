//! The storage entry `Scheduler::Retries`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_scheduler::retry_config::RetryConfig;

/// The layout of the field `field_0` of the key of the storage entry `Scheduler::Retries`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct KeyField0 {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<KeyField0>() == 8,
    "the C struct of the field `field_0` of the key of the storage entry `Scheduler::Retries` is 8 bytes"
);
const _: () = assert!(
    align_of::<KeyField0>() == 4,
    "the C struct of the field `field_0` of the key of the storage entry `Scheduler::Retries` is aligned to 4"
);

impl KeyField0 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0.to_wire();
        rest = after_field_0;
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1.to_wire();
        rest = after_field_1;
        Ok(rest)
    }
}

/// The layout of the key of the storage entry `Scheduler::Retries`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `(u32, u32)`.
    pub field_0: KeyField0,
}

const _: () =
    assert!(size_of::<Key>() == 8, "`BittensorMetalNodeSubtensorSchedulerRetriesKey` is 8 bytes");
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSchedulerRetriesKey` is aligned to 4"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 8;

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
pub const KEY_BYTES: usize = 56;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D, 0xF9,
    0x47, 0x7F, 0x85, 0xB9, 0x54, 0xDC, 0x78, 0x60, 0x09, 0x6E, 0x6C, 0xA4, 0x58, 0xD6, 0x0E, 0x65,
];

/// Writes the storage key of `Scheduler::Retries` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..8).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..56).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Scheduler::Retries`.
pub fn decode(input: &[u8]) -> Result<RetryConfig, DecodeError> {
    fixed::complete(input, RetryConfig::decode)
}

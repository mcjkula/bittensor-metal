//! The storage entry `Scheduler::Lookup`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// The layout of the key of the storage entry `Scheduler::Lookup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `[u8; 32]`.
    pub field_0: [u8; Self::FIELD_0_BYTES],
}

const _: () =
    assert!(size_of::<Key>() == 32, "`BittensorMetalNodeSubtensorSchedulerLookupKey` is 32 bytes");
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorSchedulerLookupKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 32;

    /// The elements of the field `field_0`.
    pub const FIELD_0_BYTES: usize = 32;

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
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0;
        rest = after_field_0;
        Ok(rest)
    }
}

/// The layout of the field `value` of the value of the storage entry `Scheduler.Lookup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SchedulerLookupFields {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<SchedulerLookupFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `Scheduler.Lookup` is 8 bytes"
);
const _: () = assert!(
    align_of::<SchedulerLookupFields>() == 4,
    "the C struct of the field `value` of the value of the storage entry `Scheduler.Lookup` is aligned to 4"
);

impl SchedulerLookupFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u32>(rest)?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `Scheduler.Lookup`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SchedulerLookup {
    /// The field `value`, of type `(u32, u32)`.
    pub value: SchedulerLookupFields,
}

const _: () = assert!(
    size_of::<SchedulerLookup>() == 8,
    "`BittensorMetalNodeSubtensorSchedulerLookup` is 8 bytes"
);
const _: () = assert!(
    align_of::<SchedulerLookup>() == 4,
    "`BittensorMetalNodeSubtensorSchedulerLookup` is aligned to 4"
);

impl SchedulerLookup {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SchedulerLookupFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 72;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x3D, 0xB7, 0xA2, 0x4C, 0xFD, 0xC9, 0xDE, 0x78, 0x59, 0x74, 0x74, 0x6C, 0x14, 0xA9, 0x9D, 0xF9,
    0x89, 0x1A, 0xD4, 0x57, 0xBF, 0x4D, 0xA5, 0x49, 0x90, 0xFA, 0x84, 0xA2, 0xAC, 0xB1, 0x48, 0xA2,
];

/// Writes the storage key of `Scheduler::Lookup` and returns its length.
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
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Scheduler::Lookup`.
pub fn decode(input: &[u8]) -> Result<SchedulerLookup, DecodeError> {
    fixed::complete(input, SchedulerLookup::decode)
}

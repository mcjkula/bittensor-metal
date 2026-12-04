//! The storage entry `Drand::Pulses`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_drand::pulse::Pulse;

/// Decodes the complete SCALE result of `Drand::Pulses`.
pub fn decode(input: &[u8]) -> Result<Pulse<'_>, DecodeError> {
    fixed::complete(input, Pulse::read)
}
/// The layout of the key of the storage entry `Drand::Pulses`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u64`.
    pub field_0: u64,
}

const _: () =
    assert!(size_of::<Key>() == 8, "`BittensorMetalNodeSubtensorDrandPulsesKey` is 8 bytes");
const _: () =
    assert!(align_of::<Key>() == 8, "`BittensorMetalNodeSubtensorDrandPulsesKey` is aligned to 8");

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
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0.to_wire();
        rest = after_field_0;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 56;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0xA2, 0x85, 0xCD, 0xB6, 0x6E, 0x8B, 0x85, 0x24, 0xEA, 0x70, 0xB1, 0x69, 0x3C, 0x7B, 0x1E, 0x05,
    0x0D, 0x8E, 0x70, 0xFD, 0x32, 0xBF, 0xB1, 0x63, 0x97, 0x03, 0xF9, 0xA2, 0x3D, 0x15, 0xB1, 0x5E,
];

/// Writes the storage key of `Drand::Pulses` and returns its length.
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

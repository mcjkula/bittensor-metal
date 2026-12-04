//! The storage entry `Swap::SwapBalancer`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_swap::pallet::balancer::Balancer;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the key of the storage entry `Swap::SwapBalancer`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
}

const _: () =
    assert!(size_of::<Key>() == 2, "`BittensorMetalNodeSubtensorSwapSwapBalancerKey` is 2 bytes");
const _: () = assert!(
    align_of::<Key>() == 2,
    "`BittensorMetalNodeSubtensorSwapSwapBalancerKey` is aligned to 2"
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
pub const KEY_BYTES: usize = 42;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x74, 0x6C, 0xC6, 0xD1, 0xE9, 0xDB, 0xCF, 0x1D, 0x03, 0x86, 0x8E, 0x49, 0x2C, 0x1D, 0x83, 0x6E,
    0x81, 0x29, 0xC0, 0x0C, 0x7F, 0x7D, 0xC3, 0x24, 0x2D, 0x3D, 0xF9, 0xCA, 0x23, 0x38, 0xDC, 0x9A,
];

/// Writes the storage key of `Swap::SwapBalancer` and returns its length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..2).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Twox64Concat,
        key_output.get_mut(32..42).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Swap::SwapBalancer`.
pub fn decode(input: &[u8]) -> Result<Balancer, DecodeError> {
    fixed::complete(input, Balancer::decode)
}

//! The storage entry `Proxy::LastCallResult`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::variants::pallet_subtensor_pallet_event_view_sudid::{self, ResultKind};

/// Decodes the complete SCALE result of `Proxy::LastCallResult`.
pub fn decode(input: &[u8]) -> Result<ResultKind, DecodeError> {
    fixed::complete(input, pallet_subtensor_pallet_event_view_sudid::read)
}
/// The layout of the key of the storage entry `Proxy::LastCallResult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorProxyLastCallResultKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorProxyLastCallResultKey` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 32;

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

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 72;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3, 0x23,
    0x41, 0x9E, 0xCF, 0xC7, 0x3E, 0x23, 0xBF, 0x9E, 0x98, 0x55, 0x14, 0x8D, 0x02, 0x7F, 0x4D, 0x21,
];

/// Writes the storage key of `Proxy::LastCallResult` and returns its length.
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

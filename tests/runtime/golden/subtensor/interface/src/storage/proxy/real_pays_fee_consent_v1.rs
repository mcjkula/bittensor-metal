//! The storage entry `Proxy::RealPaysFeeConsentV1`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError, DecodedUnit};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the key of the storage entry `Proxy::RealPaysFeeConsentV1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 64,
    "`BittensorMetalNodeSubtensorProxyRealPaysFeeConsentV1Key` is 64 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorProxyRealPaysFeeConsentV1Key` is aligned to 1"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 64;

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
        rest = self.field_1.encode_into(rest)?;
        Ok(rest)
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 112;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x18, 0x09, 0xD7, 0x83, 0x46, 0x72, 0x7A, 0x0E, 0xF5, 0x8C, 0x0F, 0xA0, 0x3B, 0xAF, 0xA3, 0x23,
    0x57, 0xB0, 0xA8, 0xCF, 0xCF, 0x87, 0xDB, 0xBF, 0xE0, 0xD8, 0x1F, 0x9D, 0xCA, 0x75, 0xEA, 0x34,
];

/// Writes the storage key of `Proxy::RealPaysFeeConsentV1` and returns its length.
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
        StorageHasher::Twox64Concat,
        key_output.get_mut(72..112).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `Proxy::RealPaysFeeConsentV1`.
pub fn decode(input: &[u8]) -> Result<DecodedUnit, DecodeError> {
    fixed::unit(input)
}

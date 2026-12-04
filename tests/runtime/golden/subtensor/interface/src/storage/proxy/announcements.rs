//! The storage entry `Proxy::Announcements`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::proxy_announcements_field0::Cursor;

/// The decoded fields of `Proxy.Announcements`.
#[derive(Debug, Clone, Copy)]
pub struct Announcements<'input> {
    /// The `field_0` field of this event.
    pub field_0: Cursor<'input>,
    /// The `field_1` field of this event.
    pub field_1: TaoBalance,
}

impl<'input> Announcements<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = Cursor::read_event(rest)?;
        let (field_1, rest) = TaoBalance::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}
/// Decodes the complete SCALE result of `Proxy::Announcements`.
pub fn decode(input: &[u8]) -> Result<Announcements<'_>, DecodeError> {
    fixed::complete(input, Announcements::read)
}
/// The layout of the key of the storage entry `Proxy::Announcements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorProxyAnnouncementsKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorProxyAnnouncementsKey` is aligned to 1"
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
    0xA2, 0x0A, 0x5B, 0x2F, 0x6B, 0x19, 0xA8, 0x8C, 0xF2, 0x2A, 0x45, 0xD8, 0x69, 0xC2, 0xBC, 0x1B,
];

/// Writes the storage key of `Proxy::Announcements` and returns its length.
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

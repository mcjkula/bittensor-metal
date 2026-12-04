//! The storage entry `SubtensorModule::ColdkeySwapAnnouncements`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The layout of the key of the storage entry `SubtensorModule::ColdkeySwapAnnouncements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeySwapAnnouncementsKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeySwapAnnouncementsKey` is aligned to 1"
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

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.ColdkeySwapAnnouncements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleColdkeySwapAnnouncementsFields {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `primitive_types::H256`.
    pub field_1: h256::H256,
}

const _: () = assert!(
    size_of::<SubtensorModuleColdkeySwapAnnouncementsFields>() == 36,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.ColdkeySwapAnnouncements` is 36 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleColdkeySwapAnnouncementsFields>() == 4,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.ColdkeySwapAnnouncements` is aligned to 4"
);

impl SubtensorModuleColdkeySwapAnnouncementsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u32>(rest)?;
        let (field_1, rest) = h256::H256::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.ColdkeySwapAnnouncements`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleColdkeySwapAnnouncements {
    /// The field `value`, of type `(u32, primitive_types::H256)`.
    pub value: SubtensorModuleColdkeySwapAnnouncementsFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleColdkeySwapAnnouncements>() == 36,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeySwapAnnouncements` is 36 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleColdkeySwapAnnouncements>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleColdkeySwapAnnouncements` is aligned to 4"
);

impl SubtensorModuleColdkeySwapAnnouncements {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleColdkeySwapAnnouncementsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 72;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0x22, 0x72, 0x8D, 0x43, 0x7B, 0x9D, 0x3B, 0x8C, 0x63, 0xD9, 0x94, 0xDE, 0x95, 0x5B, 0x15, 0xAF,
];

/// Writes the storage key of `SubtensorModule::ColdkeySwapAnnouncements` and returns its
/// length.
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
/// Decodes the entire encoded value of `SubtensorModule::ColdkeySwapAnnouncements`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleColdkeySwapAnnouncements, DecodeError> {
    fixed::complete(input, SubtensorModuleColdkeySwapAnnouncements::decode)
}

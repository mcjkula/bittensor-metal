//! The storage entry `SubtensorModule::NetworkRegistrationEscrow`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of the key of the storage entry `SubtensorModule::NetworkRegistrationEscrow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
}

const _: () = assert!(
    size_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleNetworkRegistrationEscrowKey` is 4 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleNetworkRegistrationEscrowKey` is aligned to 4"
);

impl Key {
    /// The bytes of the SCALE encoding.
    const ENCODED_BYTES: usize = 4;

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

/// The layout of the field `value` of the value of the storage entry
/// `SubtensorModule.NetworkRegistrationEscrow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleNetworkRegistrationEscrowFields {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub field_1: TaoBalance,
}

const _: () = assert!(
    size_of::<SubtensorModuleNetworkRegistrationEscrowFields>() == 40,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.NetworkRegistrationEscrow` is 40 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleNetworkRegistrationEscrowFields>() == 8,
    "the C struct of the field `value` of the value of the storage entry `SubtensorModule.NetworkRegistrationEscrow` is aligned to 8"
);

impl SubtensorModuleNetworkRegistrationEscrowFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = TaoBalance::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the value of the storage entry `SubtensorModule.NetworkRegistrationEscrow`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleNetworkRegistrationEscrow {
    /// The field `value`, of type `(sp_core::crypto::AccountId32,
    /// subtensor_runtime_common::currency::TaoBalance)`.
    pub value: SubtensorModuleNetworkRegistrationEscrowFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleNetworkRegistrationEscrow>() == 40,
    "`BittensorMetalNodeSubtensorSubtensorModuleNetworkRegistrationEscrow` is 40 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleNetworkRegistrationEscrow>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleNetworkRegistrationEscrow` is aligned to 8"
);

impl SubtensorModuleNetworkRegistrationEscrow {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleNetworkRegistrationEscrowFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 36;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x65, 0x8F, 0xAA, 0x38, 0x50, 0x70, 0xE0, 0x74, 0xC8, 0x5B, 0xF6, 0xB5, 0x68, 0xCF, 0x05, 0x55,
    0xBD, 0x51, 0xB3, 0x7A, 0x56, 0x09, 0x10, 0x7A, 0x4C, 0x01, 0x69, 0xB2, 0x71, 0xEC, 0x01, 0x21,
];

/// Writes the storage key of `SubtensorModule::NetworkRegistrationEscrow` and returns its
/// length.
pub fn encode_into(key: Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..4).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Identity,
        key_output.get_mut(32..36).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}
/// Decodes the entire encoded value of `SubtensorModule::NetworkRegistrationEscrow`.
pub fn decode(input: &[u8]) -> Result<SubtensorModuleNetworkRegistrationEscrow, DecodeError> {
    fixed::complete(input, SubtensorModuleNetworkRegistrationEscrow::decode)
}

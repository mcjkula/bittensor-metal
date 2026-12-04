//! The storage entry `Ethereum::Pending`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::ethereum::receipt::receipt_v4::{self, ReceiptV4};
use crate::registry::ethereum::transaction::transaction_v3::{self, TransactionV3};
use crate::registry::fp_rpc::transaction_status::TransactionStatus;

/// The decoded fields of `Ethereum.Pending`.
#[derive(Debug, Clone, Copy)]
pub struct Pending<'input> {
    /// The `field_0` field of this event.
    pub field_0: TransactionV3<'input>,
    /// The `field_1` field of this event.
    pub field_1: TransactionStatus<'input>,
    /// The `field_2` field of this event.
    pub field_2: ReceiptV4<'input>,
}

impl<'input> Pending<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = transaction_v3::read(rest)?;
        let (field_1, rest) = TransactionStatus::read(rest)?;
        let (field_2, rest) = receipt_v4::read(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}
/// Decodes the complete SCALE result of `Ethereum::Pending`.
pub fn decode(input: &[u8]) -> Result<Pending<'_>, DecodeError> {
    fixed::complete(input, Pending::read)
}
/// The layout of the key of the storage entry `Ethereum::Pending`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
}

const _: () =
    assert!(size_of::<Key>() == 4, "`BittensorMetalNodeSubtensorEthereumPendingKey` is 4 bytes");
const _: () = assert!(
    align_of::<Key>() == 4,
    "`BittensorMetalNodeSubtensorEthereumPendingKey` is aligned to 4"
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

/// The bytes of the encoded storage key, including its prefix.
pub const KEY_BYTES: usize = 36;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x20, 0x13, 0x75, 0x4D, 0xD0, 0x03, 0x84, 0x0A, 0xEA, 0x66, 0xB3, 0x49, 0xF8, 0x24, 0x1E, 0x25,
    0xF3, 0xA6, 0x12, 0xD5, 0x3A, 0xF4, 0xD3, 0xE1, 0x43, 0x69, 0xF0, 0x2B, 0x54, 0xC7, 0xCA, 0x4F,
];

/// Writes the storage key of `Ethereum::Pending` and returns its length.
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

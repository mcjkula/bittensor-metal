//! The storage entry `LimitOrders::ApprovedOrders`.

use metadata::decode::pallet::StorageHasher;
use metadata::storage;
use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_limit_orders::authorization::account_order_approvals::AccountOrderApprovals;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Decodes the complete SCALE result of `LimitOrders::ApprovedOrders`.
pub fn decode(input: &[u8]) -> Result<AccountOrderApprovals<'_>, DecodeError> {
    fixed::complete(input, AccountOrderApprovals::read)
}
/// The layout of the key of the storage entry `LimitOrders::ApprovedOrders`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Key {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
}

const _: () = assert!(
    size_of::<Key>() == 32,
    "`BittensorMetalNodeSubtensorLimitOrdersApprovedOrdersKey` is 32 bytes"
);
const _: () = assert!(
    align_of::<Key>() == 1,
    "`BittensorMetalNodeSubtensorLimitOrdersApprovedOrdersKey` is aligned to 1"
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
pub const KEY_BYTES: usize = 80;

/// The hashed pallet and entry names.
const PREFIX: [u8; 32] = [
    0x48, 0x99, 0x46, 0xC8, 0xCE, 0x27, 0x52, 0xC0, 0xEB, 0xCE, 0x53, 0xF1, 0x67, 0xF6, 0xEF, 0x2E,
    0x8E, 0x82, 0x64, 0x1D, 0xF7, 0x08, 0x2A, 0x13, 0xB2, 0xCB, 0xF0, 0x9F, 0x9C, 0xE1, 0x00, 0xB3,
];

/// Writes the storage key of `LimitOrders::ApprovedOrders` and returns its length.
pub fn encode_into(key: &Key, output: &mut [u8]) -> Result<usize, EncodeError> {
    let key_output = output.first_chunk_mut::<KEY_BYTES>().ok_or(EncodeError::OutputTooSmall)?;
    let mut encoded = [0; Key::ENCODED_BYTES];
    let _: &mut [u8] = key.encode_parts_into(&mut encoded)?;
    let prefix =
        key_output.first_chunk_mut::<{ PREFIX.len() }>().ok_or(EncodeError::OutputTooSmall)?;
    *prefix = PREFIX;
    let _: usize = storage::write_hashed_key(
        encoded.get(0..32).ok_or(EncodeError::OutputTooSmall)?,
        StorageHasher::Blake2_128Concat,
        key_output.get_mut(32..80).ok_or(EncodeError::OutputTooSmall)?,
    )
    .ok_or(EncodeError::OutputTooSmall)?;
    Ok(KEY_BYTES)
}

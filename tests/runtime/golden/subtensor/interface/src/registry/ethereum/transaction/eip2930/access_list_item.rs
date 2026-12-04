//! The type `ethereum.transaction.eip2930.AccessListItem`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::h160;
use crate::sequence::pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor;

/// The decoded fields of `ethereum.transaction.eip2930.AccessListItem`.
#[derive(Debug, Clone, Copy)]
pub struct AccessListItem<'input> {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The `storage_keys` field of this event.
    pub storage_keys: Cursor<'input>,
}

impl<'input> AccessListItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (address, rest) = h160::H160::decode(rest)?;
        let (storage_keys, rest) = Cursor::read_event(rest)?;
        Ok((Self { address, storage_keys }, rest))
    }
}

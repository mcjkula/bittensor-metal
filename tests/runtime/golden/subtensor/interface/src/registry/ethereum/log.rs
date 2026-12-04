//! The type `ethereum.log.Log`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::h160;
use crate::sequence::{
    pallet_subtensor_pallet_event_view_weights_batch_revealed_field2, system_extrinsic_data,
};

/// The decoded fields of `ethereum.log.Log`.
#[derive(Debug, Clone, Copy)]
pub struct Log<'input> {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The `topics` field of this event.
    pub topics: pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor<'input>,
    /// The `data` field of this event.
    pub data: system_extrinsic_data::Cursor<'input>,
}

impl<'input> Log<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (address, rest) = h160::H160::decode(rest)?;
        let (topics, rest) =
            pallet_subtensor_pallet_event_view_weights_batch_revealed_field2::Cursor::read_event(
                rest,
            )?;
        let (data, rest) = system_extrinsic_data::Cursor::read_event(rest)?;
        Ok((Self { address, topics, data }, rest))
    }
}

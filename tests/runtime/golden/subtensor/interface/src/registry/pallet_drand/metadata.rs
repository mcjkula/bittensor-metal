//! The type `pallet_drand.types.Metadata`.

use crate::fixed::DecodeError;
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_drand.types.Metadata`.
#[derive(Debug, Clone, Copy)]
pub struct Metadata<'input> {
    /// The `beacon_id` field of this event.
    pub beacon_id: Cursor<'input>,
}

impl<'input> Metadata<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (beacon_id, rest) = Cursor::read_event(rest)?;
        Ok((Self { beacon_id }, rest))
    }
}

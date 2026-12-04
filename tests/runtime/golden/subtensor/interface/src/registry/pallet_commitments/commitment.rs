//! The type `pallet_commitments.types.CommitmentInfo`.

use crate::fixed::DecodeError;
use crate::sequence::pallet_commitments_types_commitment_fields::Cursor;

/// The decoded fields of `pallet_commitments.types.CommitmentInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Commitment<'input> {
    /// The `fields` field of this event.
    pub fields: Cursor<'input>,
}

impl<'input> Commitment<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (fields, rest) = Cursor::read_event(rest)?;
        Ok((Self { fields }, rest))
    }
}

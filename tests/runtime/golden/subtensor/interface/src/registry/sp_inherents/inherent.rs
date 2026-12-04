//! The type `sp_inherents.InherentData`.

use crate::fixed::DecodeError;
use crate::sequence::sp_inherents_inherent_fields::Cursor;

/// The decoded fields of `sp_inherents.InherentData`.
#[derive(Debug, Clone, Copy)]
pub struct Inherent<'input> {
    /// The `data` field of this event.
    pub data: Cursor<'input>,
}

impl<'input> Inherent<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (data, rest) = Cursor::read_event(rest)?;
        Ok((Self { data }, rest))
    }
}

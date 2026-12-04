//! The type `sp_inherents.CheckInherentsResult`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `sp_inherents.CheckInherentsResult`.
#[derive(Debug, Clone, Copy)]
pub struct SpInherentsInherentFieldsItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: [u8; 8],
    /// The `field_1` field of this event.
    pub field_1: Cursor<'input>,
}

impl<'input> SpInherentsInherentFieldsItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
        let (field_1, rest) = Cursor::read_event(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

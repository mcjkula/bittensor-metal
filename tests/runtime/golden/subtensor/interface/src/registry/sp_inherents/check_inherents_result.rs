//! The type `sp_inherents.CheckInherentsResult`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_inherents::inherent::Inherent;

/// The decoded fields of `sp_inherents.CheckInherentsResult`.
#[derive(Debug, Clone, Copy)]
pub struct CheckInherentsResult<'input> {
    /// The `okay` field of this event.
    pub okay: u8,
    /// The `fatal_error` field of this event.
    pub fatal_error: u8,
    /// The `errors` field of this event.
    pub errors: Inherent<'input>,
}

impl<'input> CheckInherentsResult<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (okay, rest) = fixed::boolean(rest)?;
        let (fatal_error, rest) = fixed::boolean(rest)?;
        let (errors, rest) = Inherent::read(rest)?;
        Ok((Self { okay, fatal_error, errors }, rest))
    }
}

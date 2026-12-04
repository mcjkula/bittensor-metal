//! The type `sp_runtime.transaction_validity.ValidTransaction`.

use crate::fixed::{self, DecodeError};
use crate::sequence::sp_runtime_transaction_validity_valid_transaction_requires::Cursor;

/// The decoded fields of `sp_runtime.transaction_validity.ValidTransaction`.
#[derive(Debug, Clone, Copy)]
pub struct ValidTransaction<'input> {
    /// The `priority` field of this event.
    pub priority: u64,
    /// The `requires` field of this event.
    pub requires: Cursor<'input>,
    /// The `provides` field of this event.
    pub provides: Cursor<'input>,
    /// The `longevity` field of this event.
    pub longevity: u64,
    /// The `propagate` field of this event.
    pub propagate: u8,
}

impl<'input> ValidTransaction<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (priority, rest) = fixed::scalar::<u64>(rest)?;
        let (requires, rest) = Cursor::read_event(rest)?;
        let (provides, rest) = Cursor::read_event(rest)?;
        let (longevity, rest) = fixed::scalar::<u64>(rest)?;
        let (propagate, rest) = fixed::boolean(rest)?;
        Ok((Self { priority, requires, provides, longevity, propagate }, rest))
    }
}

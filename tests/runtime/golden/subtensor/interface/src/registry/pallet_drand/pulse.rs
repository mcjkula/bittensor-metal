//! The type `pallet_drand.types.Pulse`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `pallet_drand.types.Pulse`.
#[derive(Debug, Clone, Copy)]
pub struct Pulse<'input> {
    /// The `round` field of this event.
    pub round: u64,
    /// The `randomness` field of this event.
    pub randomness: Cursor<'input>,
    /// The `signature` field of this event.
    pub signature: Cursor<'input>,
}

impl<'input> Pulse<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (round, rest) = fixed::scalar::<u64>(rest)?;
        let (randomness, rest) = Cursor::read_event(rest)?;
        let (signature, rest) = Cursor::read_event(rest)?;
        Ok((Self { round, randomness, signature }, rest))
    }
}

//! The type `Commitments.ChannelRevealedCommitments`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `Commitments.ChannelRevealedCommitments`.
#[derive(Debug, Clone, Copy)]
pub struct CommitmentsChannelRevealedCommitmentsItem<'input> {
    /// The `field_0` field of this event.
    pub field_0: Cursor<'input>,
    /// The `field_1` field of this event.
    pub field_1: u64,
}

impl<'input> CommitmentsChannelRevealedCommitmentsItem<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (field_0, rest) = Cursor::read_event(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

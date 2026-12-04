//! The decoded sequence `StakeInfoRuntimeApi.get_stake_info_for_coldkey`.

use crate::fixed;
use crate::registry::pallet_subtensor::rpc_info::stake_info::stake::Stake;
use crate::sequence::{self, Sequence};

/// Reads the owned item at the front of a SCALE sequence.
pub fn read_item(input: &[u8]) -> Result<(Stake, &[u8]), fixed::DecodeError> {
    Stake::read(input)
}

/// A cursor over the decoded sequence `StakeInfoRuntimeApi.get_stake_info_for_coldkey`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, read_item)?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<fixed::DecodeError>> {
        let (items, rest) = Sequence::read(input, None, read_item)?;
        Ok((Self { items }, rest))
    }

    /// Reads the counted sequence at the front of the event field.
    pub(crate) fn read_event(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), fixed::DecodeError> {
        Self::read_prefix(input).map_err(|failure| match failure {
            sequence::DecodeError::Length(error) => fixed::DecodeError::Compact(error),
            sequence::DecodeError::Item(error) => error,
            sequence::DecodeError::UnexpectedTrailingBytes => {
                fixed::DecodeError::UnexpectedTrailingBytes
            }
        })
    }

    /// Returns the unread item count and its complete SCALE bytes.
    pub const fn remaining(&self) -> (usize, &'input [u8]) {
        (self.items.count, self.items.remaining)
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<Stake>, fixed::DecodeError> {
        self.items.next_item(read_item)
    }
}

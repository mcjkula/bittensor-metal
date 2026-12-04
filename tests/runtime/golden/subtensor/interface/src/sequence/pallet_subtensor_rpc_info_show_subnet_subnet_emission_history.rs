//! The decoded sequence `SubnetInfoRuntimeApi.get_subnet_state`.

use crate::fixed;
use crate::sequence::{self, Sequence, pallet_subtensor_rpc_info_metagraph_metagraph_emission};

/// A cursor over the decoded sequence `SubnetInfoRuntimeApi.get_subnet_state`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(
            input,
            None,
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event,
        )?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<fixed::DecodeError>> {
        let (items, rest) = Sequence::read(
            input,
            None,
            pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event,
        )?;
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
    pub fn next_item(
        &mut self,
    ) -> Result<
        Option<pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor<'input>>,
        fixed::DecodeError,
    > {
        self.items
            .next_item(pallet_subtensor_rpc_info_metagraph_metagraph_emission::Cursor::read_event)
    }
}

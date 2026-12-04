//! The decoded sequence `SubnetInfoRuntimeApi.get_subnets_info_v2`.

use crate::fixed;
use crate::registry::variants::subnet_info_runtime_api_get_subnet_info_v2::{self, OptionKind};
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SubnetInfoRuntimeApi.get_subnets_info_v2`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, subnet_info_runtime_api_get_subnet_info_v2::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<OptionKind<'input>>, fixed::DecodeError> {
        self.items.next_item(subnet_info_runtime_api_get_subnet_info_v2::read)
    }
}

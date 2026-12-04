//! The decoded sequence `SubnetInfoRuntimeApi.get_all_dynamic_info`.

use crate::fixed;
use crate::registry::variants::subnet_info_runtime_api_get_all_dynamic_info_item::{
    self, OptionKind,
};
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `SubnetInfoRuntimeApi.get_all_dynamic_info`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, subnet_info_runtime_api_get_all_dynamic_info_item::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<OptionKind<'input>>, fixed::DecodeError> {
        self.items.next_item(subnet_info_runtime_api_get_all_dynamic_info_item::read)
    }
}

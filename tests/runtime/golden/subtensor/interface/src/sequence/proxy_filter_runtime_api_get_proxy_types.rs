//! The decoded sequence `ProxyFilterRuntimeApi.get_proxy_types`.

use crate::fixed;
use crate::registry::subtensor_runtime_common::proxy::proxy_type_fields::ProxyTypeFields;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `ProxyFilterRuntimeApi.get_proxy_types`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, ProxyTypeFields::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<ProxyTypeFields<'input>>, fixed::DecodeError> {
        self.items.next_item(ProxyTypeFields::read)
    }
}

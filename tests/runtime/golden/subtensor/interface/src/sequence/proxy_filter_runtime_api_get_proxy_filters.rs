//! The decoded sequence `ProxyFilterRuntimeApi.get_proxy_filters`.

use crate::fixed;
use crate::registry::subtensor_runtime_common::proxy::proxy_filter::ProxyFilter;
use crate::sequence::{self, Sequence};

/// A cursor over the decoded sequence `ProxyFilterRuntimeApi.get_proxy_filters`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, ProxyFilter::read)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<ProxyFilter<'input>>, fixed::DecodeError> {
        self.items.next_item(ProxyFilter::read)
    }
}

//! The type `subtensor_runtime_common.proxy.ProxyFilterInfo`.

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::proxy::filter_mode::{self, FilterMode};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `subtensor_runtime_common.proxy.ProxyFilterInfo`.
#[derive(Debug, Clone, Copy)]
pub struct ProxyFilter<'input> {
    /// The `proxy_type` field of this event.
    pub proxy_type: u8,
    /// The `name` field of this event.
    pub name: Cursor<'input>,
    /// The `deprecated` field of this event.
    pub deprecated: u8,
    /// The `filter_mode` field of this event.
    pub filter_mode: FilterMode<'input>,
}

impl<'input> ProxyFilter<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (proxy_type, rest) = fixed::scalar::<u8>(rest)?;
        let (name, rest) = Cursor::read_event(rest)?;
        let (deprecated, rest) = fixed::boolean(rest)?;
        let (filter_mode, rest) = filter_mode::read(rest)?;
        Ok((Self { proxy_type, name, deprecated, filter_mode }, rest))
    }
}

//! The type `subtensor_runtime_common.proxy.ProxyTypeInfo`.

use crate::fixed::{self, DecodeError};
use crate::sequence::system_extrinsic_data::Cursor;

/// The decoded fields of `subtensor_runtime_common.proxy.ProxyTypeInfo`.
#[derive(Debug, Clone, Copy)]
pub struct ProxyTypeFields<'input> {
    /// The `name` field of this event.
    pub name: Cursor<'input>,
    /// The `index` field of this event.
    pub index: u8,
    /// The `deprecated` field of this event.
    pub deprecated: u8,
}

impl<'input> ProxyTypeFields<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (name, rest) = Cursor::read_event(rest)?;
        let (index, rest) = fixed::scalar::<u8>(rest)?;
        let (deprecated, rest) = fixed::boolean(rest)?;
        Ok((Self { name, index, deprecated }, rest))
    }
}

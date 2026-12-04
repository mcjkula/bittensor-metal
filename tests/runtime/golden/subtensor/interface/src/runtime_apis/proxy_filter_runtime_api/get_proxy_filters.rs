//! The runtime API method `ProxyFilterRuntimeApi::get_proxy_filters`.

use metadata::registry::TypeId;

use crate::input::{self, Encode, EncodeError, Lend};
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The input of `ProxyFilterRuntimeApi::get_proxy_filters`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `proxy_types`, of type `Option`.
    pub proxy_types: Option<&'input [u8]>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        match self.proxy_types {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::elements_len(value0.len(), 1)?)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        match self.proxy_types {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_prefix(value0.len(), rest)?;
                rest = input::write_bytes(value0, rest)?;
            }
        }
        Ok(rest)
    }
}

/// Decodes the complete result of `ProxyFilterRuntimeApi::get_proxy_filters`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(863), None)
}

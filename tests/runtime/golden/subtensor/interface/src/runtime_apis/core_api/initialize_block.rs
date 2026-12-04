//! The runtime API method `Core::initialize_block`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::extrinsic_inclusion_mode::ExtrinsicInclusionMode;
use crate::registry::sp_runtime::generic::header::Header;

/// Decodes the entire SCALE encoding of the `Core::initialize_block` result.
pub fn decode(encoded: &[u8]) -> Result<ExtrinsicInclusionMode, DecodeError> {
    fixed::complete(encoded, ExtrinsicInclusionMode::read)
}
/// The input of `Core::initialize_block`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `header`, of type `sp_runtime::generic::header::Header`.
    pub header: Header<'input>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.header.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.header.write(rest)?;
        Ok(rest)
    }
}

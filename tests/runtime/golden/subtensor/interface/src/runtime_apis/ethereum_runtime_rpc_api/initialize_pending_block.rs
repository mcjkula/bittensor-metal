//! The runtime API method `EthereumRuntimeRPCApi::initialize_pending_block`.

use crate::fixed::{self, DecodeError, DecodedUnit};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::generic::header::Header;

/// The input of `EthereumRuntimeRPCApi::initialize_pending_block`.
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

/// Decodes the entire encoded value of `EthereumRuntimeRPCApi::initialize_pending_block`.
pub fn decode(input: &[u8]) -> Result<DecodedUnit, DecodeError> {
    fixed::unit(input)
}

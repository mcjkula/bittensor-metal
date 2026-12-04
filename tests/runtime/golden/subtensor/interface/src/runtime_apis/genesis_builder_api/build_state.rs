//! The runtime API method `GenesisBuilder::build_state`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::variants::genesis_builder_build_state::{self, ResultKind};

/// Decodes the complete SCALE result of `GenesisBuilder::build_state`.
pub fn decode(input: &[u8]) -> Result<ResultKind<'_>, DecodeError> {
    fixed::complete(input, genesis_builder_build_state::read)
}
/// The input of `GenesisBuilder::build_state`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `json`, of type `Vec<u8>`.
    pub json: &'input [u8],
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.json.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.json.len(), rest)?;
        rest = input::write_bytes(self.json, rest)?;
        Ok(rest)
    }
}

//! The runtime API method `GenesisBuilder::get_preset`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The input of `GenesisBuilder::get_preset`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `id`, of type `Option`.
    pub id: Option<&'input str>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        match self.id {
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
        match self.id {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_prefix(value0.len(), rest)?;
                rest = input::write_bytes(value0.as_bytes(), rest)?;
            }
        }
        Ok(rest)
    }
}

/// Decodes the complete result of `GenesisBuilder::get_preset`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}

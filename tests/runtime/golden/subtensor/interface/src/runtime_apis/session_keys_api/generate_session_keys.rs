//! The runtime API method `SessionKeys::generate_session_keys`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The input of `SessionKeys::generate_session_keys`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `seed`, of type `Option`.
    pub seed: Option<&'input [u8]>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        match self.seed {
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
        match self.seed {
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

/// Decodes the complete result of `SessionKeys::generate_session_keys`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode_bytes(encoded)
}

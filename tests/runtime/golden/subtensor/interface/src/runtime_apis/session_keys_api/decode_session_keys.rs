//! The runtime API method `SessionKeys::decode_session_keys`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::variants::session_keys_decode_session_keys::{self, OptionKind};

/// Decodes the complete SCALE result of `SessionKeys::decode_session_keys`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, session_keys_decode_session_keys::read)
}
/// The input of `SessionKeys::decode_session_keys`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `encoded`, of type `Vec<u8>`.
    pub encoded: &'input [u8],
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.encoded.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.encoded.len(), rest)?;
        rest = input::write_bytes(self.encoded, rest)?;
        Ok(rest)
    }
}

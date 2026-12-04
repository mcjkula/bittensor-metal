//! The type `NeuronCertificate`.

use crate::fixed;
use crate::results::{self, DecodeError};

/// The decoded value of `NeuronCertificate`.
#[derive(Debug, Clone, Copy)]
pub struct NeuronCertificate<'input> {
    /// The upstream `public_key` field.
    pub public_key: &'input [u8],
    /// The upstream `algorithm` field.
    pub algorithm: u8,
}

impl<'input> NeuronCertificate<'input> {
    /// Decodes the whole record.
    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, DecodeError> {
        let rest = encoded;
        let (decoded_public_key, rest) = results::read_bytes(rest).map_err(DecodeError::Bytes)?;
        let (decoded_algorithm, rest) = fixed::scalar::<u8>(rest).map_err(DecodeError::Fixed)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(Self { public_key: decoded_public_key, algorithm: decoded_algorithm })
    }
}

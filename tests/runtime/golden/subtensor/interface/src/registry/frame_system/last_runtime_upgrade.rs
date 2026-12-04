//! The type `LastRuntimeUpgrade`.

use scale::{compact, sequence};

use crate::results::DecodeError;

/// The decoded value of `LastRuntimeUpgrade`.
#[derive(Debug, Clone, Copy)]
pub struct LastRuntimeUpgrade<'input> {
    /// The upstream `spec_version` field.
    pub spec_version: u32,
    /// The upstream `spec_name` field.
    pub spec_name: &'input str,
}

impl<'input> LastRuntimeUpgrade<'input> {
    /// Decodes the whole record.
    pub(crate) fn read(encoded: &'input [u8]) -> Result<Self, DecodeError> {
        let rest = encoded;
        let (decoded_spec_version, rest) =
            compact::decode::<u32>(rest).map_err(DecodeError::Compact)?;
        let (decoded_spec_name, rest) = sequence::decode_str(rest).map_err(DecodeError::Text)?;
        if !rest.is_empty() {
            return Err(DecodeError::UnexpectedTrailingBytes);
        }
        Ok(Self { spec_version: decoded_spec_version, spec_name: decoded_spec_name })
    }
}

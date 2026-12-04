//! The transaction extension `CheckMetadataHash`.

use crate::input::{self, Encode as _, EncodeError};
use crate::registry::frame_metadata_hash_extension::check_metadata_hash::CheckMetadataHash;

/// The input of `CheckMetadataHash`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `value`, of type `frame_metadata_hash_extension::CheckMetadataHash`.
    pub value: CheckMetadataHash,
    /// The field `implicit`, of type `Option`.
    pub implicit: Option<[u8; 32]>,
}

impl Input {
    /// Writes the explicit SCALE encoding.
    pub fn encode_value(
        value: CheckMetadataHash,
        output: &mut [u8; 1],
    ) -> Result<usize, EncodeError> {
        let capacity = output.len();
        let mut rest = output.as_mut_slice();
        rest = value.write(rest)?;
        Ok(capacity.saturating_sub(rest.len()))
    }

    /// Writes the implicit SCALE encoding.
    pub fn encode_implicit(
        implicit: Option<&[u8; 32]>,
        output: &mut [u8; 33],
    ) -> Result<usize, EncodeError> {
        let capacity = output.len();
        let mut rest = output.as_mut_slice();
        match implicit.copied() {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_bytes(&value0, rest)?;
            }
        }
        Ok(capacity.saturating_sub(rest.len()))
    }

    /// Writes the explicit and implicit encodings to scratch and returns their lengths.
    pub fn encode(
        &self,
        value_output: &mut [u8; 1],
        implicit_output: &mut [u8; 33],
    ) -> Result<[usize; 2], EncodeError> {
        let value_len = Self::encode_value(self.value, value_output)?;
        let implicit_len = Self::encode_implicit(self.implicit.as_ref(), implicit_output)?;
        Ok([value_len, implicit_len])
    }
}

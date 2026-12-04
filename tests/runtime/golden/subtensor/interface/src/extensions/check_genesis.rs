//! The transaction extension `CheckGenesis`.

use crate::input::{self, EncodeError};
use crate::registry::primitive_types::h256;

/// The input of `CheckGenesis`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `implicit`, of type `primitive_types::H256`.
    pub implicit: h256::H256,
}

impl Input {
    /// Writes the implicit SCALE encoding.
    pub fn encode_implicit(
        implicit: &h256::H256,
        output: &mut [u8; 32],
    ) -> Result<usize, EncodeError> {
        let capacity = output.len();
        let mut rest = output.as_mut_slice();
        rest = implicit.encode_into(rest).map_err(input::short)?;
        Ok(capacity.saturating_sub(rest.len()))
    }

    /// Writes the explicit and implicit encodings to scratch and returns their lengths.
    pub fn encode(
        &self,
        value_output: &mut [u8; 0],
        implicit_output: &mut [u8; 32],
    ) -> Result<[usize; 2], EncodeError> {
        let _: &mut [u8; 0] = value_output;
        let value_len = 0;
        let implicit_len = Self::encode_implicit(&self.implicit, implicit_output)?;
        Ok([value_len, implicit_len])
    }
}

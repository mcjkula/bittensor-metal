//! The transaction extension `CheckMortality`.

use crate::input::{self, Encode as _, EncodeError};
use crate::registry::node_subtensor_runtime::check_mortality::CheckMortality;
use crate::registry::primitive_types::h256;

/// The input of `CheckMortality`.
#[derive(Debug, Clone, Copy)]
pub struct Input {
    /// The field `value`, of type `node_subtensor_runtime::check_mortality::CheckMortality`.
    pub value: CheckMortality,
    /// The field `implicit`, of type `primitive_types::H256`.
    pub implicit: h256::H256,
}

impl Input {
    /// Writes the explicit SCALE encoding.
    pub fn encode_value(value: CheckMortality, output: &mut [u8; 2]) -> Result<usize, EncodeError> {
        let capacity = output.len();
        let mut rest = output.as_mut_slice();
        rest = value.write(rest)?;
        Ok(capacity.saturating_sub(rest.len()))
    }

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
        value_output: &mut [u8; 2],
        implicit_output: &mut [u8; 32],
    ) -> Result<[usize; 2], EncodeError> {
        let value_len = Self::encode_value(self.value, value_output)?;
        let implicit_len = Self::encode_implicit(&self.implicit, implicit_output)?;
        Ok([value_len, implicit_len])
    }
}

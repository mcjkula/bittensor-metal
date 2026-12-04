//! The type `node_subtensor_runtime.check_nonce.CheckNonce`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `node_subtensor_runtime.check_nonce.CheckNonce`.
#[derive(Debug, Clone, Copy)]
pub struct CheckNonce {
    /// The field `value`, of type `Compact<u32>`.
    pub value: u32,
}

impl Encode for CheckNonce {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::compact_len(u128::from(self.value)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_compact(u128::from(self.value), rest)?;
        Ok(rest)
    }
}

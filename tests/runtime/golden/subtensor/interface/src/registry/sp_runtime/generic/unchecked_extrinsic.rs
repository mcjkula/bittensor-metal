//! The type `sp_runtime.generic.unchecked_extrinsic.UncheckedExtrinsic`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `sp_runtime.generic.unchecked_extrinsic.UncheckedExtrinsic`.
#[derive(Debug, Clone, Copy)]
pub struct UncheckedExtrinsic<'input> {
    /// The field `value`, of type `Vec<u8>`.
    pub value: &'input [u8],
}

impl Encode for UncheckedExtrinsic<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::elements_len(self.value.len(), 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.value.len(), rest)?;
        rest = input::write_bytes(self.value, rest)?;
        Ok(rest)
    }
}

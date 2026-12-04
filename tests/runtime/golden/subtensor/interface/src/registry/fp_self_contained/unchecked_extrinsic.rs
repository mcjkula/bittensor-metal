//! The type `fp_self_contained.unchecked_extrinsic.UncheckedExtrinsic`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_runtime::generic::unchecked_extrinsic;

/// The input of `fp_self_contained.unchecked_extrinsic.UncheckedExtrinsic`.
#[derive(Debug, Clone, Copy)]
pub struct UncheckedExtrinsic<'input> {
    /// The field `value`, of type
    /// `sp_runtime::generic::unchecked_extrinsic::UncheckedExtrinsic`.
    pub value: unchecked_extrinsic::UncheckedExtrinsic<'input>,
}

impl Encode for UncheckedExtrinsic<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.value.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.value.write(rest)?;
        Ok(rest)
    }
}

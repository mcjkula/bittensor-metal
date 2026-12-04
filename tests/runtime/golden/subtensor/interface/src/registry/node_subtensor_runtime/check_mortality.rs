//! The type `node_subtensor_runtime.check_mortality.CheckMortality`.

use runtime::extrinsic::era::Era;

use crate::extensions;
use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `node_subtensor_runtime.check_mortality.CheckMortality`.
#[derive(Debug, Clone, Copy)]
pub struct CheckMortality {
    /// The field `value`, of type `sp_runtime::generic::era::Era`.
    pub value: Era,
}

impl Encode for CheckMortality {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.value.to_wire().1)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = extensions::write_era(self.value, rest)?;
        Ok(rest)
    }
}

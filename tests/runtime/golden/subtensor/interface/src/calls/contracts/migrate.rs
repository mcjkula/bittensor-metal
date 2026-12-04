//! The call `Contracts::migrate`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_weights::weight_v2::weight::Weight;

/// The index of the pallet `Contracts` in the runtime.
pub const PALLET_INDEX: u8 = 29;

/// The index of the call `Contracts::migrate` in its pallet.
pub const CALL_INDEX: u8 = 9;

/// The input of the arguments of the call `Contracts::migrate`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `weight_limit`, of type `sp_weights::weight_v2::Weight`.
    pub weight_limit: Weight,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, self.weight_limit.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.weight_limit.write(rest)?;
        Ok(rest)
    }
}

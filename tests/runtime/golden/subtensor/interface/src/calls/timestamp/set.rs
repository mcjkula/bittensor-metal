//! The call `Timestamp::set`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The index of the pallet `Timestamp` in the runtime.
pub const PALLET_INDEX: u8 = 2;

/// The index of the call `Timestamp::set` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `Timestamp::set`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `now`, of type `Compact<u64>`.
    pub now: u64,
}

impl Encode for Arguments {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::compact_len(u128::from(self.now)))?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_compact(u128::from(self.now), rest)?;
        Ok(rest)
    }
}

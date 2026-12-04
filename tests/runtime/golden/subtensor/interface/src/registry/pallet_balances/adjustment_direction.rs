//! The type `pallet_balances.types.AdjustmentDirection`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `pallet_balances.types.AdjustmentDirection`.
#[derive(Debug, Clone, Copy)]
pub enum AdjustmentDirection {
    /// The variant `Increase`.
    Increase,
    /// The variant `Decrease`.
    Decrease,
}

impl Encode for AdjustmentDirection {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Increase => input::write_bytes(&[0], output),
            Self::Decrease => input::write_bytes(&[1], output),
        }
    }
}

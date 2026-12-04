//! The type `sp_runtime.transaction_validity.TransactionSource`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `sp_runtime.transaction_validity.TransactionSource`.
#[derive(Debug, Clone, Copy)]
pub enum TransactionSource {
    /// The variant `InBlock`.
    InBlock,
    /// The variant `Local`.
    Local,
    /// The variant `External`.
    External,
}

impl Encode for TransactionSource {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::InBlock => input::write_bytes(&[0], output),
            Self::Local => input::write_bytes(&[1], output),
            Self::External => input::write_bytes(&[2], output),
        }
    }
}

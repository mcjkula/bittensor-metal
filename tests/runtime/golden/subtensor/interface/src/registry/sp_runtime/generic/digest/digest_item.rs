//! The type `sp_runtime.generic.digest.DigestItem`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `sp_runtime.generic.digest.DigestItem`.
#[derive(Debug, Clone, Copy)]
pub enum DigestItem<'input> {
    /// The variant `PreRuntime`.
    PreRuntime {
        /// The field `field_0`, of type `[u8; 4]`.
        field_0: [u8; 4],
        /// The field `field_1`, of type `Vec<u8>`.
        field_1: &'input [u8],
    },
    /// The variant `Consensus`.
    Consensus {
        /// The field `field_0`, of type `[u8; 4]`.
        field_0: [u8; 4],
        /// The field `field_1`, of type `Vec<u8>`.
        field_1: &'input [u8],
    },
    /// The variant `Seal`.
    Seal {
        /// The field `field_0`, of type `[u8; 4]`.
        field_0: [u8; 4],
        /// The field `field_1`, of type `Vec<u8>`.
        field_1: &'input [u8],
    },
    /// The variant `Other`.
    Bytes {
        /// The field `value`, of type `Vec<u8>`.
        value: &'input [u8],
    },
    /// The variant `RuntimeEnvironmentUpdated`.
    RuntimeEnvironmentUpdated,
}

impl Encode for DigestItem<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::PreRuntime { field_0: _, field_1 }
            | Self::Consensus { field_0: _, field_1 }
            | Self::Seal { field_0: _, field_1 } => {
                let mut size: usize = 1;
                size = input::add(size, input::array_len(4, 1)?)?;
                size = input::add(size, input::elements_len(field_1.len(), 1)?)?;
                Ok(size)
            }
            Self::Bytes { value } => {
                let mut size: usize = 1;
                size = input::add(size, input::elements_len(value.len(), 1)?)?;
                Ok(size)
            }
            Self::RuntimeEnvironmentUpdated => Ok(1),
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::PreRuntime { field_0, field_1 } => {
                let mut rest = input::write_bytes(&[6], output)?;
                rest = input::write_bytes(&field_0, rest)?;
                rest = input::write_prefix(field_1.len(), rest)?;
                rest = input::write_bytes(field_1, rest)?;
                Ok(rest)
            }
            Self::Consensus { field_0, field_1 } => {
                let mut rest = input::write_bytes(&[4], output)?;
                rest = input::write_bytes(&field_0, rest)?;
                rest = input::write_prefix(field_1.len(), rest)?;
                rest = input::write_bytes(field_1, rest)?;
                Ok(rest)
            }
            Self::Seal { field_0, field_1 } => {
                let mut rest = input::write_bytes(&[5], output)?;
                rest = input::write_bytes(&field_0, rest)?;
                rest = input::write_prefix(field_1.len(), rest)?;
                rest = input::write_bytes(field_1, rest)?;
                Ok(rest)
            }
            Self::Bytes { value } => {
                let mut rest = input::write_bytes(&[0], output)?;
                rest = input::write_prefix(value.len(), rest)?;
                rest = input::write_bytes(value, rest)?;
                Ok(rest)
            }
            Self::RuntimeEnvironmentUpdated => input::write_bytes(&[8], output),
        }
    }
}

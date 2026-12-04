//! The type `pallet_contracts.primitives.Code`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h256;

/// The input of `pallet_contracts.primitives.Code`.
#[derive(Debug, Clone, Copy)]
pub enum Code<'input> {
    /// The variant `Upload`.
    Upload {
        /// The field `value`, of type `Vec<u8>`.
        value: &'input [u8],
    },
    /// The variant `Existing`.
    Existing {
        /// The field `value`, of type `primitive_types::H256`.
        value: h256::H256,
    },
}

impl Encode for Code<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::Upload { value } => {
                let mut size: usize = 1;
                size = input::add(size, input::elements_len(value.len(), 1)?)?;
                Ok(size)
            }
            Self::Existing { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, h256::H256::ENCODED_BYTES)?;
                Ok(size)
            }
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Upload { value } => {
                let mut rest = input::write_bytes(&[0], output)?;
                rest = input::write_prefix(value.len(), rest)?;
                rest = input::write_bytes(value, rest)?;
                Ok(rest)
            }
            Self::Existing { value } => {
                let mut rest = input::write_bytes(&[1], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
        }
    }
}

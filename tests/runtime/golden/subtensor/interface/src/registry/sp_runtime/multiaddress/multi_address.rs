//! The type `sp_runtime.multiaddress.MultiAddress`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The input of `sp_runtime.multiaddress.MultiAddress`.
#[derive(Debug, Clone, Copy)]
pub enum MultiAddress<'input> {
    /// The variant `Id`.
    Id {
        /// The field `value`, of type `sp_core::crypto::AccountId32`.
        value: AccountId32,
    },
    /// The variant `Index`.
    Index,
    /// The variant `Raw`.
    Raw {
        /// The field `value`, of type `Vec<u8>`.
        value: &'input [u8],
    },
    /// The variant `Address32`.
    Address32 {
        /// The field `value`, of type `[u8; 32]`.
        value: [u8; 32],
    },
    /// The variant `Address20`.
    Address20 {
        /// The field `value`, of type `[u8; 20]`.
        value: [u8; 20],
    },
}

impl Encode for MultiAddress<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::Id { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
                Ok(size)
            }
            Self::Index => Ok(1),
            Self::Raw { value } => {
                let mut size: usize = 1;
                size = input::add(size, input::elements_len(value.len(), 1)?)?;
                Ok(size)
            }
            Self::Address32 { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, input::array_len(32, 1)?)?;
                Ok(size)
            }
            Self::Address20 { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, input::array_len(20, 1)?)?;
                Ok(size)
            }
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Id { value } => {
                let mut rest = input::write_bytes(&[0], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::Index => input::write_bytes(&[1], output),
            Self::Raw { value } => {
                let mut rest = input::write_bytes(&[2], output)?;
                rest = input::write_prefix(value.len(), rest)?;
                rest = input::write_bytes(value, rest)?;
                Ok(rest)
            }
            Self::Address32 { value } => {
                let mut rest = input::write_bytes(&[3], output)?;
                rest = input::write_bytes(&value, rest)?;
                Ok(rest)
            }
            Self::Address20 { value } => {
                let mut rest = input::write_bytes(&[4], output)?;
                rest = input::write_bytes(&value, rest)?;
                Ok(rest)
            }
        }
    }
}

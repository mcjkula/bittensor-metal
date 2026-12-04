//! The type `subtensor_hashed.RegistrationDescriptor`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_hashed::{self, mldsa};

/// The input of `subtensor_hashed.RegistrationDescriptor`.
#[derive(Debug, Clone, Copy)]
pub enum RegistrationDescriptor {
    /// The variant `Classical`.
    Classical {
        /// The field `value`, of type `subtensor_hashed::Descriptor`.
        value: subtensor_hashed::descriptor::Descriptor,
    },
    /// The variant `MlDsa65`.
    MlDsa65 {
        /// The field `value`, of type `subtensor_hashed::mldsa::Descriptor`.
        value: mldsa::descriptor::Descriptor,
    },
    /// The variant `Falcon`.
    Falcon {
        /// The field `value`, of type `subtensor_hashed::mldsa::Descriptor`.
        value: mldsa::descriptor::Descriptor,
    },
}

impl Encode for RegistrationDescriptor {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::Classical { value } => {
                let mut size: usize = 1;
                size = input::add(size, value.encoded_len(lent)?)?;
                Ok(size)
            }
            Self::MlDsa65 { value: _ } | Self::Falcon { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, mldsa::descriptor::Descriptor::ENCODED_BYTES)?;
                Ok(size)
            }
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Classical { value } => {
                let mut rest = input::write_bytes(&[0], output)?;
                rest = value.write(rest)?;
                Ok(rest)
            }
            Self::MlDsa65 { value } => {
                let mut rest = input::write_bytes(&[1], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::Falcon { value } => {
                let mut rest = input::write_bytes(&[2], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
        }
    }
}

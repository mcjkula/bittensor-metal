//! The types of the scale-info module `subtensor_hashed::descriptor`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_hashed::scheme::Scheme;

pub mod view;

/// The input of `subtensor_hashed.Descriptor`.
#[derive(Debug, Clone, Copy)]
pub struct Descriptor {
    /// The field `version`, of type `u8`.
    pub version: u8,
    /// The field `scheme`, of type `subtensor_hashed::Scheme`.
    pub scheme: Scheme,
    /// The field `initial_commitment`, of type `[u8; 32]`.
    pub initial_commitment: [u8; 32],
}

impl Encode for Descriptor {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, 1)?;
        size = input::add(size, self.scheme.encoded_len(lent)?)?;
        size = input::add(size, input::array_len(32, 1)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_scalar(self.version, rest)?;
        rest = self.scheme.write(rest)?;
        rest = input::write_bytes(&self.initial_commitment, rest)?;
        Ok(rest)
    }
}

//! The type `frame_metadata_hash_extension.Mode`.

use crate::input::{self, Encode, EncodeError, Lend};

/// The input of `frame_metadata_hash_extension.Mode`.
#[derive(Debug, Clone, Copy)]
pub enum Mode {
    /// The variant `Disabled`.
    Disabled,
    /// The variant `Enabled`.
    Enabled,
}

impl Encode for Mode {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        Ok(1)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Disabled => input::write_bytes(&[0], output),
            Self::Enabled => input::write_bytes(&[1], output),
        }
    }
}

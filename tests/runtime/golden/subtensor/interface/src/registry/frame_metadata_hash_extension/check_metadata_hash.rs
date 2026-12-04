//! The type `frame_metadata_hash_extension.CheckMetadataHash`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::frame_metadata_hash_extension::mode::Mode;

/// The input of `frame_metadata_hash_extension.CheckMetadataHash`.
#[derive(Debug, Clone, Copy)]
pub struct CheckMetadataHash {
    /// The field `mode`, of type `frame_metadata_hash_extension::Mode`.
    pub mode: Mode,
}

impl Encode for CheckMetadataHash {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.mode.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.mode.write(rest)?;
        Ok(rest)
    }
}

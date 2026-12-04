//! The type `sp_weights::RuntimeDbWeight`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `sp_weights::RuntimeDbWeight`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RuntimeDbWeight {
    /// The field `read`, of type `u64`.
    pub read: u64,
    /// The field `write`, of type `u64`.
    pub write: u64,
}

const _: () = assert!(
    size_of::<RuntimeDbWeight>() == 16,
    "`BittensorMetalNodeSubtensorSpWeightsRuntimeDbWeight` is 16 bytes"
);
const _: () = assert!(
    align_of::<RuntimeDbWeight>() == 8,
    "`BittensorMetalNodeSubtensorSpWeightsRuntimeDbWeight` is aligned to 8"
);

impl RuntimeDbWeight {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (read_wire, after_read) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *read_wire = self.read.to_wire();
        rest = after_read;
        let (write_wire, after_write) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *write_wire = self.write.to_wire();
        rest = after_write;
        Ok(rest)
    }
}

//! The type `NonZeroU64`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `NonZeroU64`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct NonZeroU64 {
    /// The field `value`, of type `u64`.
    pub value: u64,
}

const _: () =
    assert!(size_of::<NonZeroU64>() == 8, "`BittensorMetalNodeSubtensorNonZeroU64` is 8 bytes");
const _: () = assert!(
    align_of::<NonZeroU64>() == 8,
    "`BittensorMetalNodeSubtensorNonZeroU64` is aligned to 8"
);

impl NonZeroU64 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value.to_wire();
        rest = after_value;
        Ok(rest)
    }
}

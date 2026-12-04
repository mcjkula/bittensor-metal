//! The type `frame_support::PalletId`.

use scale::output::EncodeError;

/// The layout of `frame_support::PalletId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletId {
    /// The field `value`, of type `[u8; 8]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<PalletId>() == 8,
    "`BittensorMetalNodeSubtensorFrameSupportPalletId` is 8 bytes"
);
const _: () = assert!(
    align_of::<PalletId>() == 1,
    "`BittensorMetalNodeSubtensorFrameSupportPalletId` is aligned to 1"
);

impl PalletId {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 8;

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
        *value_wire = self.value;
        rest = after_value;
        Ok(rest)
    }
}

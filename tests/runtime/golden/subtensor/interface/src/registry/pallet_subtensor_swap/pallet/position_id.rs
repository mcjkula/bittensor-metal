//! The type `pallet_subtensor_swap::pallet::PositionId`.

use scale::output::EncodeError;

/// The layout of `pallet_subtensor_swap::pallet::PositionId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PositionId {
    /// The field `value`, of type `u128`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<PositionId>() == 16,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletPositionId` is 16 bytes"
);
const _: () = assert!(
    align_of::<PositionId>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletPositionId` is aligned to 1"
);

impl PositionId {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 16;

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

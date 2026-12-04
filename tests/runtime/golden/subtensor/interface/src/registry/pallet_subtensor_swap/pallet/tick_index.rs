//! The type `pallet_subtensor_swap::pallet::TickIndex`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `pallet_subtensor_swap::pallet::TickIndex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TickIndex {
    /// The field `value`, of type `i32`.
    pub value: i32,
}

const _: () = assert!(
    size_of::<TickIndex>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletTickIndex` is 4 bytes"
);
const _: () = assert!(
    align_of::<TickIndex>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorSwapPalletTickIndex` is aligned to 4"
);

impl TickIndex {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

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

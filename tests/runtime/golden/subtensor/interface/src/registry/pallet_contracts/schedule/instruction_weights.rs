//! The type `pallet_contracts::schedule::InstructionWeights`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The layout of `pallet_contracts::schedule::InstructionWeights`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct InstructionWeights {
    /// The field `base`, of type `u32`.
    pub base: u32,
}

const _: () = assert!(
    size_of::<InstructionWeights>() == 4,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleInstructionWeights` is 4 bytes"
);
const _: () = assert!(
    align_of::<InstructionWeights>() == 4,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleInstructionWeights` is aligned to 4"
);

impl InstructionWeights {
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
        let (base_wire, after_base) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *base_wire = self.base.to_wire();
        rest = after_base;
        Ok(rest)
    }
}

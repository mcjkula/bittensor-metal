//! The types of the scale-info module `pallet_contracts::schedule`.

use scale::output::EncodeError;

use crate::registry::pallet_contracts::schedule::instruction_weights::InstructionWeights;
use crate::registry::pallet_contracts::schedule::limits::Limits;

pub mod instruction_weights;
pub mod limits;

/// The layout of `pallet_contracts::schedule::Schedule`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Schedule {
    /// The field `limits`, of type `pallet_contracts::schedule::Limits`.
    pub limits: Limits,
    /// The field `instruction_weights`, of type
    /// `pallet_contracts::schedule::InstructionWeights`.
    pub instruction_weights: InstructionWeights,
}

const _: () = assert!(
    size_of::<Schedule>() == 40,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleSchedule` is 40 bytes"
);
const _: () = assert!(
    align_of::<Schedule>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsScheduleSchedule` is aligned to 8"
);

impl Schedule {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.limits.encode_into(rest)?;
        rest = self.instruction_weights.encode_into(rest)?;
        Ok(rest)
    }
}

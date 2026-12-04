//! The call `Grandpa::note_stalled`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `Grandpa` in the runtime.
pub const PALLET_INDEX: u8 = 4;

/// The index of the call `Grandpa::note_stalled` in its pallet.
pub const CALL_INDEX: u8 = 2;

/// The layout of the arguments of the call `Grandpa::note_stalled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `delay`, of type `u32`.
    pub delay: u32,
    /// The field `best_finalized_block_number`, of type `u32`.
    pub best_finalized_block_number: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorGrandpaNoteStalledArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorGrandpaNoteStalledArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 10;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        let (delay_wire, after_delay) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *delay_wire = self.delay.to_wire();
        rest = after_delay;
        let (best_finalized_block_number_wire, after_best_finalized_block_number) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *best_finalized_block_number_wire = self.best_finalized_block_number.to_wire();
        rest = after_best_finalized_block_number;
        Ok(rest)
    }
}

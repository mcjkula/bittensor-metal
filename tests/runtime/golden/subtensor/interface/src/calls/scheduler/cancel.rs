//! The call `Scheduler::cancel`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `Scheduler` in the runtime.
pub const PALLET_INDEX: u8 = 15;

/// The index of the call `Scheduler::cancel` in its pallet.
pub const CALL_INDEX: u8 = 1;

/// The layout of the arguments of the call `Scheduler::cancel`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `when`, of type `u32`.
    pub when: u32,
    /// The field `index`, of type `u32`.
    pub index: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSchedulerCancelArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSchedulerCancelArguments` is aligned to 4"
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
        let (when_wire, after_when) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *when_wire = self.when.to_wire();
        rest = after_when;
        let (index_wire, after_index) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *index_wire = self.index.to_wire();
        rest = after_index;
        Ok(rest)
    }
}

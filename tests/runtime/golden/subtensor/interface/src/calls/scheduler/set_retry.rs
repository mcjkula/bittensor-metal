//! The call `Scheduler::set_retry`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `Scheduler` in the runtime.
pub const PALLET_INDEX: u8 = 15;

/// The index of the call `Scheduler::set_retry` in its pallet.
pub const CALL_INDEX: u8 = 6;

/// The layout of the field `task` of the arguments of the call `Scheduler::set_retry`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ArgumentsTask {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<ArgumentsTask>() == 8,
    "the C struct of the field `task` of the arguments of the call `Scheduler::set_retry` is 8 bytes"
);
const _: () = assert!(
    align_of::<ArgumentsTask>() == 4,
    "the C struct of the field `task` of the arguments of the call `Scheduler::set_retry` is aligned to 4"
);

impl ArgumentsTask {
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
        let (field_0_wire, after_field_0) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_0_wire = self.field_0.to_wire();
        rest = after_field_0;
        let (field_1_wire, after_field_1) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *field_1_wire = self.field_1.to_wire();
        rest = after_field_1;
        Ok(rest)
    }
}

/// The layout of the arguments of the call `Scheduler::set_retry`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `task`, of type `(u32, u32)`.
    pub task: ArgumentsTask,
    /// The field `retries`, of type `u8`.
    pub retries: u8,
    /// The field `period`, of type `u32`.
    pub period: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorSchedulerSetRetryArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSchedulerSetRetryArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 15;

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
        rest = self.task.encode_into(rest)?;
        let (retries_wire, after_retries) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *retries_wire = self.retries.to_wire();
        rest = after_retries;
        let (period_wire, after_period) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *period_wire = self.period.to_wire();
        rest = after_period;
        Ok(rest)
    }
}

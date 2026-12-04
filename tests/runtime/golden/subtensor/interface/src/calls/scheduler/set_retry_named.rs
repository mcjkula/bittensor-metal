//! The call `Scheduler::set_retry_named`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `Scheduler` in the runtime.
pub const PALLET_INDEX: u8 = 15;

/// The index of the call `Scheduler::set_retry_named` in its pallet.
pub const CALL_INDEX: u8 = 7;

/// The layout of the arguments of the call `Scheduler::set_retry_named`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `id`, of type `[u8; 32]`.
    pub id: [u8; Self::ID_BYTES],
    /// The field `retries`, of type `u8`.
    pub retries: u8,
    /// The field `period`, of type `u32`.
    pub period: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 40,
    "`BittensorMetalNodeSubtensorSchedulerSetRetryNamedArguments` is 40 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSchedulerSetRetryNamedArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 39;

    /// The elements of the field `id`.
    pub const ID_BYTES: usize = 32;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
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
        let (prefix_wire, after_prefix) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        let (id_wire, after_id) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *id_wire = self.id;
        rest = after_id;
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

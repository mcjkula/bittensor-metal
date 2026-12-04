//! The call `Scheduler::cancel_retry_named`.

use scale::output::EncodeError;

/// The index of the pallet `Scheduler` in the runtime.
pub const PALLET_INDEX: u8 = 15;

/// The index of the call `Scheduler::cancel_retry_named` in its pallet.
pub const CALL_INDEX: u8 = 9;

/// The layout of the arguments of the call `Scheduler::cancel_retry_named`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `id`, of type `[u8; 32]`.
    pub id: [u8; Self::ID_BYTES],
}

const _: () = assert!(
    size_of::<Arguments>() == 32,
    "`BittensorMetalNodeSubtensorSchedulerCancelRetryNamedArguments` is 32 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorSchedulerCancelRetryNamedArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 34;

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
        Ok(rest)
    }
}

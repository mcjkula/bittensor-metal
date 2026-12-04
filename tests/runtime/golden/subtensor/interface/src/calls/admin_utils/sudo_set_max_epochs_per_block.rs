//! The call `AdminUtils::sudo_set_max_epochs_per_block`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_max_epochs_per_block` in its pallet.
pub const CALL_INDEX: u8 = 96;

/// The layout of the arguments of the call `AdminUtils::sudo_set_max_epochs_per_block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `max_epochs_per_block`, of type `u8`.
    pub max_epochs_per_block: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetMaxEpochsPerBlockArguments` is 1 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetMaxEpochsPerBlockArguments` is aligned to 1"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 3;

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
        let (max_epochs_per_block_wire, after_max_epochs_per_block) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *max_epochs_per_block_wire = self.max_epochs_per_block.to_wire();
        rest = after_max_epochs_per_block;
        Ok(rest)
    }
}

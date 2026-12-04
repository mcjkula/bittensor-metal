//! The call `AdminUtils::sudo_set_max_mechanism_count`.

use scale::output::EncodeError;

use crate::registry::subtensor_runtime_common::mech_id::MechId;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_max_mechanism_count` in its pallet.
pub const CALL_INDEX: u8 = 88;

/// The layout of the arguments of the call `AdminUtils::sudo_set_max_mechanism_count`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `max_mechanism_count`, of type `subtensor_runtime_common::MechId`.
    pub max_mechanism_count: MechId,
}

const _: () = assert!(
    size_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetMaxMechanismCountArguments` is 1 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 1,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetMaxMechanismCountArguments` is aligned to 1"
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
        rest = self.max_mechanism_count.encode_into(rest)?;
        Ok(rest)
    }
}

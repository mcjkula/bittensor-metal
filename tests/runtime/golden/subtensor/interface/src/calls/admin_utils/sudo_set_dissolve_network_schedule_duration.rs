//! The call `AdminUtils::sudo_set_dissolve_network_schedule_duration`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_dissolve_network_schedule_duration` in its
/// pallet.
pub const CALL_INDEX: u8 = 55;

/// The layout of the arguments of the call
/// `AdminUtils::sudo_set_dissolve_network_schedule_duration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `duration`, of type `u32`.
    pub duration: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetDissolveNetworkScheduleDurationArguments` is 4 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetDissolveNetworkScheduleDurationArguments` is aligned to 4"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 6;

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
        let (duration_wire, after_duration) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *duration_wire = self.duration.to_wire();
        rest = after_duration;
        Ok(rest)
    }
}

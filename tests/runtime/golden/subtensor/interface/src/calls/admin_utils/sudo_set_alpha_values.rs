//! The call `AdminUtils::sudo_set_alpha_values`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_alpha_values` in its pallet.
pub const CALL_INDEX: u8 = 51;

/// The layout of the arguments of the call `AdminUtils::sudo_set_alpha_values`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `alpha_low`, of type `u16`.
    pub alpha_low: u16,
    /// The field `alpha_high`, of type `u16`.
    pub alpha_high: u16,
}

const _: () = assert!(
    size_of::<Arguments>() == 6,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetAlphaValuesArguments` is 6 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetAlphaValuesArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 8;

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
        rest = self.netuid.encode_into(rest)?;
        let (alpha_low_wire, after_alpha_low) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *alpha_low_wire = self.alpha_low.to_wire();
        rest = after_alpha_low;
        let (alpha_high_wire, after_alpha_high) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *alpha_high_wire = self.alpha_high.to_wire();
        rest = after_alpha_high;
        Ok(rest)
    }
}

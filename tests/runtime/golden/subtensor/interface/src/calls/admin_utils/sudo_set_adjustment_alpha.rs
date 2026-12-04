//! The call `AdminUtils::sudo_set_adjustment_alpha`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_adjustment_alpha` in its pallet.
pub const CALL_INDEX: u8 = 9;

/// The layout of the arguments of the call `AdminUtils::sudo_set_adjustment_alpha`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `adjustment_alpha`, of type `u64`.
    pub adjustment_alpha: u64,
}

const _: () = assert!(
    size_of::<Arguments>() == 16,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetAdjustmentAlphaArguments` is 16 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetAdjustmentAlphaArguments` is aligned to 8"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 12;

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
        let (adjustment_alpha_wire, after_adjustment_alpha) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *adjustment_alpha_wire = self.adjustment_alpha.to_wire();
        rest = after_adjustment_alpha;
        Ok(rest)
    }
}

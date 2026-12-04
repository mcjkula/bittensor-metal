//! The call `SubtensorModule::set_activity_cutoff_factor`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::set_activity_cutoff_factor` in its pallet.
pub const CALL_INDEX: u8 = 140;

/// The layout of the arguments of the call `SubtensorModule::set_activity_cutoff_factor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `factor_milli`, of type `u32`.
    pub factor_milli: u32,
}

const _: () = assert!(
    size_of::<Arguments>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetActivityCutoffFactorArguments` is 8 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleSetActivityCutoffFactorArguments` is aligned to 4"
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
        let (factor_milli_wire, after_factor_milli) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *factor_milli_wire = self.factor_milli.to_wire();
        rest = after_factor_milli;
        Ok(rest)
    }
}

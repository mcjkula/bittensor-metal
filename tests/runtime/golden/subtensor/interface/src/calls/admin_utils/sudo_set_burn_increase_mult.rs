//! The call `AdminUtils::sudo_set_burn_increase_mult`.

use scale::output::EncodeError;

use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_burn_increase_mult` in its pallet.
pub const CALL_INDEX: u8 = 90;

/// The layout of the arguments of the call `AdminUtils::sudo_set_burn_increase_mult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `burn_increase_mult`, of type `substrate_fixed::FixedU128`.
    pub burn_increase_mult: FixedU128,
}

const _: () = assert!(
    size_of::<Arguments>() == 18,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBurnIncreaseMultArguments` is 18 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetBurnIncreaseMultArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 20;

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
        rest = self.netuid.encode_into(rest)?;
        rest = self.burn_increase_mult.encode_into(rest)?;
        Ok(rest)
    }
}

//! The call `AdminUtils::sudo_set_commit_burn_increase_mult`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::substrate_fixed::fixed_u128::FixedU128;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_commit_burn_increase_mult` in its pallet.
pub const CALL_INDEX: u8 = 127;

/// The layout of the arguments of the call `AdminUtils::sudo_set_commit_burn_increase_mult`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `channel`, of type `u8`.
    pub channel: u8,
    /// The field `value`, of type `substrate_fixed::FixedU128`.
    pub value: FixedU128,
}

const _: () = assert!(
    size_of::<Arguments>() == 20,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetCommitBurnIncreaseMultArguments` is 20 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetCommitBurnIncreaseMultArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 22;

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
        rest = self.mecid.encode_into(rest)?;
        let (channel_wire, after_channel) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *channel_wire = self.channel.to_wire();
        rest = after_channel;
        rest = self.value.encode_into(rest)?;
        Ok(rest)
    }
}

//! The call `AdminUtils::sudo_set_commit_burn_enabled`.

use scale::output::EncodeError;
use scale::primitive::{self, Primitive as _};

use crate::check::CheckedEncodeError;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_commit_burn_enabled` in its pallet.
pub const CALL_INDEX: u8 = 123;

/// The layout of the arguments of the call `AdminUtils::sudo_set_commit_burn_enabled`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `channel`, of type `u8`.
    pub channel: u8,
    /// The field `enabled`, of type `bool`. A `bool`, held as its byte, which is 0 or 1.
    pub enabled: u8,
}

const _: () = assert!(
    size_of::<Arguments>() == 6,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetCommitBurnEnabledArguments` is 6 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorAdminUtilsSudoSetCommitBurnEnabledArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 7;

    /// Writes the encoded call to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], CheckedEncodeError> {
        let _ = self.check()?;
        if output.len() < Self::ENCODED_BYTES {
            return Err(CheckedEncodeError::Output(EncodeError::OutputTooSmall));
        }
        let mut rest = output;
        let (prefix_wire, after_prefix) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *prefix_wire = [PALLET_INDEX, CALL_INDEX];
        rest = after_prefix;
        rest = self.netuid.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        rest = self.mecid.encode_into(rest).map_err(CheckedEncodeError::Output)?;
        let (channel_wire, after_channel) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *channel_wire = self.channel.to_wire();
        rest = after_channel;
        let (enabled_wire, after_enabled) = rest
            .split_first_chunk_mut()
            .ok_or(CheckedEncodeError::Output(EncodeError::OutputTooSmall))?;
        *enabled_wire = self.enabled.to_wire();
        rest = after_enabled;
        Ok(rest)
    }

    /// Validates every `bool` and `char` field of this layout.
    pub(crate) fn check(self) -> Result<Self, CheckedEncodeError> {
        if primitive::bool_from_byte(self.enabled).is_none() {
            return Err(CheckedEncodeError::Bool);
        }
        Ok(self)
    }
}

//! The runtime API method `SubnetRegistrationRuntimeApi::get_commit_burn`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::DecodeError;
use crate::registry::pallet_commitments::commit_burn_parameters::{self, CommitBurnParameters};
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SubnetRegistrationRuntimeApi::get_commit_burn`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `channel`, of type `u8`.
    pub channel: u8,
}

const _: () = assert!(
    size_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetCommitBurnInput` is 4 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetCommitBurnInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.netuid.encode_into(rest)?;
        rest = self.mecid.encode_into(rest)?;
        let (channel_wire, after_channel) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *channel_wire = self.channel.to_wire();
        rest = after_channel;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `SubnetRegistrationRuntimeApi::get_commit_burn`.
pub fn decode(input: &[u8]) -> Result<Option<CommitBurnParameters>, DecodeError> {
    commit_burn_parameters::decode_optional(input)
}

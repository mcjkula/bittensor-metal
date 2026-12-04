//! The runtime API method `SubnetRegistrationRuntimeApi::get_channel_commitment`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::output::{self, DecodedSequence, SequenceError};

/// The layout of the inputs of `SubnetRegistrationRuntimeApi::get_channel_commitment`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `channel`, of type `u8`.
    pub channel: u8,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 36,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetChannelCommitmentInput` is 36 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetChannelCommitmentInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 36;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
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
        rest = self.netuid.encode_into(rest)?;
        rest = self.mecid.encode_into(rest)?;
        let (channel_wire, after_channel) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *channel_wire = self.channel.to_wire();
        rest = after_channel;
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the complete result of `SubnetRegistrationRuntimeApi::get_channel_commitment`.
pub fn decode(encoded: &[u8]) -> Result<Option<DecodedSequence<'_>>, SequenceError> {
    output::decode_optional_bytes(encoded)
}

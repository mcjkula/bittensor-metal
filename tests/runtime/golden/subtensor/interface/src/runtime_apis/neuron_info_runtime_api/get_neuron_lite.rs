//! The runtime API method `NeuronInfoRuntimeApi::get_neuron_lite`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::neuron_info_runtime_api_get_neuron_lite::{self, OptionKind};

/// Decodes the complete SCALE result of `NeuronInfoRuntimeApi::get_neuron_lite`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, neuron_info_runtime_api_get_neuron_lite::read)
}
/// The layout of the inputs of `NeuronInfoRuntimeApi::get_neuron_lite`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `uid`, of type `u16`.
    pub uid: u16,
}

const _: () = assert!(
    size_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorNeuronInfoRuntimeApiGetNeuronLiteInput` is 4 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorNeuronInfoRuntimeApiGetNeuronLiteInput` is aligned to 2"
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
        let (uid_wire, after_uid) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *uid_wire = self.uid.to_wire();
        rest = after_uid;
        Ok(rest)
    }
}

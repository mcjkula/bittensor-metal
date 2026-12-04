//! The call `SubtensorModule::commit_mechanism_weights`.

use scale::output::EncodeError;

use crate::registry::primitive_types::h256;
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::commit_mechanism_weights` in its pallet.
pub const CALL_INDEX: u8 = 115;

/// The layout of the arguments of the call `SubtensorModule::commit_mechanism_weights`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `commit_hash`, of type `primitive_types::H256`.
    pub commit_hash: h256::H256,
}

const _: () = assert!(
    size_of::<Arguments>() == 36,
    "`BittensorMetalNodeSubtensorSubtensorModuleCommitMechanismWeightsArguments` is 36 bytes"
);
const _: () = assert!(
    align_of::<Arguments>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleCommitMechanismWeightsArguments` is aligned to 2"
);

impl Arguments {
    /// The bytes of the encoded call: the pallet index, the call index and the arguments.
    pub const ENCODED_BYTES: usize = 37;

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
        rest = self.commit_hash.encode_into(rest)?;
        Ok(rest)
    }
}

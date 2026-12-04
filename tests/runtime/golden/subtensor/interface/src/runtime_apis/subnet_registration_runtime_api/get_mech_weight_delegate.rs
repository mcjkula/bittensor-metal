//! The runtime API method `SubnetRegistrationRuntimeApi::get_mech_weight_delegate`.

use scale::output::EncodeError;

use crate::fixed::DecodeError;
use crate::registry::sp_core::crypto::account_id32::{self, AccountId32};
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The layout of the inputs of `SubnetRegistrationRuntimeApi::get_mech_weight_delegate`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mecid`, of type `subtensor_runtime_common::MechId`.
    pub mecid: MechId,
    /// The field `hotkey`, of type `sp_core::crypto::AccountId32`.
    pub hotkey: AccountId32,
}

const _: () = assert!(
    size_of::<Input>() == 36,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetMechWeightDelegateInput` is 36 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetRegistrationRuntimeApiGetMechWeightDelegateInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 35;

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
        rest = self.hotkey.encode_into(rest)?;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of
/// `SubnetRegistrationRuntimeApi::get_mech_weight_delegate`.
pub fn decode(input: &[u8]) -> Result<Option<AccountId32>, DecodeError> {
    account_id32::decode_optional(input)
}

//! The runtime API method `SubnetInfoRuntimeApi::get_dynamic_info`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::subnet_info_runtime_api_get_all_dynamic_info_item::{
    self, OptionKind,
};

/// Decodes the complete SCALE result of `SubnetInfoRuntimeApi::get_dynamic_info`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, subnet_info_runtime_api_get_all_dynamic_info_item::read)
}
/// The layout of the inputs of `SubnetInfoRuntimeApi::get_dynamic_info`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
}

const _: () = assert!(
    size_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetDynamicInfoInput` is 2 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 2,
    "`BittensorMetalNodeSubtensorSubnetInfoRuntimeApiGetDynamicInfoInput` is aligned to 2"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 2;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        rest = self.netuid.encode_into(rest)?;
        Ok(rest)
    }
}

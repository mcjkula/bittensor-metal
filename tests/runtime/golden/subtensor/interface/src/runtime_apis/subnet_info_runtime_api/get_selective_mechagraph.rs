//! The runtime API method `SubnetInfoRuntimeApi::get_selective_mechagraph`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::mech_id::MechId;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::registry::variants::subnet_info_runtime_api_get_selective_metagraph::{
    self, OptionKind,
};

/// Decodes the complete SCALE result of `SubnetInfoRuntimeApi::get_selective_mechagraph`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, subnet_info_runtime_api_get_selective_metagraph::read)
}
/// The input of `SubnetInfoRuntimeApi::get_selective_mechagraph`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `subid`, of type `subtensor_runtime_common::MechId`.
    pub subid: MechId,
    /// The field `metagraph_indexes`, of type `Vec<u16>`.
    pub metagraph_indexes: &'input [u16],
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, MechId::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.metagraph_indexes.len(), 2)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.subid.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.metagraph_indexes.len(), rest)?;
        for value0 in self.metagraph_indexes {
            rest = input::write_scalar(*value0, rest)?;
        }
        Ok(rest)
    }
}

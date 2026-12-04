//! The call `AdminUtils::sudo_set_liquid_alpha_consensus_mode`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::pallet::consensus_mode::ConsensusMode;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_liquid_alpha_consensus_mode` in its pallet.
pub const CALL_INDEX: u8 = 104;

/// The input of the arguments of the call `AdminUtils::sudo_set_liquid_alpha_consensus_mode`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `mode`, of type `pallet_subtensor::pallet::ConsensusMode`.
    pub mode: ConsensusMode,
}

impl Encode for Arguments {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, self.mode.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = self.mode.write(rest)?;
        Ok(rest)
    }
}

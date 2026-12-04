//! The type `pallet_subtensor.subnets.emission_weights.EmissionSlot`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The input of `pallet_subtensor.subnets.emission_weights.EmissionSlot`.
#[derive(Debug, Clone, Copy)]
pub enum EmissionSlot {
    /// The variant `Burn`.
    Burn,
    /// The variant `Recycle`.
    Recycle,
    /// The variant `Owner`.
    Owner,
    /// The variant `Validator`.
    Validator,
    /// The variant `Miner`.
    Miner,
    /// The variant `Gamma`.
    Gamma {
        /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
        netuid: NetUid,
    },
}

impl Encode for EmissionSlot {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::Burn | Self::Recycle | Self::Owner | Self::Validator | Self::Miner => Ok(1),
            Self::Gamma { netuid: _ } => {
                let mut size: usize = 1;
                size = input::add(size, NetUid::ENCODED_BYTES)?;
                Ok(size)
            }
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::Burn => input::write_bytes(&[0], output),
            Self::Recycle => input::write_bytes(&[1], output),
            Self::Owner => input::write_bytes(&[2], output),
            Self::Validator => input::write_bytes(&[3], output),
            Self::Miner => input::write_bytes(&[4], output),
            Self::Gamma { netuid } => {
                let mut rest = input::write_bytes(&[5], output)?;
                rest = netuid.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
        }
    }
}

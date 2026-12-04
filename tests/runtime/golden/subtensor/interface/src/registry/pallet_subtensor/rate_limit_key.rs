//! The type `pallet_subtensor.RateLimitKey`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_subtensor::rate_limiting::hyperparameter::Hyperparameter;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The input of `pallet_subtensor.RateLimitKey`.
#[derive(Debug, Clone, Copy)]
pub enum RateLimitKey {
    /// The variant `SetSNOwnerHotkey`.
    SetSnOwnerHotkey {
        /// The field `value`, of type `subtensor_runtime_common::NetUid`.
        value: NetUid,
    },
    /// The variant `OwnerHyperparamUpdate`.
    OwnerHyperparamUpdate {
        /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
        field_0: NetUid,
        /// The field `field_1`, of type
        /// `pallet_subtensor::utils::rate_limiting::Hyperparameter`.
        field_1: Hyperparameter,
    },
    /// The variant `NetworkLastRegistered`.
    NetworkLastRegistered,
    /// The variant `LastTxBlock`.
    LastTxBlock {
        /// The field `value`, of type `sp_core::crypto::AccountId32`.
        value: AccountId32,
    },
    /// The variant `LastTxBlockChildKeyTake`.
    LastTxBlockChildKeyTake {
        /// The field `value`, of type `sp_core::crypto::AccountId32`.
        value: AccountId32,
    },
    /// The variant `LastTxBlockDelegateTake`.
    LastTxBlockDelegateTake {
        /// The field `value`, of type `sp_core::crypto::AccountId32`.
        value: AccountId32,
    },
    /// The variant `AddStakeBurn`.
    AddStakeBurn {
        /// The field `value`, of type `subtensor_runtime_common::NetUid`.
        value: NetUid,
    },
}

impl Encode for RateLimitKey {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        match *self {
            Self::SetSnOwnerHotkey { value: _ } | Self::AddStakeBurn { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, NetUid::ENCODED_BYTES)?;
                Ok(size)
            }
            Self::OwnerHyperparamUpdate { field_0: _, field_1 } => {
                let mut size: usize = 1;
                size = input::add(size, NetUid::ENCODED_BYTES)?;
                size = input::add(size, field_1.encoded_len(lent)?)?;
                Ok(size)
            }
            Self::NetworkLastRegistered => Ok(1),
            Self::LastTxBlock { value: _ }
            | Self::LastTxBlockChildKeyTake { value: _ }
            | Self::LastTxBlockDelegateTake { value: _ } => {
                let mut size: usize = 1;
                size = input::add(size, AccountId32::ENCODED_BYTES)?;
                Ok(size)
            }
        }
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        match *self {
            Self::SetSnOwnerHotkey { value } => {
                let mut rest = input::write_bytes(&[0], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::OwnerHyperparamUpdate { field_0, field_1 } => {
                let mut rest = input::write_bytes(&[1], output)?;
                rest = field_0.encode_into(rest).map_err(input::short)?;
                rest = field_1.write(rest)?;
                Ok(rest)
            }
            Self::NetworkLastRegistered => input::write_bytes(&[2], output),
            Self::LastTxBlock { value } => {
                let mut rest = input::write_bytes(&[3], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::LastTxBlockChildKeyTake { value } => {
                let mut rest = input::write_bytes(&[4], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::LastTxBlockDelegateTake { value } => {
                let mut rest = input::write_bytes(&[5], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
            Self::AddStakeBurn { value } => {
                let mut rest = input::write_bytes(&[6], output)?;
                rest = value.encode_into(rest).map_err(input::short)?;
                Ok(rest)
            }
        }
    }
}

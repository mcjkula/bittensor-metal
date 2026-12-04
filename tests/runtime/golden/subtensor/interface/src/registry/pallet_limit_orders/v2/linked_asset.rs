//! The type `pallet_limit_orders.v2.LinkedAsset`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The SCALE variants of `pallet_limit_orders.v2.LinkedAsset`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LinkedAsset {
    /// The upstream `Tao` variant.
    Tao,
    /// The upstream `Alpha` variant.
    Alpha {
        /// The `netuid` field of this event.
        netuid: NetUid,
        /// The `hotkey` field of this event.
        hotkey: AccountId32,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(LinkedAsset, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((LinkedAsset::Tao, rest)),
        1 => {
            let (netuid, rest) = NetUid::decode(rest)?;
            let (hotkey, rest) = AccountId32::decode(rest)?;
            Ok((LinkedAsset::Alpha { netuid, hotkey }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

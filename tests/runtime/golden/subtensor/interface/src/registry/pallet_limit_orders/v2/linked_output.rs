//! The type `pallet_limit_orders.v2.LinkedOutput`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_limit_orders::v2::linked_asset::{self, LinkedAsset};
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// The decoded fields of `pallet_limit_orders.v2.LinkedOutput`.
#[derive(Debug, Clone, Copy)]
pub struct LinkedOutput {
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The `asset` field of this event.
    pub asset: LinkedAsset,
    /// The `total` field of this event.
    pub total: u64,
    /// The `expires_at` field of this event.
    pub expires_at: u64,
}

impl LinkedOutput {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (signer, rest) = AccountId32::decode(rest)?;
        let (asset, rest) = linked_asset::read(rest)?;
        let (total, rest) = fixed::scalar::<u64>(rest)?;
        let (expires_at, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { signer, asset, total, expires_at }, rest))
    }
}

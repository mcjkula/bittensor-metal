//! The type `pallet_balances.types.BalanceLock`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_balances::reasons::Reasons;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The decoded fields of `pallet_balances.types.BalanceLock`.
#[derive(Debug, Clone, Copy)]
pub struct BalanceLock {
    /// The `id` field of this event.
    pub id: [u8; 8],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The `reasons` field of this event.
    pub reasons: Reasons,
}

impl BalanceLock {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (id, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
        let (amount, rest) = TaoBalance::decode(rest)?;
        let (reasons, rest) = Reasons::read(rest)?;
        Ok((Self { id, amount, reasons }, rest))
    }
}

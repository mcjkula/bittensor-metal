//! The type `frame_support.traits.tokens.misc.IdAmount`.

use crate::fixed::DecodeError;
use crate::registry::node_subtensor_runtime::runtime_hold_reason::{self, RuntimeHoldReason};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The decoded fields of `frame_support.traits.tokens.misc.IdAmount`.
#[derive(Debug, Clone, Copy)]
pub struct IdAmount {
    /// The `id` field of this event.
    pub id: RuntimeHoldReason,
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

impl IdAmount {
    /// Reads the fields of this composite in SCALE order.
    pub fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (id, rest) = runtime_hold_reason::read(rest)?;
        let (amount, rest) = TaoBalance::decode(rest)?;
        Ok((Self { id, amount }, rest))
    }
}

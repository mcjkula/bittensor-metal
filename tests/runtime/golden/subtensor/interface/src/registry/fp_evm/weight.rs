//! The type `fp_evm.WeightInfo`.

use crate::fixed::DecodeError;
use crate::registry::variants::pallet_limit_orders_authorization_account_order_approvals_highest_nonce::{self, OptionKind};

/// The decoded fields of `fp_evm.WeightInfo`.
#[derive(Debug, Clone, Copy)]
pub struct Weight {
    /// The `ref_time_limit` field of this event.
    pub ref_time_limit: OptionKind,
    /// The `proof_size_limit` field of this event.
    pub proof_size_limit: OptionKind,
    /// The `ref_time_usage` field of this event.
    pub ref_time_usage: OptionKind,
    /// The `proof_size_usage` field of this event.
    pub proof_size_usage: OptionKind,
}

impl Weight {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (ref_time_limit, rest) =
            pallet_limit_orders_authorization_account_order_approvals_highest_nonce::read(rest)?;
        let (proof_size_limit, rest) =
            pallet_limit_orders_authorization_account_order_approvals_highest_nonce::read(rest)?;
        let (ref_time_usage, rest) =
            pallet_limit_orders_authorization_account_order_approvals_highest_nonce::read(rest)?;
        let (proof_size_usage, rest) =
            pallet_limit_orders_authorization_account_order_approvals_highest_nonce::read(rest)?;
        Ok((Self { ref_time_limit, proof_size_limit, ref_time_usage, proof_size_usage }, rest))
    }
}

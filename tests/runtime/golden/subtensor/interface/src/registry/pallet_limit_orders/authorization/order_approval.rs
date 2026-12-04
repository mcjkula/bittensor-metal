//! The type `pallet_limit_orders.authorization.OrderApproval`.

use crate::fixed::{self, DecodeError};
use crate::registry::primitive_types::h256;
use crate::registry::variants::pallet_limit_orders_authorization_order_approval_status::{
    self, OptionKind,
};

/// The decoded fields of `pallet_limit_orders.authorization.OrderApproval`.
#[derive(Debug, Clone, Copy)]
pub struct OrderApproval {
    /// The `id` field of this event.
    pub id: h256::H256,
    /// The `commitment` field of this event.
    pub commitment: [u8; 64],
    /// The `expiry` field of this event.
    pub expiry: u64,
    /// The `status` field of this event.
    pub status: OptionKind,
}

impl OrderApproval {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (id, rest) = h256::H256::decode(rest)?;
        let (commitment, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 64])?;
        let (expiry, rest) = fixed::scalar::<u64>(rest)?;
        let (status, rest) = pallet_limit_orders_authorization_order_approval_status::read(rest)?;
        Ok((Self { id, commitment, expiry, status }, rest))
    }
}

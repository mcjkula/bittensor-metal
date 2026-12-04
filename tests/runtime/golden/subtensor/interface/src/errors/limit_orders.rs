//! The errors of the `LimitOrders` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_limit_orders::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `LimitOrders` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

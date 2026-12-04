//! The errors of the `Balances` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_balances::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Balances` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

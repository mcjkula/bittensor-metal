//! The errors of the `Contracts` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_contracts::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Contracts` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

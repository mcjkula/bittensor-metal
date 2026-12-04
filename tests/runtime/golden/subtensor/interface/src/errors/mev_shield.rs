//! The errors of the `MevShield` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_shield::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `MevShield` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

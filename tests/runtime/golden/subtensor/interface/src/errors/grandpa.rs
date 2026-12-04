//! The errors of the `Grandpa` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_grandpa::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Grandpa` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

//! The errors of the `Drand` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_drand::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Drand` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

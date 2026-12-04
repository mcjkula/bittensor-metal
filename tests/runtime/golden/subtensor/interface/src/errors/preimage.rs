//! The errors of the `Preimage` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_preimage::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Preimage` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

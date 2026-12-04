//! The errors of the `Commitments` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Commitments` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

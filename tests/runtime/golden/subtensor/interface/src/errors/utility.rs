//! The errors of the `Utility` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_utility::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Utility` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

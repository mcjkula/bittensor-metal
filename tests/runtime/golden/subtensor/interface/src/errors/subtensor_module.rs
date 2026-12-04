//! The errors of the `SubtensorModule` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `SubtensorModule` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

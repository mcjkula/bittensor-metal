//! The errors of the `Ethereum` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_ethereum::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Ethereum` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

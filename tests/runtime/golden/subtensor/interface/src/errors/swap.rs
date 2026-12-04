//! The errors of the `Swap` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_swap::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Swap` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

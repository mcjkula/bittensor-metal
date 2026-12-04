//! The errors of the `Crowdloan` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_crowdloan::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Crowdloan` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

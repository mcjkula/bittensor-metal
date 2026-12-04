//! The errors of the `Proxy` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_subtensor_proxy::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Proxy` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

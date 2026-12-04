//! The errors of the `Scheduler` pallet.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_scheduler::pallet::error::Kind;

/// Decodes the entire SCALE encoding of the `Scheduler` pallet error.
pub fn decode(encoded: &[u8]) -> Result<Kind, DecodeError> {
    fixed::complete(encoded, Kind::read)
}

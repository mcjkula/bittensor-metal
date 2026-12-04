//! The runtime API method `BlockBuilder::check_inherents`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_inherents::check_inherents_result::CheckInherentsResult;

/// Decodes the complete SCALE result of `BlockBuilder::check_inherents`.
pub fn decode(input: &[u8]) -> Result<CheckInherentsResult<'_>, DecodeError> {
    fixed::complete(input, CheckInherentsResult::read)
}

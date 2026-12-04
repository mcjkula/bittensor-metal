//! The view function `Proxy::check_permissions`.

use crate::fixed::{self, DecodeError};

/// Decodes the entire encoded value of `Proxy::check_permissions`.
pub fn decode(input: &[u8]) -> Result<u8, DecodeError> {
    fixed::complete(input, fixed::boolean)
}

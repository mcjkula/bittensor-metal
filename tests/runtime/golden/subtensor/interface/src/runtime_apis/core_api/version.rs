//! The runtime API method `Core::version`.

use crate::registry::sp_version::runtime_version::RuntimeVersion;
use crate::results::DecodeError;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// Decodes `Core::version`.
pub fn decode(encoded: &[u8]) -> Result<RuntimeVersion<'_>, DecodeError> {
    RuntimeVersion::read(encoded)
}

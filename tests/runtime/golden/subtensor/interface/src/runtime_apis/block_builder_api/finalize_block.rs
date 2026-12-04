//! The runtime API method `BlockBuilder::finalize_block`.

use crate::fixed::{self, DecodeError};
use crate::registry::sp_runtime::generic::header::view::HeaderView;

/// Decodes the complete SCALE result of `BlockBuilder::finalize_block`.
pub fn decode(input: &[u8]) -> Result<HeaderView<'_>, DecodeError> {
    fixed::complete(input, HeaderView::read)
}
/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;

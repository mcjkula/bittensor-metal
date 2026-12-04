//! The type `subtensor_runtime_common.proxy.FilterMode`.

use crate::fixed::{self, DecodeError};
use crate::sequence::subtensor_runtime_common_proxy_filter_mode_view_allow::Cursor;

/// The SCALE variants of `subtensor_runtime_common.proxy.FilterMode`.
#[derive(Debug, Clone, Copy)]
pub enum FilterMode<'input> {
    /// The upstream `AllowAll` variant.
    AllowAll,
    /// The upstream `Allow` variant.
    Allow {
        /// The `value` field of this event.
        value: Cursor<'input>,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(FilterMode<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((FilterMode::AllowAll, rest)),
        1 => {
            let (value, rest) = Cursor::read_event(rest)?;
            Ok((FilterMode::Allow { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

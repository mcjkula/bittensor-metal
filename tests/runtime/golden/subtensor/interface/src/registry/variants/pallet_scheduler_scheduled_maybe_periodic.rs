//! The type `Option`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Option`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OptionKind {
    /// The upstream `None` variant.
    None,
    /// The upstream `Some` variant.
    Some {
        /// The `value` field of this event.
        value: [u32; 2],
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(OptionKind, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((OptionKind::None, rest)),
        1 => {
            let (value, rest) = fixed::array(rest, fixed::scalar::<u32>, [0; 2])?;
            Ok((OptionKind::Some { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

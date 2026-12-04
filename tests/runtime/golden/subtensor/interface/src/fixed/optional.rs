//! Prefix readers of optional fixed-width values.

use crate::fixed::{self, DecodeError};

/// Reads the option from the front of the encoding.
pub(crate) fn read_optional_u32(input: &[u8]) -> Result<(Option<u32>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = fixed::scalar::<u32>(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

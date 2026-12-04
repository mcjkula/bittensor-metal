//! The type `Result`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `Result`.
#[derive(Debug, Clone, Copy)]
pub enum ResultKind<'input> {
    /// The upstream `Ok` variant.
    Ok,
    /// The upstream `Err` variant.
    Err {
        /// The `value` field of this event.
        value: &'input str,
    },
}

/// Reads the tagged value at the front of the encoding.
pub(crate) fn read(input: &[u8]) -> Result<(ResultKind<'_>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((ResultKind::Ok, rest)),
        1 => {
            let (value, rest) = fixed::text(rest)?;
            Ok((ResultKind::Err { value }, rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

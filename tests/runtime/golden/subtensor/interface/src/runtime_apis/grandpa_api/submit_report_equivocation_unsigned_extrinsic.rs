//! The runtime API method `GrandpaApi::submit_report_equivocation_unsigned_extrinsic`.

use crate::fixed::{self, DecodeError};

/// Decodes the entire encoded value of
/// `GrandpaApi::submit_report_equivocation_unsigned_extrinsic`.
pub fn decode(input: &[u8]) -> Result<Option<()>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => Ok((Some(()), rest)),
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

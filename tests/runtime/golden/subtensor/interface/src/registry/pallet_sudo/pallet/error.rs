//! The type `Sudo` pallet error.

use crate::fixed::{self, DecodeError};

/// An error of the `Sudo` pallet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Kind {
    /// The upstream `RequireSudo` variant.
    RequireSudo = 0,
}

const _: () = assert!(size_of::<Kind>() == 1 && align_of::<Kind>() == 1, "one SCALE tag byte");

impl Kind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::RequireSudo,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

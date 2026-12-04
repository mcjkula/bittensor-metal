//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DepositKind {
    /// The upstream `Proxies` variant.
    Proxies = 0,
    /// The upstream `Announcements` variant.
    Announcements = 1,
}

const _: () =
    assert!(size_of::<DepositKind>() == 1 && align_of::<DepositKind>() == 1, "one SCALE tag byte");

impl DepositKind {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Proxies,
            1 => Self::Announcements,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

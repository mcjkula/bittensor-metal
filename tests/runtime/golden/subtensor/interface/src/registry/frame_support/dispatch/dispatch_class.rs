//! The type `System.Events`.

use crate::fixed::{self, DecodeError};

/// The SCALE variants of `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum DispatchClass {
    /// The upstream `Normal` variant.
    Normal = 0,
    /// The upstream `Operational` variant.
    Operational = 1,
    /// The upstream `Mandatory` variant.
    Mandatory = 2,
}

const _: () = assert!(
    size_of::<DispatchClass>() == 1 && align_of::<DispatchClass>() == 1,
    "one SCALE tag byte"
);

impl DispatchClass {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::Normal,
            1 => Self::Operational,
            2 => Self::Mandatory,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

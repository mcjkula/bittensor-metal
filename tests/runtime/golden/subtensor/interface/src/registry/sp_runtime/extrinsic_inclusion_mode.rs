//! The type `Core::initialize_block` result.

use crate::fixed::{self, DecodeError};

/// The result of `Core::initialize_block`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ExtrinsicInclusionMode {
    /// The upstream `AllExtrinsics` variant.
    AllExtrinsics = 0,
    /// The upstream `OnlyInherents` variant.
    OnlyInherents = 1,
}

const _: () = assert!(
    size_of::<ExtrinsicInclusionMode>() == 1 && align_of::<ExtrinsicInclusionMode>() == 1,
    "one SCALE tag byte"
);

impl ExtrinsicInclusionMode {
    /// Reads the variant at the front of `input`.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        let kind = match tag {
            0 => Self::AllExtrinsics,
            1 => Self::OnlyInherents,
            _ => return Err(DecodeError::InvalidTag),
        };
        Ok((kind, rest))
    }
}

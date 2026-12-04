//! The type `pallet_commitments::types::UsageTracker`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_commitments::types::UsageTracker`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct UsageTracker {
    /// The field `last_epoch`, of type `u64`.
    pub last_epoch: u64,
    /// The field `used_space`, of type `u64`.
    pub used_space: u64,
}

const _: () = assert!(
    size_of::<UsageTracker>() == 16,
    "`BittensorMetalNodeSubtensorPalletCommitmentsTypesUsageTracker` is 16 bytes"
);
const _: () = assert!(
    align_of::<UsageTracker>() == 8,
    "`BittensorMetalNodeSubtensorPalletCommitmentsTypesUsageTracker` is aligned to 8"
);

impl UsageTracker {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (last_epoch, rest) = fixed::scalar::<u64>(rest)?;
        let (used_space, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { last_epoch, used_space }, rest))
    }
}

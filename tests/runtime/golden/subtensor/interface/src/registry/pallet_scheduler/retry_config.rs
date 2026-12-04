//! The type `pallet_scheduler::RetryConfig`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_scheduler::RetryConfig`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct RetryConfig {
    /// The field `total_retries`, of type `u8`.
    pub total_retries: u8,
    /// The field `remaining`, of type `u8`.
    pub remaining: u8,
    /// The field `period`, of type `u32`.
    pub period: u32,
}

const _: () = assert!(
    size_of::<RetryConfig>() == 8,
    "`BittensorMetalNodeSubtensorPalletSchedulerRetryConfig` is 8 bytes"
);
const _: () = assert!(
    align_of::<RetryConfig>() == 4,
    "`BittensorMetalNodeSubtensorPalletSchedulerRetryConfig` is aligned to 4"
);

impl RetryConfig {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 6;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (total_retries, rest) = fixed::scalar::<u8>(rest)?;
        let (remaining, rest) = fixed::scalar::<u8>(rest)?;
        let (period, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { total_retries, remaining, period }, rest))
    }
}

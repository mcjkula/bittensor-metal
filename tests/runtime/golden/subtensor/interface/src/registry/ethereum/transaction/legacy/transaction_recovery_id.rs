//! The type `ethereum::transaction::legacy::TransactionRecoveryId`.

use crate::fixed::{self, DecodeError};

/// The layout of `ethereum::transaction::legacy::TransactionRecoveryId`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct TransactionRecoveryId {
    /// The field `value`, of type `u64`.
    pub value: u64,
}

const _: () = assert!(
    size_of::<TransactionRecoveryId>() == 8,
    "`BittensorMetalNodeSubtensorEthereumTransactionLegacyTransactionRecoveryId` is 8 bytes"
);
const _: () = assert!(
    align_of::<TransactionRecoveryId>() == 8,
    "`BittensorMetalNodeSubtensorEthereumTransactionLegacyTransactionRecoveryId` is aligned to 8"
);

impl TransactionRecoveryId {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { value }, rest))
    }
}

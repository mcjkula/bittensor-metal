//! The type `pallet_contracts::storage::DeletionQueueManager`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_contracts::storage::DeletionQueueManager`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DeletionQueue {
    /// The field `insert_counter`, of type `u32`.
    pub insert_counter: u32,
    /// The field `delete_counter`, of type `u32`.
    pub delete_counter: u32,
}

const _: () = assert!(
    size_of::<DeletionQueue>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsStorageDeletionQueue` is 8 bytes"
);
const _: () = assert!(
    align_of::<DeletionQueue>() == 4,
    "`BittensorMetalNodeSubtensorPalletContractsStorageDeletionQueue` is aligned to 4"
);

impl DeletionQueue {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (insert_counter, rest) = fixed::scalar::<u32>(rest)?;
        let (delete_counter, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { insert_counter, delete_counter }, rest))
    }
}

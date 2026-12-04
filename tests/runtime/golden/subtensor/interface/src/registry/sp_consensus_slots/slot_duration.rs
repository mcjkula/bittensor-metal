//! The type `sp_consensus_slots::SlotDuration`.

use crate::fixed::{self, DecodeError};

/// The layout of `sp_consensus_slots::SlotDuration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SlotDuration {
    /// The field `value`, of type `u64`.
    pub value: u64,
}

const _: () = assert!(
    size_of::<SlotDuration>() == 8,
    "`BittensorMetalNodeSubtensorSpConsensusSlotsSlotDuration` is 8 bytes"
);
const _: () = assert!(
    align_of::<SlotDuration>() == 8,
    "`BittensorMetalNodeSubtensorSpConsensusSlotsSlotDuration` is aligned to 8"
);

impl SlotDuration {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { value }, rest))
    }
}

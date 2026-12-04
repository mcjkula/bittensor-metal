//! The layout of the compact item
//! `BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeSpecVersion`.

use scale::compact;

use crate::fixed::DecodeError;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeSpecVersion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct FrameSystemLastRuntimeUpgradeSpecVersion {
    /// The value held by the compact.
    pub value: u32,
}

const _: () = assert!(
    size_of::<FrameSystemLastRuntimeUpgradeSpecVersion>() == 4,
    "`BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeSpecVersion` is 4 bytes"
);
const _: () = assert!(
    align_of::<FrameSystemLastRuntimeUpgradeSpecVersion>() == 4,
    "`BittensorMetalNodeSubtensorFrameSystemLastRuntimeUpgradeSpecVersion` is aligned to 4"
);

impl FrameSystemLastRuntimeUpgradeSpecVersion {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u32>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: raw }, rest))
    }
}

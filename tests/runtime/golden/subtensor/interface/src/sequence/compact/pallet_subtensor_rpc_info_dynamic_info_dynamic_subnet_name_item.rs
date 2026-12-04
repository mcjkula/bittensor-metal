//! The layout of the compact item
//! `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem`.

use scale::compact;

use crate::fixed::DecodeError;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem {
    /// The value held by the compact.
    pub value: u8,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem` is 1 bytes"
);
const _: () = assert!(
    align_of::<PalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem>() == 1,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem` is aligned to 1"
);

impl PalletSubtensorRpcInfoDynamicInfoDynamicSubnetNameItem {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u8>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: raw }, rest))
    }
}

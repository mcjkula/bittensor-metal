//! The layout of the compact item
//! `BittensorMetalNodeSubtensorPalletSubtensorPalletEventViewBatchWeightsCompletedField0Item`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorPalletSubtensorPalletEventViewBatchWeightsCompletedField0Item`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item {
    /// The value held by the compact.
    pub value: NetUid,
}

const _: () = assert!(
    size_of::<PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletEventViewBatchWeightsCompletedField0Item` is 2 bytes"
);
const _: () = assert!(
    align_of::<PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletEventViewBatchWeightsCompletedField0Item` is aligned to 2"
);

impl PalletSubtensorPalletEventViewBatchWeightsCompletedField0Item {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u16>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: NetUid { value: raw } }, rest))
    }
}

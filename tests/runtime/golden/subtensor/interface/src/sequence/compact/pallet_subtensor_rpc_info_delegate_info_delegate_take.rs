//! The layout of the compact item
//! `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDelegateInfoDelegateTake`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::sp_arithmetic::per_things::per_u16::PerU16;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDelegateInfoDelegateTake`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoDelegateInfoDelegateTake {
    /// The value held by the compact.
    pub value: PerU16,
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoDelegateInfoDelegateTake>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDelegateInfoDelegateTake` is 2 bytes"
);
const _: () = assert!(
    align_of::<PalletSubtensorRpcInfoDelegateInfoDelegateTake>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoDelegateInfoDelegateTake` is aligned to 2"
);

impl PalletSubtensorRpcInfoDelegateInfoDelegateTake {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u16>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: PerU16 { value: raw } }, rest))
    }
}

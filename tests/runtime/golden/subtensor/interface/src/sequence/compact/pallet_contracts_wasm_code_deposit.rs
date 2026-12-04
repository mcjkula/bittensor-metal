//! The layout of the compact item `BittensorMetalNodeSubtensorPalletContractsWasmCodeDeposit`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The value of the compact item `BittensorMetalNodeSubtensorPalletContractsWasmCodeDeposit`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletContractsWasmCodeDeposit {
    /// The value held by the compact.
    pub value: TaoBalance,
}

const _: () = assert!(
    size_of::<PalletContractsWasmCodeDeposit>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsWasmCodeDeposit` is 8 bytes"
);
const _: () = assert!(
    align_of::<PalletContractsWasmCodeDeposit>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsWasmCodeDeposit` is aligned to 8"
);

impl PalletContractsWasmCodeDeposit {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u64>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: TaoBalance { value: raw } }, rest))
    }
}

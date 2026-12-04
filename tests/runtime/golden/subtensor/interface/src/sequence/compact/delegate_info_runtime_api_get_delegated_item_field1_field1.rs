//! The layout of the compact item
//! `BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegatedItemField1Field1`.

use scale::compact;

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;

/// The value of the compact item
/// `BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegatedItemField1Field1`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct DelegateInfoRuntimeApiGetDelegatedItemField1Field1 {
    /// The value held by the compact.
    pub value: AlphaBalance,
}

const _: () = assert!(
    size_of::<DelegateInfoRuntimeApiGetDelegatedItemField1Field1>() == 8,
    "`BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegatedItemField1Field1` is 8 bytes"
);
const _: () = assert!(
    align_of::<DelegateInfoRuntimeApiGetDelegatedItemField1Field1>() == 8,
    "`BittensorMetalNodeSubtensorDelegateInfoRuntimeApiGetDelegatedItemField1Field1` is aligned to 8"
);

impl DelegateInfoRuntimeApiGetDelegatedItemField1Field1 {
    /// Reads this compact and returns the bytes after it.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let (raw, rest) = compact::decode::<u64>(input).map_err(DecodeError::Compact)?;
        Ok((Self { value: AlphaBalance { value: raw } }, rest))
    }
}

//! The type `pallet_balances::types::ExtraFlags`.

use crate::fixed::{self, DecodeError};

/// The layout of `pallet_balances::types::ExtraFlags`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct ExtraFlags {
    /// The field `value`, of type `u128`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<ExtraFlags>() == 16,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesExtraFlags` is 16 bytes"
);
const _: () = assert!(
    align_of::<ExtraFlags>() == 1,
    "`BittensorMetalNodeSubtensorPalletBalancesTypesExtraFlags` is aligned to 1"
);

impl ExtraFlags {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 16;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 16;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 16])?;
        Ok((Self { value }, rest))
    }
}

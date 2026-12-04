//! The runtime API method `BetaBasketRuntimeApi::get_beta_index`.

use crate::fixed::{self, DecodeError};
use crate::registry::substrate_fixed::fixed_u128::FixedU128;

/// The method takes no inputs and its encoding is empty.
pub const ENCODED_BYTES: usize = 0;
/// The layout of the field `value` of the result of `BetaBasketRuntimeApi.get_beta_index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetBetaIndexFields {
    /// The field `field_0`, of type `substrate_fixed::FixedU128`.
    pub field_0: FixedU128,
    /// The field `field_1`, of type `substrate_fixed::FixedU128`.
    pub field_1: FixedU128,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetBetaIndexFields>() == 32,
    "the C struct of the field `value` of the result of `BetaBasketRuntimeApi.get_beta_index` is 32 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetBetaIndexFields>() == 1,
    "the C struct of the field `value` of the result of `BetaBasketRuntimeApi.get_beta_index` is aligned to 1"
);

impl BetaBasketRuntimeApiGetBetaIndexFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = FixedU128::decode(rest)?;
        let (field_1, rest) = FixedU128::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of the result of `BetaBasketRuntimeApi.get_beta_index`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetBetaIndex {
    /// The field `value`, of type `(substrate_fixed::FixedU128, substrate_fixed::FixedU128)`.
    pub value: BetaBasketRuntimeApiGetBetaIndexFields,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetBetaIndex>() == 32,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetBetaIndex` is 32 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetBetaIndex>() == 1,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetBetaIndex` is aligned to 1"
);

impl BetaBasketRuntimeApiGetBetaIndex {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = BetaBasketRuntimeApiGetBetaIndexFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// Decodes the entire encoded value of `BetaBasketRuntimeApi::get_beta_index`.
pub fn decode(input: &[u8]) -> Result<BetaBasketRuntimeApiGetBetaIndex, DecodeError> {
    fixed::complete(input, BetaBasketRuntimeApiGetBetaIndex::decode)
}

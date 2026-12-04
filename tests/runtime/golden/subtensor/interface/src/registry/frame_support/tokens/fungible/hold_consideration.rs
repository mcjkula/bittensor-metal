//! The type `frame_support::traits::tokens::fungible::HoldConsideration`.

use crate::fixed::DecodeError;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of `frame_support::traits::tokens::fungible::HoldConsideration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct HoldConsideration {
    /// The field `value`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub value: TaoBalance,
}

const _: () = assert!(
    size_of::<HoldConsideration>() == 8,
    "`BittensorMetalNodeSubtensorFrameSupportTraitsTokensFungibleHoldConsideration` is 8 bytes"
);
const _: () = assert!(
    align_of::<HoldConsideration>() == 8,
    "`BittensorMetalNodeSubtensorFrameSupportTraitsTokensFungibleHoldConsideration` is aligned to 8"
);

impl HoldConsideration {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = TaoBalance::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

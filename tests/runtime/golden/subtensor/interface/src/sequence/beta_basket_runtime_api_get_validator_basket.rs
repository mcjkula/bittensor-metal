//! The decoded sequence `BetaBasketRuntimeApi.get_validator_basket`.

use crate::fixed;
use crate::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `BetaBasketRuntimeApi.get_validator_basket`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetValidatorBasketFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `subtensor_runtime_common::currency::AlphaBalance`.
    pub field_1: AlphaBalance,
    /// The field `field_2`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub field_2: TaoBalance,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetValidatorBasketFields>() == 24,
    "the C struct of the field `value` of an item of the sequence `BetaBasketRuntimeApi.get_validator_basket` is 24 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetValidatorBasketFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `BetaBasketRuntimeApi.get_validator_basket` is aligned to 8"
);

impl BetaBasketRuntimeApiGetValidatorBasketFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 18;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = AlphaBalance::decode(rest)?;
        let (field_2, rest) = TaoBalance::decode(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}

/// The layout of an item of the sequence `BetaBasketRuntimeApi.get_validator_basket`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetValidatorBasket {
    /// The field `value`.
    ///
    /// Type: `(subtensor_runtime_common::NetUid,
    /// subtensor_runtime_common::currency::AlphaBalance,
    /// subtensor_runtime_common::currency::TaoBalance)`.
    pub value: BetaBasketRuntimeApiGetValidatorBasketFields,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetValidatorBasket>() == 24,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetValidatorBasket` is 24 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetValidatorBasket>() == 8,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetValidatorBasket` is aligned to 8"
);

impl BetaBasketRuntimeApiGetValidatorBasket {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 18;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = BetaBasketRuntimeApiGetValidatorBasketFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `BetaBasketRuntimeApi.get_validator_basket`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, BetaBasketRuntimeApiGetValidatorBasket::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<BetaBasketRuntimeApiGetValidatorBasket>, fixed::DecodeError> {
        self.items.next_item(BetaBasketRuntimeApiGetValidatorBasket::decode)
    }
}

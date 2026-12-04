//! The decoded sequence `BetaBasketRuntimeApi.get_root_basket_positions`.

use crate::fixed;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `BetaBasketRuntimeApi.get_root_basket_positions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetRootBasketPositionsFields {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
    /// The field `field_2`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub field_2: TaoBalance,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetRootBasketPositionsFields>() == 48,
    "the C struct of the field `value` of an item of the sequence `BetaBasketRuntimeApi.get_root_basket_positions` is 48 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetRootBasketPositionsFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `BetaBasketRuntimeApi.get_root_basket_positions` is aligned to 8"
);

impl BetaBasketRuntimeApiGetRootBasketPositionsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 48;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        let (field_2, rest) = TaoBalance::decode(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}

/// The layout of an item of the sequence `BetaBasketRuntimeApi.get_root_basket_positions`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct BetaBasketRuntimeApiGetRootBasketPositions {
    /// The field `value`, of type `(sp_core::crypto::AccountId32, u64,
    /// subtensor_runtime_common::currency::TaoBalance)`.
    pub value: BetaBasketRuntimeApiGetRootBasketPositionsFields,
}

const _: () = assert!(
    size_of::<BetaBasketRuntimeApiGetRootBasketPositions>() == 48,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetRootBasketPositions` is 48 bytes"
);
const _: () = assert!(
    align_of::<BetaBasketRuntimeApiGetRootBasketPositions>() == 8,
    "`BittensorMetalNodeSubtensorBetaBasketRuntimeApiGetRootBasketPositions` is aligned to 8"
);

impl BetaBasketRuntimeApiGetRootBasketPositions {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 48;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = BetaBasketRuntimeApiGetRootBasketPositionsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `BetaBasketRuntimeApi.get_root_basket_positions`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, BetaBasketRuntimeApiGetRootBasketPositions::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<BetaBasketRuntimeApiGetRootBasketPositions>, fixed::DecodeError> {
        self.items.next_item(BetaBasketRuntimeApiGetRootBasketPositions::decode)
    }
}

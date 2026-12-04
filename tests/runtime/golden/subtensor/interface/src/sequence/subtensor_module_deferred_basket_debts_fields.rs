//! The decoded sequence `SubtensorModule.DeferredBasketDebts`.

use crate::fixed;
use crate::registry::pallet_subtensor::staking::deferred_dividends::deferred_basket_debt::DeferredBasketDebt;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `SubtensorModule.DeferredBasketDebts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketDebtsFieldsFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type
    /// `pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt`.
    pub field_1: DeferredBasketDebt,
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketDebtsFieldsFields>() == 32,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.DeferredBasketDebts` is 32 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleDeferredBasketDebtsFieldsFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.DeferredBasketDebts` is aligned to 8"
);

impl SubtensorModuleDeferredBasketDebtsFieldsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 26;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = DeferredBasketDebt::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.DeferredBasketDebts`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleDeferredBasketDebtsFields {
    /// The field `value`, of type `(subtensor_runtime_common::NetUid,
    /// pallet_subtensor::staking::deferred_dividends::DeferredBasketDebt)`.
    pub value: SubtensorModuleDeferredBasketDebtsFieldsFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleDeferredBasketDebtsFields>() == 32,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketDebtsFields` is 32 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleDeferredBasketDebtsFields>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleDeferredBasketDebtsFields` is aligned to 8"
);

impl SubtensorModuleDeferredBasketDebtsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 26;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleDeferredBasketDebtsFieldsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.DeferredBasketDebts`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, SubtensorModuleDeferredBasketDebtsFields::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleDeferredBasketDebtsFields>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleDeferredBasketDebtsFields::decode)
    }
}

//! The decoded sequence `GammaRuntimeApi.get_gamma_balances`.

use crate::fixed;
use crate::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `GammaRuntimeApi.get_gamma_balances`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GammaRuntimeApiGetGammaBalancesFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `subtensor_runtime_common::currency::GammaBalance`.
    pub field_1: GammaBalance,
}

const _: () = assert!(
    size_of::<GammaRuntimeApiGetGammaBalancesFields>() == 16,
    "the C struct of the field `value` of an item of the sequence `GammaRuntimeApi.get_gamma_balances` is 16 bytes"
);
const _: () = assert!(
    align_of::<GammaRuntimeApiGetGammaBalancesFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `GammaRuntimeApi.get_gamma_balances` is aligned to 8"
);

impl GammaRuntimeApiGetGammaBalancesFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = GammaBalance::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `GammaRuntimeApi.get_gamma_balances`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct GammaRuntimeApiGetGammaBalances {
    /// The field `value`, of type `(subtensor_runtime_common::NetUid,
    /// subtensor_runtime_common::currency::GammaBalance)`.
    pub value: GammaRuntimeApiGetGammaBalancesFields,
}

const _: () = assert!(
    size_of::<GammaRuntimeApiGetGammaBalances>() == 16,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiGetGammaBalances` is 16 bytes"
);
const _: () = assert!(
    align_of::<GammaRuntimeApiGetGammaBalances>() == 8,
    "`BittensorMetalNodeSubtensorGammaRuntimeApiGetGammaBalances` is aligned to 8"
);

impl GammaRuntimeApiGetGammaBalances {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = GammaRuntimeApiGetGammaBalancesFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `GammaRuntimeApi.get_gamma_balances`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, GammaRuntimeApiGetGammaBalances::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<GammaRuntimeApiGetGammaBalances>, fixed::DecodeError> {
        self.items.next_item(GammaRuntimeApiGetGammaBalances::decode)
    }
}

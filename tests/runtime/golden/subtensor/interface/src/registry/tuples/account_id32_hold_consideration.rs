//! The type a fixed SCALE tuple.

use crate::fixed::DecodeError;
use crate::registry::frame_support::tokens::fungible::hold_consideration::HoldConsideration;
use crate::registry::sp_core::crypto::account_id32::AccountId32;

/// Consecutive fixed SCALE values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Tuple {
    /// The tuple field at index 0.
    pub field_0: AccountId32,
    /// The tuple field at index 1.
    pub field_1: HoldConsideration,
}

const _: () =
    assert!(size_of::<Tuple>() == 40 && align_of::<Tuple>() == 8, "consecutive C tuple fields");

impl Tuple {
    /// Reads the tuple at the start of the input.
    pub(crate) fn read(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = HoldConsideration::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

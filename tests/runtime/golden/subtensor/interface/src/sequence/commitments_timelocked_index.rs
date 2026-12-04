//! The decoded sequence `Commitments.TimelockedIndex`.

use crate::fixed;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `Commitments.TimelockedIndex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CommitmentsTimelockedIndexFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `sp_core::crypto::AccountId32`.
    pub field_1: AccountId32,
}

const _: () = assert!(
    size_of::<CommitmentsTimelockedIndexFields>() == 34,
    "the C struct of the field `value` of an item of the sequence `Commitments.TimelockedIndex` is 34 bytes"
);
const _: () = assert!(
    align_of::<CommitmentsTimelockedIndexFields>() == 2,
    "the C struct of the field `value` of an item of the sequence `Commitments.TimelockedIndex` is aligned to 2"
);

impl CommitmentsTimelockedIndexFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = AccountId32::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `Commitments.TimelockedIndex`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct CommitmentsTimelockedIndex {
    /// The field `value`, of type `(subtensor_runtime_common::NetUid,
    /// sp_core::crypto::AccountId32)`.
    pub value: CommitmentsTimelockedIndexFields,
}

const _: () = assert!(
    size_of::<CommitmentsTimelockedIndex>() == 34,
    "`BittensorMetalNodeSubtensorCommitmentsTimelockedIndex` is 34 bytes"
);
const _: () = assert!(
    align_of::<CommitmentsTimelockedIndex>() == 2,
    "`BittensorMetalNodeSubtensorCommitmentsTimelockedIndex` is aligned to 2"
);

impl CommitmentsTimelockedIndex {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 34;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = CommitmentsTimelockedIndexFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `Commitments.TimelockedIndex`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, CommitmentsTimelockedIndex::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<CommitmentsTimelockedIndex>, fixed::DecodeError> {
        self.items.next_item(CommitmentsTimelockedIndex::decode)
    }
}

//! The decoded sequence `SubtensorModule.RootClaimable`.

use crate::fixed;
use crate::registry::substrate_fixed::fixed_i128::FixedI128;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `SubtensorModule.RootClaimable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleRootClaimableFields {
    /// The field `field_0`, of type `subtensor_runtime_common::NetUid`.
    pub field_0: NetUid,
    /// The field `field_1`, of type `substrate_fixed::FixedI128`.
    pub field_1: FixedI128,
}

const _: () = assert!(
    size_of::<SubtensorModuleRootClaimableFields>() == 18,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.RootClaimable` is 18 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleRootClaimableFields>() == 2,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.RootClaimable` is aligned to 2"
);

impl SubtensorModuleRootClaimableFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 18;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = NetUid::decode(rest)?;
        let (field_1, rest) = FixedI128::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.RootClaimable`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleRootClaimable {
    /// The field `value`, of type `(subtensor_runtime_common::NetUid,
    /// substrate_fixed::FixedI128)`.
    pub value: SubtensorModuleRootClaimableFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleRootClaimable>() == 18,
    "`BittensorMetalNodeSubtensorSubtensorModuleRootClaimable` is 18 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleRootClaimable>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleRootClaimable` is aligned to 2"
);

impl SubtensorModuleRootClaimable {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 18;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleRootClaimableFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.RootClaimable`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubtensorModuleRootClaimable::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleRootClaimable>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleRootClaimable::decode)
    }
}

//! The decoded sequence `SubtensorModule.WeightCommits`.

use crate::fixed;
use crate::registry::primitive_types::h256;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `SubtensorModule.WeightCommits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleWeightCommitsFields {
    /// The field `field_0`, of type `primitive_types::H256`.
    pub field_0: h256::H256,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
    /// The field `field_2`, of type `u64`.
    pub field_2: u64,
    /// The field `field_3`, of type `u64`.
    pub field_3: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleWeightCommitsFields>() == 56,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.WeightCommits` is 56 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleWeightCommitsFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.WeightCommits` is aligned to 8"
);

impl SubtensorModuleWeightCommitsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 56;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = h256::H256::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        let (field_2, rest) = fixed::scalar::<u64>(rest)?;
        let (field_3, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1, field_2, field_3 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.WeightCommits`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleWeightCommits {
    /// The field `value`, of type `(primitive_types::H256, u64, u64, u64)`.
    pub value: SubtensorModuleWeightCommitsFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleWeightCommits>() == 56,
    "`BittensorMetalNodeSubtensorSubtensorModuleWeightCommits` is 56 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleWeightCommits>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleWeightCommits` is aligned to 8"
);

impl SubtensorModuleWeightCommits {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 56;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleWeightCommitsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.WeightCommits`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubtensorModuleWeightCommits::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleWeightCommits>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleWeightCommits::decode)
    }
}

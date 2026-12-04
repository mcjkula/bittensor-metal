//! The decoded sequence `SubtensorModule.Weights`.

use crate::fixed;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `SubtensorModule.Weights`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleWeightsFields {
    /// The field `field_0`, of type `u16`.
    pub field_0: u16,
    /// The field `field_1`, of type `u16`.
    pub field_1: u16,
}

const _: () = assert!(
    size_of::<SubtensorModuleWeightsFields>() == 4,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.Weights` is 4 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleWeightsFields>() == 2,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.Weights` is aligned to 2"
);

impl SubtensorModuleWeightsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u16>(rest)?;
        let (field_1, rest) = fixed::scalar::<u16>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.Weights`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleWeights {
    /// The field `value`, of type `(u16, u16)`.
    pub value: SubtensorModuleWeightsFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleWeights>() == 4,
    "`BittensorMetalNodeSubtensorSubtensorModuleWeights` is 4 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleWeights>() == 2,
    "`BittensorMetalNodeSubtensorSubtensorModuleWeights` is aligned to 2"
);

impl SubtensorModuleWeights {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleWeightsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.Weights`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubtensorModuleWeights::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<SubtensorModuleWeights>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleWeights::decode)
    }
}

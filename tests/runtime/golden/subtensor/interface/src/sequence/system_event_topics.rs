//! The decoded sequence `System.EventTopics`.

use crate::fixed;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `System.EventTopics`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SystemEventTopicsFields {
    /// The field `field_0`, of type `u32`.
    pub field_0: u32,
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<SystemEventTopicsFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `System.EventTopics` is 8 bytes"
);
const _: () = assert!(
    align_of::<SystemEventTopicsFields>() == 4,
    "the C struct of the field `value` of an item of the sequence `System.EventTopics` is aligned to 4"
);

impl SystemEventTopicsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u32>(rest)?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `System.EventTopics`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SystemEventTopics {
    /// The field `value`, of type `(u32, u32)`.
    pub value: SystemEventTopicsFields,
}

const _: () = assert!(
    size_of::<SystemEventTopics>() == 8,
    "`BittensorMetalNodeSubtensorSystemEventTopics` is 8 bytes"
);
const _: () = assert!(
    align_of::<SystemEventTopics>() == 4,
    "`BittensorMetalNodeSubtensorSystemEventTopics` is aligned to 4"
);

impl SystemEventTopics {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SystemEventTopicsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `System.EventTopics`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SystemEventTopics::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<SystemEventTopics>, fixed::DecodeError> {
        self.items.next_item(SystemEventTopics::decode)
    }
}

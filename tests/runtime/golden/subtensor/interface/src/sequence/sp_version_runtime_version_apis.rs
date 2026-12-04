//! The decoded sequence `sp_version.RuntimeVersion`.

use crate::fixed;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `sp_version.RuntimeVersion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SpVersionRuntimeVersionApisFields {
    /// The field `field_0`, of type `[u8; 8]`.
    pub field_0: [u8; Self::FIELD_0_BYTES],
    /// The field `field_1`, of type `u32`.
    pub field_1: u32,
}

const _: () = assert!(
    size_of::<SpVersionRuntimeVersionApisFields>() == 12,
    "the C struct of the field `value` of an item of the sequence `sp_version.RuntimeVersion` is 12 bytes"
);
const _: () = assert!(
    align_of::<SpVersionRuntimeVersionApisFields>() == 4,
    "the C struct of the field `value` of an item of the sequence `sp_version.RuntimeVersion` is aligned to 4"
);

impl SpVersionRuntimeVersionApisFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// The elements of the field `field_0`.
    pub const FIELD_0_BYTES: usize = 8;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 8])?;
        let (field_1, rest) = fixed::scalar::<u32>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `sp_version.RuntimeVersion`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SpVersionRuntimeVersionApis {
    /// The field `value`, of type `([u8; 8], u32)`.
    pub value: SpVersionRuntimeVersionApisFields,
}

const _: () = assert!(
    size_of::<SpVersionRuntimeVersionApis>() == 12,
    "`BittensorMetalNodeSubtensorSpVersionRuntimeVersionApis` is 12 bytes"
);
const _: () = assert!(
    align_of::<SpVersionRuntimeVersionApis>() == 4,
    "`BittensorMetalNodeSubtensorSpVersionRuntimeVersionApis` is aligned to 4"
);

impl SpVersionRuntimeVersionApis {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 12;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SpVersionRuntimeVersionApisFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `sp_version.RuntimeVersion`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SpVersionRuntimeVersionApis::decode)?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<fixed::DecodeError>> {
        let (items, rest) = Sequence::read(input, None, SpVersionRuntimeVersionApis::decode)?;
        Ok((Self { items }, rest))
    }

    /// Returns the unread item count and its complete SCALE bytes.
    pub const fn remaining(&self) -> (usize, &'input [u8]) {
        (self.items.count, self.items.remaining)
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(&mut self) -> Result<Option<SpVersionRuntimeVersionApis>, fixed::DecodeError> {
        self.items.next_item(SpVersionRuntimeVersionApis::decode)
    }
}

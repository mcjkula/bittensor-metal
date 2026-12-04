//! The decoded sequence `SubtensorModule.AssociatedUidsByEvmAddress`.

use crate::fixed;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `SubtensorModule.AssociatedUidsByEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAssociatedUidsByEvmAddressFields {
    /// The field `field_0`, of type `u16`.
    pub field_0: u16,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedUidsByEvmAddressFields>() == 16,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.AssociatedUidsByEvmAddress` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAssociatedUidsByEvmAddressFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.AssociatedUidsByEvmAddress` is aligned to 8"
);

impl SubtensorModuleAssociatedUidsByEvmAddressFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = fixed::scalar::<u16>(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.AssociatedUidsByEvmAddress`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleAssociatedUidsByEvmAddress {
    /// The field `value`, of type `(u16, u64)`.
    pub value: SubtensorModuleAssociatedUidsByEvmAddressFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleAssociatedUidsByEvmAddress>() == 16,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedUidsByEvmAddress` is 16 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleAssociatedUidsByEvmAddress>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleAssociatedUidsByEvmAddress` is aligned to 8"
);

impl SubtensorModuleAssociatedUidsByEvmAddress {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 10;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleAssociatedUidsByEvmAddressFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.AssociatedUidsByEvmAddress`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, SubtensorModuleAssociatedUidsByEvmAddress::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleAssociatedUidsByEvmAddress>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleAssociatedUidsByEvmAddress::decode)
    }
}

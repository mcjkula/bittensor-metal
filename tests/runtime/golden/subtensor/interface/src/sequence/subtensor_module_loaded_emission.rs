//! The decoded sequence `SubtensorModule.LoadedEmission`.

use crate::fixed;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `SubtensorModule.LoadedEmission`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleLoadedEmissionFields {
    /// The field `field_0`, of type `sp_core::crypto::AccountId32`.
    pub field_0: AccountId32,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
    /// The field `field_2`, of type `u64`.
    pub field_2: u64,
}

const _: () = assert!(
    size_of::<SubtensorModuleLoadedEmissionFields>() == 48,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.LoadedEmission` is 48 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleLoadedEmissionFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `SubtensorModule.LoadedEmission` is aligned to 8"
);

impl SubtensorModuleLoadedEmissionFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 48;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = AccountId32::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        let (field_2, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1, field_2 }, rest))
    }
}

/// The layout of an item of the sequence `SubtensorModule.LoadedEmission`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SubtensorModuleLoadedEmission {
    /// The field `value`, of type `(sp_core::crypto::AccountId32, u64, u64)`.
    pub value: SubtensorModuleLoadedEmissionFields,
}

const _: () = assert!(
    size_of::<SubtensorModuleLoadedEmission>() == 48,
    "`BittensorMetalNodeSubtensorSubtensorModuleLoadedEmission` is 48 bytes"
);
const _: () = assert!(
    align_of::<SubtensorModuleLoadedEmission>() == 8,
    "`BittensorMetalNodeSubtensorSubtensorModuleLoadedEmission` is aligned to 8"
);

impl SubtensorModuleLoadedEmission {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 48;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SubtensorModuleLoadedEmissionFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubtensorModule.LoadedEmission`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(input, None, SubtensorModuleLoadedEmission::decode)?;
        Ok(Self { items })
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SubtensorModuleLoadedEmission>, fixed::DecodeError> {
        self.items.next_item(SubtensorModuleLoadedEmission::decode)
    }
}

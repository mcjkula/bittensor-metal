//! The decoded sequence `sp_consensus_babe.BabeConfiguration`.

use crate::fixed;
use crate::registry::sp_consensus_babe::app::public::Public;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `sp_consensus_babe.BabeConfiguration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SpConsensusBabeBabeConfigurationAuthoritiesFields {
    /// The field `field_0`, of type `sp_consensus_babe::app::Public`.
    pub field_0: Public,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<SpConsensusBabeBabeConfigurationAuthoritiesFields>() == 40,
    "the C struct of the field `value` of an item of the sequence `sp_consensus_babe.BabeConfiguration` is 40 bytes"
);
const _: () = assert!(
    align_of::<SpConsensusBabeBabeConfigurationAuthoritiesFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `sp_consensus_babe.BabeConfiguration` is aligned to 8"
);

impl SpConsensusBabeBabeConfigurationAuthoritiesFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = Public::decode(rest)?;
        let (field_1, rest) = fixed::scalar::<u64>(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `sp_consensus_babe.BabeConfiguration`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct SpConsensusBabeBabeConfigurationAuthorities {
    /// The field `value`, of type `(sp_consensus_babe::app::Public, u64)`.
    pub value: SpConsensusBabeBabeConfigurationAuthoritiesFields,
}

const _: () = assert!(
    size_of::<SpConsensusBabeBabeConfigurationAuthorities>() == 40,
    "`BittensorMetalNodeSubtensorSpConsensusBabeBabeConfigurationAuthorities` is 40 bytes"
);
const _: () = assert!(
    align_of::<SpConsensusBabeBabeConfigurationAuthorities>() == 8,
    "`BittensorMetalNodeSubtensorSpConsensusBabeBabeConfigurationAuthorities` is aligned to 8"
);

impl SpConsensusBabeBabeConfigurationAuthorities {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = SpConsensusBabeBabeConfigurationAuthoritiesFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `sp_consensus_babe.BabeConfiguration`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items =
            Sequence::decode(input, None, SpConsensusBabeBabeConfigurationAuthorities::decode)?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<fixed::DecodeError>> {
        let (items, rest) =
            Sequence::read(input, None, SpConsensusBabeBabeConfigurationAuthorities::decode)?;
        Ok((Self { items }, rest))
    }

    /// Reads the counted sequence at the front of the event field.
    pub(crate) fn read_event(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), fixed::DecodeError> {
        Self::read_prefix(input).map_err(|failure| match failure {
            sequence::DecodeError::Length(error) => fixed::DecodeError::Compact(error),
            sequence::DecodeError::Item(error) => error,
            sequence::DecodeError::UnexpectedTrailingBytes => {
                fixed::DecodeError::UnexpectedTrailingBytes
            }
        })
    }

    /// Returns the unread item count and its complete SCALE bytes.
    pub const fn remaining(&self) -> (usize, &'input [u8]) {
        (self.items.count, self.items.remaining)
    }

    /// Returns the next item, or `None` at the end of the sequence.
    pub fn next_item(
        &mut self,
    ) -> Result<Option<SpConsensusBabeBabeConfigurationAuthorities>, fixed::DecodeError> {
        self.items.next_item(SpConsensusBabeBabeConfigurationAuthorities::decode)
    }
}

//! The decoded sequence `System.Events`.

use crate::fixed;
use crate::registry::sp_consensus_grandpa::app::public::Public;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields {
    /// The field `field_0`, of type `sp_consensus_grandpa::app::Public`.
    pub field_0: Public,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields>() == 40,
    "the C struct of the field `value` of an item of the sequence `System.Events` is 40 bytes"
);
const _: () = assert!(
    align_of::<PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `System.Events` is aligned to 8"
);

impl PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields {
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

/// The layout of an item of the sequence `System.Events`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet {
    /// The field `value`, of type `(sp_consensus_grandpa::app::Public, u64)`.
    pub value: PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields,
}

const _: () = assert!(
    size_of::<PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet>() == 40,
    "`BittensorMetalNodeSubtensorPalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet` is 40 bytes"
);
const _: () = assert!(
    align_of::<PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet>() == 8,
    "`BittensorMetalNodeSubtensorPalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet` is aligned to 8"
);

impl PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) =
            PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySetFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `System.Events`.
#[derive(Debug, Clone, Copy)]
pub struct Cursor<'input> {
    /// The unread items.
    items: Sequence<'input>,
}

impl<'input> Cursor<'input> {
    /// Validates the entire encoded sequence and opens a cursor over its items.
    pub fn decode(input: &'input [u8]) -> Result<Self, sequence::DecodeError<fixed::DecodeError>> {
        let items = Sequence::decode(
            input,
            None,
            PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet::decode,
        )?;
        Ok(Self { items })
    }

    /// Reads the complete sequence at the front of this record.
    pub(crate) fn read_prefix(
        input: &'input [u8],
    ) -> Result<(Self, &'input [u8]), sequence::DecodeError<fixed::DecodeError>> {
        let (items, rest) = Sequence::read(
            input,
            None,
            PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet::decode,
        )?;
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
    ) -> Result<Option<PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet>, fixed::DecodeError>
    {
        self.items.next_item(PalletGrandpaPalletEventViewNewAuthoritiesAuthoritySet::decode)
    }
}

//! The decoded sequence `pallet_contracts.storage.ContractInfo`.

use crate::fixed;
use crate::registry::primitive_types::h256;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;
use crate::sequence::{self, Sequence};

/// The layout of the field `value` of an item of the sequence
/// `pallet_contracts.storage.ContractInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletContractsStorageContractDelegateDependenciesFieldsFields {
    /// The field `field_0`, of type `primitive_types::H256`.
    pub field_0: h256::H256,
    /// The field `field_1`, of type `subtensor_runtime_common::currency::TaoBalance`.
    pub field_1: TaoBalance,
}

const _: () = assert!(
    size_of::<PalletContractsStorageContractDelegateDependenciesFieldsFields>() == 40,
    "the C struct of the field `value` of an item of the sequence `pallet_contracts.storage.ContractInfo` is 40 bytes"
);
const _: () = assert!(
    align_of::<PalletContractsStorageContractDelegateDependenciesFieldsFields>() == 8,
    "the C struct of the field `value` of an item of the sequence `pallet_contracts.storage.ContractInfo` is aligned to 8"
);

impl PalletContractsStorageContractDelegateDependenciesFieldsFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (field_0, rest) = h256::H256::decode(rest)?;
        let (field_1, rest) = TaoBalance::decode(rest)?;
        Ok((Self { field_0, field_1 }, rest))
    }
}

/// The layout of an item of the sequence `pallet_contracts.storage.ContractInfo`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletContractsStorageContractDelegateDependenciesFields {
    /// The field `value`, of type `(primitive_types::H256,
    /// subtensor_runtime_common::currency::TaoBalance)`.
    pub value: PalletContractsStorageContractDelegateDependenciesFieldsFields,
}

const _: () = assert!(
    size_of::<PalletContractsStorageContractDelegateDependenciesFields>() == 40,
    "`BittensorMetalNodeSubtensorPalletContractsStorageContractDelegateDependenciesFields` is 40 bytes"
);
const _: () = assert!(
    align_of::<PalletContractsStorageContractDelegateDependenciesFields>() == 8,
    "`BittensorMetalNodeSubtensorPalletContractsStorageContractDelegateDependenciesFields` is aligned to 8"
);

impl PalletContractsStorageContractDelegateDependenciesFields {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 40;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) =
            PalletContractsStorageContractDelegateDependenciesFieldsFields::decode(rest)?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `pallet_contracts.storage.ContractInfo`.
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
            PalletContractsStorageContractDelegateDependenciesFields::decode,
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
            PalletContractsStorageContractDelegateDependenciesFields::decode,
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
    ) -> Result<Option<PalletContractsStorageContractDelegateDependenciesFields>, fixed::DecodeError>
    {
        self.items.next_item(PalletContractsStorageContractDelegateDependenciesFields::decode)
    }
}

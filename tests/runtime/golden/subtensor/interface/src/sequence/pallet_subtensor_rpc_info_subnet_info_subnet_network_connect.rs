//! The decoded sequence `SubnetInfoRuntimeApi.get_subnet_info`.

use crate::fixed;
use crate::sequence::{self, Sequence};

/// The layout of an item of the sequence `SubnetInfoRuntimeApi.get_subnet_info`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect {
    /// The field `value`, of type `[u16; 2]`.
    pub value: [u16; Self::VALUE_LEN],
}

const _: () = assert!(
    size_of::<PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect>() == 4,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect` is 4 bytes"
);
const _: () = assert!(
    align_of::<PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect>() == 2,
    "`BittensorMetalNodeSubtensorPalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect` is aligned to 2"
);

impl PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// The elements of the field `value`.
    pub const VALUE_LEN: usize = 2;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), fixed::DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u16>, [0; 2])?;
        Ok((Self { value }, rest))
    }
}

/// A cursor over the decoded sequence `SubnetInfoRuntimeApi.get_subnet_info`.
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
            PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect::decode,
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
            PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect::decode,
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
    ) -> Result<Option<PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect>, fixed::DecodeError>
    {
        self.items.next_item(PalletSubtensorRpcInfoSubnetInfoSubnetNetworkConnect::decode)
    }
}

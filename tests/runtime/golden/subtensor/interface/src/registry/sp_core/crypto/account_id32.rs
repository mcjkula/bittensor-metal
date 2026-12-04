//! The type `sp_core::crypto::AccountId32`.

use scale::output::EncodeError;

use crate::fixed::{self, DecodeError};

/// Decodes the SCALE option at the start of the input.
pub(crate) fn read_optional(input: &[u8]) -> Result<(Option<AccountId32>, &[u8]), DecodeError> {
    let (tag, rest) = fixed::scalar::<u8>(input)?;
    match tag {
        0 => Ok((None, rest)),
        1 => {
            let (value, rest) = AccountId32::decode(rest)?;
            Ok((Some(value), rest))
        }
        _ => Err(DecodeError::InvalidTag),
    }
}

/// The layout of `sp_core::crypto::AccountId32`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct AccountId32 {
    /// The field `value`, of type `[u8; 32]`.
    pub value: [u8; Self::VALUE_BYTES],
}

const _: () = assert!(
    size_of::<AccountId32>() == 32,
    "`BittensorMetalNodeSubtensorSpCoreCryptoAccountId32` is 32 bytes"
);
const _: () = assert!(
    align_of::<AccountId32>() == 1,
    "`BittensorMetalNodeSubtensorSpCoreCryptoAccountId32` is aligned to 1"
);

impl AccountId32 {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 32;

    /// The elements of the field `value`.
    pub const VALUE_BYTES: usize = 32;

    /// Decodes this value from the front of `input`, returning the remaining bytes.
    pub fn decode(input: &[u8]) -> Result<(Self, &[u8]), DecodeError> {
        let rest = input;
        let (value, rest) = fixed::array(rest, fixed::scalar::<u8>, [0; 32])?;
        Ok((Self { value }, rest))
    }
    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into<'output>(
        &self,
        output: &'output mut [u8],
    ) -> Result<&'output mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (value_wire, after_value) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *value_wire = self.value;
        rest = after_value;
        Ok(rest)
    }
}

/// Decodes the whole SCALE option of this record.
pub(crate) fn decode_optional(input: &[u8]) -> Result<Option<AccountId32>, DecodeError> {
    fixed::complete(input, |input| {
        let (tag, rest) = fixed::scalar::<u8>(input)?;
        match tag {
            0 => Ok((None, rest)),
            1 => {
                let (value, rest) = AccountId32::decode(rest)?;
                Ok((Some(value), rest))
            }
            _ => Err(DecodeError::InvalidTag),
        }
    })
}

//! The runtime API method `TransactionPaymentCallApi::query_length_to_fee`.

use scale::output::EncodeError;
use scale::primitive::Primitive as _;

use crate::fixed::{self, DecodeError};
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The layout of the inputs of `TransactionPaymentCallApi::query_length_to_fee`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct Input {
    /// The field `length`, of type `u32`.
    pub length: u32,
}

const _: () = assert!(
    size_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryLengthToFeeInput` is 4 bytes"
);
const _: () = assert!(
    align_of::<Input>() == 4,
    "`BittensorMetalNodeSubtensorTransactionPaymentCallApiQueryLengthToFeeInput` is aligned to 4"
);

impl Input {
    /// The bytes of the SCALE encoding.
    pub const ENCODED_BYTES: usize = 4;

    /// Writes the SCALE encoding to the front of `output`, and returns the rest of `output`.
    ///
    /// Nothing is written on failure.
    pub fn encode_into(self, output: &mut [u8]) -> Result<&mut [u8], EncodeError> {
        if output.len() < Self::ENCODED_BYTES {
            return Err(EncodeError::OutputTooSmall);
        }
        let mut rest = output;
        let (length_wire, after_length) =
            rest.split_first_chunk_mut().ok_or(EncodeError::OutputTooSmall)?;
        *length_wire = self.length.to_wire();
        rest = after_length;
        Ok(rest)
    }
}

/// Decodes the entire encoded value of `TransactionPaymentCallApi::query_length_to_fee`.
pub fn decode(input: &[u8]) -> Result<TaoBalance, DecodeError> {
    fixed::complete(input, TaoBalance::decode)
}

//! The runtime API method `TransactionPaymentCallApi::query_call_fee_details`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_transaction_payment::fee_details::FeeDetails;

/// Decodes all of the SCALE result of `TransactionPaymentCallApi::query_call_fee_details`.
pub fn decode(input: &[u8]) -> Result<FeeDetails, DecodeError> {
    fixed::complete(input, FeeDetails::read)
}

//! The runtime API method `TransactionPaymentCallApi::query_call_info`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_transaction_payment::runtime_dispatch::RuntimeDispatch;

/// Decodes all of the SCALE result of `TransactionPaymentCallApi::query_call_info`.
pub fn decode(input: &[u8]) -> Result<RuntimeDispatch, DecodeError> {
    fixed::complete(input, RuntimeDispatch::read)
}

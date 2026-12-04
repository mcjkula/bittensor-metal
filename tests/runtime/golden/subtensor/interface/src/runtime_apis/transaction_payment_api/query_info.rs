//! The runtime API method `TransactionPaymentApi::query_info`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::pallet_transaction_payment::runtime_dispatch::RuntimeDispatch;

/// The input of `TransactionPaymentApi::query_info`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `uxt`, of type `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    pub uxt: UncheckedExtrinsic<'input>,
    /// The field `len`, of type `u32`.
    pub len: u32,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.uxt.encoded_len(lent)?)?;
        size = input::add(size, 4)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.uxt.write(rest)?;
        rest = input::write_scalar(self.len, rest)?;
        Ok(rest)
    }
}

/// Decodes all of the SCALE result of `TransactionPaymentApi::query_info`.
pub fn decode(input: &[u8]) -> Result<RuntimeDispatch, DecodeError> {
    fixed::complete(input, RuntimeDispatch::read)
}

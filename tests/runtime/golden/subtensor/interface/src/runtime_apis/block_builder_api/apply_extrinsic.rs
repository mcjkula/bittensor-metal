//! The runtime API method `BlockBuilder::apply_extrinsic`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::variants::block_builder_apply_extrinsic::{self, ResultKind};

/// Decodes the complete SCALE result of `BlockBuilder::apply_extrinsic`.
pub fn decode(input: &[u8]) -> Result<ResultKind, DecodeError> {
    fixed::complete(input, block_builder_apply_extrinsic::read)
}
/// The input of `BlockBuilder::apply_extrinsic`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `extrinsic`, of type
    /// `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    pub extrinsic: UncheckedExtrinsic<'input>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.extrinsic.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.extrinsic.write(rest)?;
        Ok(rest)
    }
}

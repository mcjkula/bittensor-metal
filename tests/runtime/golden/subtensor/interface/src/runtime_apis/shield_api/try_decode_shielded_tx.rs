//! The runtime API method `ShieldApi::try_decode_shielded_tx`.

use crate::fixed::{self, DecodeError};
use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::variants::shield_api_try_decode_shielded_tx::{self, OptionKind};

/// Decodes the complete SCALE result of `ShieldApi::try_decode_shielded_tx`.
pub fn decode(input: &[u8]) -> Result<OptionKind<'_>, DecodeError> {
    fixed::complete(input, shield_api_try_decode_shielded_tx::read)
}
/// The input of `ShieldApi::try_decode_shielded_tx`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `uxt`, of type `fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic`.
    pub uxt: UncheckedExtrinsic<'input>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.uxt.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.uxt.write(rest)?;
        Ok(rest)
    }
}

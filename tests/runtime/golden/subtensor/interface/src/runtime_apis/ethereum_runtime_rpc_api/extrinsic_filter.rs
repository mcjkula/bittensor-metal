//! The runtime API method `EthereumRuntimeRPCApi::extrinsic_filter`.

use metadata::registry::TypeId;

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The input of `EthereumRuntimeRPCApi::extrinsic_filter`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `xts`, of type
    /// `Vec<fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic>`.
    pub xts: &'input dyn Items<UncheckedExtrinsic<'input>>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::prefix_len(self.xts.count())?)?;
        for index0 in 0..self.xts.count() {
            let item0 = self.xts.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.xts.count(), rest)?;
        for index0 in 0..self.xts.count() {
            let item0 = self.xts.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}

/// Decodes the complete result of `EthereumRuntimeRPCApi::extrinsic_filter`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(615), None)
}

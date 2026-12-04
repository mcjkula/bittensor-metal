//! The type `sp_runtime.generic.block.Block`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic;
use crate::registry::sp_runtime::generic::header::Header;

/// The input of `sp_runtime.generic.block.Block`.
#[derive(Debug, Clone, Copy)]
pub struct Block<'input> {
    /// The field `header`, of type `sp_runtime::generic::header::Header`.
    pub header: Header<'input>,
    /// The field `extrinsics`, of type
    /// `Vec<fp_self_contained::unchecked_extrinsic::UncheckedExtrinsic>`.
    pub extrinsics: &'input dyn Items<UncheckedExtrinsic<'input>>,
}

impl Encode for Block<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, self.header.encoded_len(lent)?)?;
        size = input::add(size, input::prefix_len(self.extrinsics.count())?)?;
        for index0 in 0..self.extrinsics.count() {
            let item0 = self.extrinsics.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.header.write(rest)?;
        rest = input::write_prefix(self.extrinsics.count(), rest)?;
        for index0 in 0..self.extrinsics.count() {
            let item0 = self.extrinsics.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}

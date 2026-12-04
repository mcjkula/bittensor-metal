//! The types of the scale-info module `sp_runtime::generic::digest`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::sp_runtime::generic::digest::digest_item::DigestItem;

pub mod digest_item;
pub mod view;

/// The input of `sp_runtime.generic.digest.Digest`.
#[derive(Debug, Clone, Copy)]
pub struct Digest<'input> {
    /// The field `logs`, of type `Vec<sp_runtime::generic::digest::DigestItem>`.
    pub logs: &'input dyn Items<DigestItem<'input>>,
}

impl Encode for Digest<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, input::prefix_len(self.logs.count())?)?;
        for index0 in 0..self.logs.count() {
            let item0 = self.logs.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.logs.count(), rest)?;
        for index0 in 0..self.logs.count() {
            let item0 = self.logs.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        Ok(rest)
    }
}

//! The types of the scale-info module `sp_runtime::generic::header`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h256;
use crate::registry::sp_runtime::generic::digest::Digest;

pub mod view;

/// The input of `sp_runtime.generic.header.Header`.
#[derive(Debug, Clone, Copy)]
pub struct Header<'input> {
    /// The field `parent_hash`, of type `primitive_types::H256`.
    pub parent_hash: h256::H256,
    /// The field `number`, of type `Compact<u32>`.
    pub number: u32,
    /// The field `state_root`, of type `primitive_types::H256`.
    pub state_root: h256::H256,
    /// The field `extrinsics_root`, of type `primitive_types::H256`.
    pub extrinsics_root: h256::H256,
    /// The field `digest`, of type `sp_runtime::generic::digest::Digest`.
    pub digest: Digest<'input>,
}

impl Encode for Header<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, h256::H256::ENCODED_BYTES)?;
        size = input::add(size, input::compact_len(u128::from(self.number)))?;
        size = input::add(size, h256::H256::ENCODED_BYTES)?;
        size = input::add(size, h256::H256::ENCODED_BYTES)?;
        size = input::add(size, self.digest.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.parent_hash.encode_into(rest).map_err(input::short)?;
        rest = input::write_compact(u128::from(self.number), rest)?;
        rest = self.state_root.encode_into(rest).map_err(input::short)?;
        rest = self.extrinsics_root.encode_into(rest).map_err(input::short)?;
        rest = self.digest.write(rest)?;
        Ok(rest)
    }
}

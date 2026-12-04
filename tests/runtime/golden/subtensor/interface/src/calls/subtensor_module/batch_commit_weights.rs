//! The call `SubtensorModule::batch_commit_weights`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::primitive_types::h256;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::batch_commit_weights` in its pallet.
pub const CALL_INDEX: u8 = 100;

/// The input of the arguments of the call `SubtensorModule::batch_commit_weights`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuids`, of type `Vec<Compact<subtensor_runtime_common::NetUid>>`.
    pub netuids: &'input [NetUid],
    /// The field `commit_hashes`, of type `Vec<primitive_types::H256>`.
    pub commit_hashes: &'input [h256::H256],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::prefix_len(self.netuids.len())?)?;
        for value0 in self.netuids {
            size = input::add(size, input::compact_len(u128::from(value0.value)))?;
        }
        size = input::add(
            size,
            input::elements_len(self.commit_hashes.len(), h256::H256::ENCODED_BYTES)?,
        )?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.netuids.len(), rest)?;
        for value0 in self.netuids {
            rest = input::write_compact(u128::from(value0.value), rest)?;
        }
        rest = input::write_prefix(self.commit_hashes.len(), rest)?;
        for value0 in self.commit_hashes {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}

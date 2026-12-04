//! The call `AdminUtils::sudo_set_subnet_emission_weights`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_subnet_emission_weights` in its pallet.
pub const CALL_INDEX: u8 = 114;

/// The input of the arguments of the call `AdminUtils::sudo_set_subnet_emission_weights`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `uids`, of type `Vec<u16>`.
    pub uids: &'input [u16],
    /// The field `values`, of type `Vec<u64>`.
    pub values: &'input [u64],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        size = input::add(size, input::elements_len(self.uids.len(), 2)?)?;
        size = input::add(size, input::elements_len(self.values.len(), 8)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        rest = input::write_prefix(self.uids.len(), rest)?;
        for value0 in self.uids {
            rest = input::write_scalar(*value0, rest)?;
        }
        rest = input::write_prefix(self.values.len(), rest)?;
        for value0 in self.values {
            rest = input::write_scalar(*value0, rest)?;
        }
        Ok(rest)
    }
}

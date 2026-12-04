//! The call `AdminUtils::sudo_set_mechanism_emission_split`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::sudo_set_mechanism_emission_split` in its pallet.
pub const CALL_INDEX: u8 = 77;

/// The input of the arguments of the call `AdminUtils::sudo_set_mechanism_emission_split`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `netuid`, of type `subtensor_runtime_common::NetUid`.
    pub netuid: NetUid,
    /// The field `maybe_split`, of type `Option`.
    pub maybe_split: Option<&'input [u16]>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, NetUid::ENCODED_BYTES)?;
        match self.maybe_split {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::elements_len(value0.len(), 2)?)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = self.netuid.encode_into(rest).map_err(input::short)?;
        match self.maybe_split {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_prefix(value0.len(), rest)?;
                for value2 in value0 {
                    rest = input::write_scalar(*value2, rest)?;
                }
            }
        }
        Ok(rest)
    }
}

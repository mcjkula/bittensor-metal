//! The call `SubtensorModule::claim_root`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::subtensor_runtime_common::net_uid::NetUid;

/// The index of the pallet `SubtensorModule` in the runtime.
pub const PALLET_INDEX: u8 = 7;

/// The index of the call `SubtensorModule::claim_root` in its pallet.
pub const CALL_INDEX: u8 = 121;

/// The input of the arguments of the call `SubtensorModule::claim_root`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `subnets`, of type `BTreeSet`.
    pub subnets: &'input [NetUid],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::elements_len(self.subnets.len(), NetUid::ENCODED_BYTES)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.subnets.len(), rest)?;
        for value0 in self.subnets {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}

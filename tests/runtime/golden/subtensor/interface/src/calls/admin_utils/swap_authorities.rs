//! The call `AdminUtils::swap_authorities`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_consensus_aura::sr25519::app_sr25519::public::Public;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::swap_authorities` in its pallet.
pub const CALL_INDEX: u8 = 0;

/// The input of the arguments of the call `AdminUtils::swap_authorities`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `new_authorities`, of type `bounded_collections::bounded_vec::BoundedVec`.
    pub new_authorities: &'input [Public],
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(
            size,
            input::elements_len(self.new_authorities.len(), Public::ENCODED_BYTES)?,
        )?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.new_authorities.len(), rest)?;
        for value0 in self.new_authorities {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        Ok(rest)
    }
}

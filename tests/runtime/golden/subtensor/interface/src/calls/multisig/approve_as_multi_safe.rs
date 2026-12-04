//! The call `Multisig::approve_as_multi_safe`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::pallet_multisig::timepoint::Timepoint;
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::sp_weights::weight_v2::weight::Weight;

/// The index of the pallet `Multisig` in the runtime.
pub const PALLET_INDEX: u8 = 13;

/// The index of the call `Multisig::approve_as_multi_safe` in its pallet.
pub const CALL_INDEX: u8 = 7;

/// The input of the arguments of the call `Multisig::approve_as_multi_safe`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `threshold`, of type `u16`.
    pub threshold: u16,
    /// The field `other_signatories`, of type `Vec<sp_core::crypto::AccountId32>`.
    pub other_signatories: &'input [AccountId32],
    /// The field `maybe_timepoint`, of type `Option`.
    pub maybe_timepoint: Option<Timepoint>,
    /// The field `call_hash`, of type `[u8; 32]`.
    pub call_hash: [u8; 32],
    /// The field `max_weight`, of type `sp_weights::weight_v2::Weight`.
    pub max_weight: Weight,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, 2)?;
        size = input::add(
            size,
            input::elements_len(self.other_signatories.len(), AccountId32::ENCODED_BYTES)?,
        )?;
        match self.maybe_timepoint {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, Timepoint::ENCODED_BYTES)?;
            }
        }
        size = input::add(size, input::array_len(32, 1)?)?;
        size = input::add(size, self.max_weight.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_scalar(self.threshold, rest)?;
        rest = input::write_prefix(self.other_signatories.len(), rest)?;
        for value0 in self.other_signatories {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        match self.maybe_timepoint {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = value0.encode_into(rest).map_err(input::short)?;
            }
        }
        rest = input::write_bytes(&self.call_hash, rest)?;
        rest = self.max_weight.write(rest)?;
        Ok(rest)
    }
}

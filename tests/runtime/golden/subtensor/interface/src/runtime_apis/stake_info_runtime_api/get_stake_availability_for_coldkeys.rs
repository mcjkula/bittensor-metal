//! The runtime API method `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.

use metadata::registry::TypeId;

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_core::crypto::account_id32::AccountId32;
use crate::registry::subtensor_runtime_common::net_uid::NetUid;
use crate::sequence::output::{self, DecodedSequence, SequenceError};
use crate::wire_registry;

/// The input of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
#[derive(Debug, Clone, Copy)]
pub struct Input<'input> {
    /// The field `coldkey_accounts`, of type `Vec<sp_core::crypto::AccountId32>`.
    pub coldkey_accounts: &'input [AccountId32],
    /// The field `netuids`, of type `Option`.
    pub netuids: Option<&'input [NetUid]>,
}

impl Encode for Input<'_> {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(
            size,
            input::elements_len(self.coldkey_accounts.len(), AccountId32::ENCODED_BYTES)?,
        )?;
        match self.netuids {
            None => size = input::add(size, 1)?,
            Some(value0) => {
                size = input::add(size, 1)?;
                size = input::add(size, input::elements_len(value0.len(), NetUid::ENCODED_BYTES)?)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = input::write_prefix(self.coldkey_accounts.len(), rest)?;
        for value0 in self.coldkey_accounts {
            rest = value0.encode_into(rest).map_err(input::short)?;
        }
        match self.netuids {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_prefix(value0.len(), rest)?;
                for value2 in value0 {
                    rest = value2.encode_into(rest).map_err(input::short)?;
                }
            }
        }
        Ok(rest)
    }
}

/// Decodes the complete result of `StakeInfoRuntimeApi::get_stake_availability_for_coldkeys`.
pub fn decode(encoded: &[u8]) -> Result<DecodedSequence<'_>, SequenceError> {
    output::decode(encoded, &wire_registry::REGISTRY, TypeId::new(821), None)
}

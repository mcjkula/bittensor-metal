//! The type `sp_consensus_slots.EquivocationProof`.

use crate::input::{self, Encode, EncodeError, Lend};
use crate::registry::sp_consensus_babe::app::public::Public;
use crate::registry::sp_consensus_slots::slot::Slot;
use crate::registry::sp_runtime::generic::header::Header;

/// The input of `sp_consensus_slots.EquivocationProof`.
#[derive(Debug, Clone, Copy)]
pub struct EquivocationProof<'input> {
    /// The field `offender`, of type `sp_consensus_babe::app::Public`.
    pub offender: Public,
    /// The field `slot`, of type `sp_consensus_slots::Slot`.
    pub slot: Slot,
    /// The field `first_header`, of type `sp_runtime::generic::header::Header`.
    pub first_header: Header<'input>,
    /// The field `second_header`, of type `sp_runtime::generic::header::Header`.
    pub second_header: Header<'input>,
}

impl Encode for EquivocationProof<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, Public::ENCODED_BYTES)?;
        size = input::add(size, Slot::ENCODED_BYTES)?;
        size = input::add(size, self.first_header.encoded_len(lent)?)?;
        size = input::add(size, self.second_header.encoded_len(lent)?)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.offender.encode_into(rest).map_err(input::short)?;
        rest = self.slot.encode_into(rest).map_err(input::short)?;
        rest = self.first_header.write(rest)?;
        rest = self.second_header.write(rest)?;
        Ok(rest)
    }
}

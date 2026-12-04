//! The call `AdminUtils::schedule_grandpa_change`.

use crate::input::{self, Encode, EncodeError, Exclusive, Items, Lend};
use crate::registry::sp_consensus_grandpa::app::public::Public;

/// The index of the pallet `AdminUtils` in the runtime.
pub const PALLET_INDEX: u8 = 19;

/// The index of the call `AdminUtils::schedule_grandpa_change` in its pallet.
pub const CALL_INDEX: u8 = 59;

/// The input of `AdminUtils.schedule_grandpa_change.next_authorities`.
#[derive(Debug, Clone, Copy)]
pub struct NextAuthoritiesInputItem {
    /// The field `field_0`, of type `sp_consensus_grandpa::app::Public`.
    pub field_0: Public,
    /// The field `field_1`, of type `u64`.
    pub field_1: u64,
}

impl Encode for NextAuthoritiesInputItem {
    fn encoded_len(&self, _lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 0;
        size = input::add(size, Public::ENCODED_BYTES)?;
        size = input::add(size, 8)?;
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = output;
        rest = self.field_0.encode_into(rest).map_err(input::short)?;
        rest = input::write_scalar(self.field_1, rest)?;
        Ok(rest)
    }
}

/// The input of the arguments of the call `AdminUtils::schedule_grandpa_change`.
#[derive(Debug, Clone, Copy)]
pub struct Arguments<'input> {
    /// The field `next_authorities`, of type `Vec<(sp_consensus_grandpa::app::Public, u64)>`.
    pub next_authorities: &'input dyn Items<NextAuthoritiesInputItem>,
    /// The field `in_blocks`, of type `u32`.
    pub in_blocks: u32,
    /// The field `forced`, of type `Option`.
    pub forced: Option<u32>,
}

impl Encode for Arguments<'_> {
    fn encoded_len(&self, lent: &mut dyn Lend) -> Result<usize, EncodeError> {
        let mut size: usize = 2;
        size = input::add(size, input::prefix_len(self.next_authorities.count())?)?;
        for index0 in 0..self.next_authorities.count() {
            let item0 = self.next_authorities.item(index0, lent)?;
            size = input::add(size, item0.encoded_len(lent)?)?;
        }
        size = input::add(size, 4)?;
        match self.forced {
            None => size = input::add(size, 1)?,
            Some(_) => {
                size = input::add(size, 1)?;
                size = input::add(size, 4)?;
            }
        }
        Ok(size)
    }

    fn write<'output>(&self, output: &'output mut [u8]) -> Result<&'output mut [u8], EncodeError> {
        let mut rest = input::write_bytes(&[PALLET_INDEX, CALL_INDEX], output)?;
        rest = input::write_prefix(self.next_authorities.count(), rest)?;
        for index0 in 0..self.next_authorities.count() {
            let item0 = self.next_authorities.item(index0, &mut Exclusive)?;
            rest = item0.write(rest)?;
        }
        rest = input::write_scalar(self.in_blocks, rest)?;
        match self.forced {
            None => rest = input::write_bytes(&[0], rest)?,
            Some(value0) => {
                rest = input::write_bytes(&[1], rest)?;
                rest = input::write_scalar(value0, rest)?;
            }
        }
        Ok(rest)
    }
}

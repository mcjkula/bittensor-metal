//! The type `pallet_commitments.types.Registration`.

use crate::fixed::{self, DecodeError};
use crate::registry::pallet_commitments::commitment::Commitment;
use crate::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The decoded fields of `pallet_commitments.types.Registration`.
#[derive(Debug, Clone, Copy)]
pub struct Registration<'input> {
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `block` field of this event.
    pub block: u32,
    /// The `info` field of this event.
    pub info: Commitment<'input>,
}

impl<'input> Registration<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (deposit, rest) = TaoBalance::decode(rest)?;
        let (block, rest) = fixed::scalar::<u32>(rest)?;
        let (info, rest) = Commitment::read(rest)?;
        Ok((Self { deposit, block, info }, rest))
    }
}

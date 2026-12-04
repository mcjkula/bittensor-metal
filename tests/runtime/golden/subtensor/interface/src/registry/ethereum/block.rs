//! The type `ethereum.block.Block`.

use crate::fixed::DecodeError;
use crate::registry::ethereum::header::Header;
use crate::sequence::{ethereum_block_block_ommers, ethereum_block_block_transactions};

/// The decoded fields of `ethereum.block.Block`.
#[derive(Debug, Clone, Copy)]
pub struct Block<'input> {
    /// The `header` field of this event.
    pub header: Header<'input>,
    /// The `transactions` field of this event.
    pub transactions: ethereum_block_block_transactions::Cursor<'input>,
    /// The `ommers` field of this event.
    pub ommers: ethereum_block_block_ommers::Cursor<'input>,
}

impl<'input> Block<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (header, rest) = Header::read(rest)?;
        let (transactions, rest) = ethereum_block_block_transactions::Cursor::read_event(rest)?;
        let (ommers, rest) = ethereum_block_block_ommers::Cursor::read_event(rest)?;
        Ok((Self { header, transactions, ommers }, rest))
    }
}

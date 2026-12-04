//! The type `ethereum.block.Block`.

use runtime_interface::registry::ethereum::block::Block;

use crate::registry::ethereum::header::HeaderRecord;
use crate::sequence::Cursor;

/// The fixed C fields of the `BlockRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BlockRecord {
    /// The `header` field of this event.
    pub header: HeaderRecord,
    /// The `transactions` field of this event.
    pub transactions: Cursor<578>,
    /// The `ommers` field of this event.
    pub ommers: Cursor<579>,
}

const _: () = assert!(
    size_of::<BlockRecord>() == if size_of::<usize>() == 4 { 680 } else { 736 }
        && align_of::<BlockRecord>() == 8,
    "the initialized payload"
);

impl From<Block<'_>> for BlockRecord {
    fn from(decoded: Block<'_>) -> Self {
        let Block { header, transactions, ommers } = decoded;
        Self {
            header: HeaderRecord::from(header),
            transactions: Cursor::<578>::start_counted(&transactions.remaining()),
            ommers: Cursor::<579>::start_counted(&ommers.remaining()),
        }
    }
}

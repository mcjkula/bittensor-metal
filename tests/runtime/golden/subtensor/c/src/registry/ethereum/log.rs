//! The type `ethereum.log.Log`.

use runtime_interface::registry::ethereum::log::Log;
use runtime_interface::registry::primitive_types::h160;

use crate::sequence::Cursor;

/// The fixed C fields of the `LogRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LogRecord {
    /// The `address` field of this event.
    pub address: h160::H160,
    /// The initialized bytes before `topics`.
    pub padding_topics: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `topics` field of this event.
    pub topics: Cursor<52>,
    /// The `data` field of this event.
    pub data: Cursor<16>,
}

const _: () = assert!(
    size_of::<LogRecord>() == if size_of::<usize>() == 4 { 60 } else { 104 }
        && align_of::<LogRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<Log<'_>> for LogRecord {
    fn from(decoded: Log<'_>) -> Self {
        let Log { address, topics, data } = decoded;
        Self {
            address,
            padding_topics: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            topics: Cursor::<52>::start_counted(&topics.remaining()),
            data: Cursor::<16>::start_counted(&data.remaining()),
        }
    }
}

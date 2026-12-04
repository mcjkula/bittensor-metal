//! The type `Commitments.ChannelRevealedCommitments`.

use runtime_interface::registry::tuples::commitments_channel_revealed_commitments_item::CommitmentsChannelRevealedCommitmentsItem;

use crate::sequence::Cursor;

/// The fixed C fields of the `CommitmentsChannelRevealedCommitmentsItemRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct CommitmentsChannelRevealedCommitmentsItemRecord {
    /// The `field_0` field of this event.
    pub field_0: Cursor<16>,
    /// The initialized bytes before `field_1`.
    pub padding_field_1: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
    /// The `field_1` field of this event.
    pub field_1: u64,
}

const _: () = assert!(
    size_of::<CommitmentsChannelRevealedCommitmentsItemRecord>()
        == if size_of::<usize>() == 4 { 32 } else { 48 }
        && align_of::<CommitmentsChannelRevealedCommitmentsItemRecord>() == 8,
    "the initialized payload"
);

impl From<CommitmentsChannelRevealedCommitmentsItem<'_>>
    for CommitmentsChannelRevealedCommitmentsItemRecord
{
    fn from(decoded: CommitmentsChannelRevealedCommitmentsItem<'_>) -> Self {
        let CommitmentsChannelRevealedCommitmentsItem { field_0, field_1 } = decoded;
        Self {
            field_0: Cursor::<16>::start_counted(&field_0.remaining()),
            padding_field_1: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
            field_1,
        }
    }
}

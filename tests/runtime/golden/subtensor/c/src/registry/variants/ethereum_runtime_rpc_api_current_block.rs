//! The type `Option`.

use runtime_interface::registry::variants::ethereum_runtime_rpc_api_current_block::OptionKind;

use crate::registry::ethereum::block::BlockRecord;

/// The fixed C fields of the `Some` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Some {
    /// The `value` field of this event.
    pub value: BlockRecord,
}

const _: () = assert!(
    size_of::<Some>() == if size_of::<usize>() == 4 { 680 } else { 736 } && align_of::<Some>() == 8,
    "the initialized payload"
);

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Some` payload.
    pub some: Some,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; if size_of::<usize>() == 4 { 680 } else { 736 }],
}

const _: () = assert!(
    size_of::<Payload>() == if size_of::<usize>() == 4 { 680 } else { 736 }
        && align_of::<Payload>() == 8,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionKindRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 7],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<OptionKindRecord>() == if size_of::<usize>() == 4 { 688 } else { 744 }
        && align_of::<OptionKindRecord>() == 8
        && core::mem::offset_of!(OptionKindRecord, value) == 8,
    "the tag and aligned payload"
);

impl From<OptionKind<'_>> for OptionKindRecord {
    fn from(event: OptionKind<'_>) -> Self {
        let (kind, value) = match event {
            OptionKind::None => {
                (0, Payload { inactive: [0; if size_of::<usize>() == 4 { 680 } else { 736 }] })
            }
            OptionKind::Some { value } => {
                (1, Payload { some: Some { value: BlockRecord::from(value) } })
            }
        };
        Self { kind, padding: [0; 7], value }
    }
}

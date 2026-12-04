//! The type `subtensor_runtime_common::NetUid`.

use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The C representation of an optional `subtensor_runtime_common::NetUid`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalNetUid {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 1],
    /// The payload bytes, all zero for tag zero.
    pub value: NetUid,
}

const _: () = assert!(
    size_of::<OptionalNetUid>() == 4 && align_of::<OptionalNetUid>() == 2,
    "the tag and its aligned payload"
);

impl From<Option<NetUid>> for OptionalNetUid {
    fn from(value: Option<NetUid>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, NetUid { value: 0 }),
        };
        Self { kind, padding: [0; 1], value }
    }
}

//! The type `sp_runtime.generic.header.Header`.

use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_runtime::generic::header::view::HeaderView;
use runtime_interface::sequence::compact::frame_system_last_runtime_upgrade_spec_version::FrameSystemLastRuntimeUpgradeSpecVersion;

use crate::registry::sp_runtime::generic::digest::view::DigestViewRecord;

/// The fixed C fields of the `HeaderViewRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct HeaderViewRecord {
    /// The `parent_hash` field of this event.
    pub parent_hash: h256::H256,
    /// The `number` field of this event.
    pub number: FrameSystemLastRuntimeUpgradeSpecVersion,
    /// The `state_root` field of this event.
    pub state_root: h256::H256,
    /// The `extrinsics_root` field of this event.
    pub extrinsics_root: h256::H256,
    /// The initialized bytes before `digest`.
    pub padding_digest: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `digest` field of this event.
    pub digest: DigestViewRecord,
}

const _: () = assert!(
    size_of::<HeaderViewRecord>() == if size_of::<usize>() == 4 { 120 } else { 144 }
        && align_of::<HeaderViewRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<HeaderView<'_>> for HeaderViewRecord {
    fn from(decoded: HeaderView<'_>) -> Self {
        let HeaderView { parent_hash, number, state_root, extrinsics_root, digest } = decoded;
        Self {
            parent_hash,
            number,
            state_root,
            extrinsics_root,
            padding_digest: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            digest: DigestViewRecord::from(digest),
        }
    }
}

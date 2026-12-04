//! The type `sp_runtime.generic.header.Header`.

use crate::fixed::DecodeError;
use crate::registry::primitive_types::h256;
use crate::registry::sp_runtime::generic::digest::view::DigestView;
use crate::sequence::compact::frame_system_last_runtime_upgrade_spec_version::FrameSystemLastRuntimeUpgradeSpecVersion;

/// The decoded fields of `sp_runtime.generic.header.Header`.
#[derive(Debug, Clone, Copy)]
pub struct HeaderView<'input> {
    /// The `parent_hash` field of this event.
    pub parent_hash: h256::H256,
    /// The `number` field of this event.
    pub number: FrameSystemLastRuntimeUpgradeSpecVersion,
    /// The `state_root` field of this event.
    pub state_root: h256::H256,
    /// The `extrinsics_root` field of this event.
    pub extrinsics_root: h256::H256,
    /// The `digest` field of this event.
    pub digest: DigestView<'input>,
}

impl<'input> HeaderView<'input> {
    /// Reads the fields of this composite in SCALE order.
    pub(crate) fn read(rest: &'input [u8]) -> Result<(Self, &'input [u8]), DecodeError> {
        let (parent_hash, rest) = h256::H256::decode(rest)?;
        let (number, rest) = FrameSystemLastRuntimeUpgradeSpecVersion::decode(rest)?;
        let (state_root, rest) = h256::H256::decode(rest)?;
        let (extrinsics_root, rest) = h256::H256::decode(rest)?;
        let (digest, rest) = DigestView::read(rest)?;
        Ok((Self { parent_hash, number, state_root, extrinsics_root, digest }, rest))
    }
}

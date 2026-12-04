//! The types of the scale-info module `sp_runtime::generic::header`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::primitive_types::h256;
use runtime_interface::registry::sp_runtime::generic::header;

use crate::input::Mirror;
use crate::registry::sp_runtime::generic::digest::Digest;

pub mod view;

/// The C layout of the input of `sp_runtime.generic.header.Header`
/// (`BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Header {
    /// The field `parent_hash`, of type `primitive_types::H256`.
    parent_hash: h256::H256,
    /// The field `number`, of type `Compact<u32>`.
    number: u32,
    /// The field `state_root`, of type `primitive_types::H256`.
    state_root: h256::H256,
    /// The field `extrinsics_root`, of type `primitive_types::H256`.
    extrinsics_root: h256::H256,
    /// The field `digest`, of type `sp_runtime::generic::digest::Digest`.
    digest: Digest,
}

const _: () = assert!(
    size_of::<Header>() == if cfg!(target_pointer_width = "64") { 120 } else { 108 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader` is 120 bytes where a pointer is 8, and 108 where it is 4"
);
const _: () = assert!(
    align_of::<Header>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpRuntimeGenericHeaderHeader` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for Header {
    type Native<'call> = header::Header<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let parent_hash = self.parent_hash;
        let number = self.number;
        let state_root = self.state_root;
        let extrinsics_root = self.extrinsics_root;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let digest = unsafe { self.digest.native(lent) }?;
        Ok(header::Header { parent_hash, number, state_root, extrinsics_root, digest })
    }
}

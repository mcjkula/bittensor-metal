//! The type `sp_consensus_babe.OpaqueKeyOwnershipProof`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::sp_consensus_babe::opaque_key_ownership_proof;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `sp_consensus_babe.OpaqueKeyOwnershipProof`
/// (`BittensorMetalNodeSubtensorSpConsensusBabeOpaqueKeyOwnershipProof`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct OpaqueKeyOwnershipProof {
    /// The field `value`, of type `Vec<u8>`.
    value: Sequence<u8>,
}

const _: () = assert!(
    size_of::<OpaqueKeyOwnershipProof>() == if cfg!(target_pointer_width = "64") { 16 } else { 8 },
    "`BittensorMetalNodeSubtensorSpConsensusBabeOpaqueKeyOwnershipProof` is 16 bytes where a pointer is 8, and 8 where it is 4"
);
const _: () = assert!(
    align_of::<OpaqueKeyOwnershipProof>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorSpConsensusBabeOpaqueKeyOwnershipProof` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for OpaqueKeyOwnershipProof {
    type Native<'call> = opaque_key_ownership_proof::OpaqueKeyOwnershipProof<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let value = unsafe { self.value.view(lent) }?;
        Ok(opaque_key_ownership_proof::OpaqueKeyOwnershipProof { value })
    }
}

//! The type `frame_metadata_hash_extension.CheckMetadataHash`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::frame_metadata_hash_extension::check_metadata_hash;

use crate::input::Mirror;
use crate::registry::frame_metadata_hash_extension::mode::Mode;

/// The C layout of the input of `frame_metadata_hash_extension.CheckMetadataHash`
/// (`BittensorMetalNodeSubtensorFrameMetadataHashExtensionCheckMetadataHash`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct CheckMetadataHash {
    /// The field `mode`, of type `frame_metadata_hash_extension::Mode`.
    mode: Mode,
}

const _: () = assert!(
    size_of::<CheckMetadataHash>() == 1,
    "`BittensorMetalNodeSubtensorFrameMetadataHashExtensionCheckMetadataHash` is 1 bytes"
);
const _: () = assert!(
    align_of::<CheckMetadataHash>() == 1,
    "`BittensorMetalNodeSubtensorFrameMetadataHashExtensionCheckMetadataHash` is aligned to 1"
);

impl Mirror for CheckMetadataHash {
    type Native<'call> = check_metadata_hash::CheckMetadataHash;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let mode = unsafe { self.mode.native(lent) }?;
        Ok(check_metadata_hash::CheckMetadataHash { mode })
    }
}

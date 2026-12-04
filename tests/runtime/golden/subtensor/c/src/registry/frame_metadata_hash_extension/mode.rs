//! The type `frame_metadata_hash_extension.Mode`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::frame_metadata_hash_extension::mode;

use crate::input::Mirror;

/// The C layout of the input of `frame_metadata_hash_extension.Mode`
/// (`BittensorMetalNodeSubtensorFrameMetadataHashExtensionMode`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Mode {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<Mode>() == 1,
    "`BittensorMetalNodeSubtensorFrameMetadataHashExtensionMode` is 1 bytes"
);
const _: () = assert!(
    align_of::<Mode>() == 1,
    "`BittensorMetalNodeSubtensorFrameMetadataHashExtensionMode` is aligned to 1"
);

impl Mirror for Mode {
    type Native<'call> = mode::Mode;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => Ok(mode::Mode::Disabled),
            1 => Ok(mode::Mode::Enabled),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}

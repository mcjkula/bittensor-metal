//! The types of the scale-info module `subtensor_hashed::descriptor`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_hashed::descriptor;

use crate::input::Mirror;
use crate::registry::subtensor_hashed::scheme::Scheme;

pub mod view;

/// The C layout of the input of `subtensor_hashed.Descriptor`
/// (`BittensorMetalNodeSubtensorSubtensorHashedDescriptor`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Descriptor {
    /// The field `version`, of type `u8`.
    version: u8,
    /// The field `scheme`, of type `subtensor_hashed::Scheme`.
    scheme: Scheme,
    /// The field `initial_commitment`, of type `[u8; 32]`.
    initial_commitment: [u8; 32],
}

const _: () = assert!(
    size_of::<Descriptor>() == 34,
    "`BittensorMetalNodeSubtensorSubtensorHashedDescriptor` is 34 bytes"
);
const _: () = assert!(
    align_of::<Descriptor>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorHashedDescriptor` is aligned to 1"
);

impl Mirror for Descriptor {
    type Native<'call> = descriptor::Descriptor;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        let version = self.version;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let scheme = unsafe { self.scheme.native(lent) }?;
        let initial_commitment = self.initial_commitment;
        Ok(descriptor::Descriptor { version, scheme, initial_commitment })
    }
}

//! The type `subtensor_hashed.Scheme`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_hashed::scheme;

use crate::input::Mirror;

/// The C layout of the input of `subtensor_hashed.Scheme`
/// (`BittensorMetalNodeSubtensorSubtensorHashedScheme`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct Scheme {
    /// The index of the variant.
    kind: u8,
}

const _: () = assert!(
    size_of::<Scheme>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorHashedScheme` is 1 bytes"
);
const _: () = assert!(
    align_of::<Scheme>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorHashedScheme` is aligned to 1"
);

impl Mirror for Scheme {
    type Native<'call> = scheme::Scheme;

    unsafe fn native<'call>(
        &'call self,
        _lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            1 => Ok(scheme::Scheme::Sr25519),
            3 => Ok(scheme::Scheme::Ed25519),
            _ => Err(EncodeError::InvalidValue),
        }
    }
}

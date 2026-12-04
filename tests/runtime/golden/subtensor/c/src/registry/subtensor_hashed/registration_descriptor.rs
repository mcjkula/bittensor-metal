//! The type `subtensor_hashed.RegistrationDescriptor`.

use core::fmt;

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::subtensor_hashed::{mldsa, registration_descriptor};

use crate::input::Mirror;
use crate::registry::subtensor_hashed;

/// The C layout of the input of `subtensor_hashed.RegistrationDescriptor`
/// (`BittensorMetalNodeSubtensorSubtensorHashedRegistrationDescriptor`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct RegistrationDescriptor {
    /// The index of the variant.
    kind: u8,
    /// The fields of the variant.
    value: RegistrationDescriptorVariants,
}

const _: () = assert!(
    size_of::<RegistrationDescriptor>() == 67,
    "`BittensorMetalNodeSubtensorSubtensorHashedRegistrationDescriptor` is 67 bytes"
);
const _: () = assert!(
    align_of::<RegistrationDescriptor>() == 1,
    "`BittensorMetalNodeSubtensorSubtensorHashedRegistrationDescriptor` is aligned to 1"
);

/// The fields of each variant of [`RegistrationDescriptor`] that carries data.
#[derive(Clone, Copy)]
#[repr(C)]
union RegistrationDescriptorVariants {
    /// The fields of the variant `Classical`.
    classical: subtensor_hashed::descriptor::Descriptor,
    /// The fields of the variant `MlDsa65`.
    ml_dsa65: mldsa::descriptor::Descriptor,
    /// The fields of the variant `Falcon`.
    falcon: mldsa::descriptor::Descriptor,
}

impl fmt::Debug for RegistrationDescriptorVariants {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("RegistrationDescriptorVariants")
    }
}

const _: () = assert!(
    size_of::<RegistrationDescriptorVariants>() == 66,
    "The union of `BittensorMetalNodeSubtensorSubtensorHashedRegistrationDescriptor` is 66 bytes"
);
const _: () = assert!(
    align_of::<RegistrationDescriptorVariants>() == 1,
    "The union of `BittensorMetalNodeSubtensorSubtensorHashedRegistrationDescriptor` is aligned to 1"
);

impl Mirror for RegistrationDescriptor {
    type Native<'call> = registration_descriptor::RegistrationDescriptor;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        match self.kind {
            0 => {
                // SAFETY: the kind selects the variant `Classical`, whose fields the union holds.
                let payload = unsafe { &self.value.classical };
                // SAFETY: the caller of the export lends every buffer of the input for the call.
                let value = unsafe { payload.native(lent) }?;
                Ok(registration_descriptor::RegistrationDescriptor::Classical { value })
            }
            1 => {
                // SAFETY: the kind selects the variant `MlDsa65`, whose fields the union holds.
                let payload = unsafe { &self.value.ml_dsa65 };
                let value = *payload;
                Ok(registration_descriptor::RegistrationDescriptor::MlDsa65 { value })
            }
            2 => {
                // SAFETY: the kind selects the variant `Falcon`, whose fields the union holds.
                let payload = unsafe { &self.value.falcon };
                let value = *payload;
                Ok(registration_descriptor::RegistrationDescriptor::Falcon { value })
            }
            _ => Err(EncodeError::InvalidValue),
        }
    }
}

//! The type `subtensor_hashed.Descriptor`.

use runtime_interface::registry::subtensor_hashed::descriptor::view::DescriptorView;
use runtime_interface::registry::subtensor_hashed::scheme::Scheme;

/// The fixed C fields of the `DescriptorViewRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct DescriptorViewRecord {
    /// The `version` field of this event.
    pub version: u8,
    /// The `scheme` field of this event.
    pub scheme: Scheme,
    /// The `initial_commitment` field of this event.
    pub initial_commitment: [u8; 32],
}

const _: () = assert!(
    size_of::<DescriptorViewRecord>() == 34 && align_of::<DescriptorViewRecord>() == 1,
    "the initialized payload"
);

impl From<DescriptorView> for DescriptorViewRecord {
    fn from(decoded: DescriptorView) -> Self {
        let DescriptorView { version, scheme, initial_commitment } = decoded;
        Self { version, scheme, initial_commitment }
    }
}

//! The type `pallet_subtensor.pallet.SubnetIdentityV3`.

use runtime_interface::input::{EncodeError, Lend};
use runtime_interface::registry::pallet_subtensor::pallet::subnet_identity_v3;

use crate::input::{Mirror, Sequence};

/// The C layout of the input of `pallet_subtensor.pallet.SubnetIdentityV3`
/// (`BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3`).
#[derive(Debug, Clone, Copy)]
#[repr(C)]
pub struct SubnetIdentityV3 {
    /// The field `subnet_name`, of type `Vec<u8>`.
    subnet_name: Sequence<u8>,
    /// The field `github_repo`, of type `Vec<u8>`.
    github_repo: Sequence<u8>,
    /// The field `subnet_contact`, of type `Vec<u8>`.
    subnet_contact: Sequence<u8>,
    /// The field `subnet_url`, of type `Vec<u8>`.
    subnet_url: Sequence<u8>,
    /// The field `discord`, of type `Vec<u8>`.
    discord: Sequence<u8>,
    /// The field `description`, of type `Vec<u8>`.
    description: Sequence<u8>,
    /// The field `logo_url`, of type `Vec<u8>`.
    logo_url: Sequence<u8>,
    /// The field `additional`, of type `Vec<u8>`.
    additional: Sequence<u8>,
}

const _: () = assert!(
    size_of::<SubnetIdentityV3>() == if cfg!(target_pointer_width = "64") { 128 } else { 64 },
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3` is 128 bytes where a pointer is 8, and 64 where it is 4"
);
const _: () = assert!(
    align_of::<SubnetIdentityV3>() == if cfg!(target_pointer_width = "64") { 8 } else { 4 },
    "`BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3` is aligned to 8 where a pointer is 8, and to 4 where it is 4"
);

impl Mirror for SubnetIdentityV3 {
    type Native<'call> = subnet_identity_v3::SubnetIdentityV3<'call>;

    unsafe fn native<'call>(
        &'call self,
        lent: &mut dyn Lend,
    ) -> Result<Self::Native<'call>, EncodeError> {
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_name = unsafe { self.subnet_name.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let github_repo = unsafe { self.github_repo.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_contact = unsafe { self.subnet_contact.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let subnet_url = unsafe { self.subnet_url.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let discord = unsafe { self.discord.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let description = unsafe { self.description.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let logo_url = unsafe { self.logo_url.view(lent) }?;
        // SAFETY: the caller of the export lends every buffer of the input for the call.
        let additional = unsafe { self.additional.view(lent) }?;
        Ok(subnet_identity_v3::SubnetIdentityV3 {
            subnet_name,
            github_repo,
            subnet_contact,
            subnet_url,
            discord,
            description,
            logo_url,
            additional,
        })
    }
}

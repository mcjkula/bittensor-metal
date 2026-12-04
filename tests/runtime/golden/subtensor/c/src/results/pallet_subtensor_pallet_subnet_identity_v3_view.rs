//! The C layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3View`.

use runtime_interface::registry::pallet_subtensor::pallet::subnet_identity_v3::SubnetIdentityV3;

use crate::sequence::Cursor;

/// The layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletSubnetIdentityV3View`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The C field `subnet_name`.
    subnet_name: Cursor<16>,
    /// The C field `github_repo`.
    github_repo: Cursor<16>,
    /// The C field `subnet_contact`.
    subnet_contact: Cursor<16>,
    /// The C field `subnet_url`.
    subnet_url: Cursor<16>,
    /// The C field `discord`.
    discord: Cursor<16>,
    /// The C field `description`.
    description: Cursor<16>,
    /// The C field `logo_url`.
    logo_url: Cursor<16>,
    /// The C field `additional`.
    additional: Cursor<16>,
}

const _: () = {
    assert!(
        size_of::<View>() == if size_of::<usize>() == 4 { 160 } else { 320 }
            && align_of::<View>() == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C view's size and alignment"
    );
    assert!(core::mem::offset_of!(View, subnet_name) == 0, "the C offset of subnet_name");
    assert!(
        core::mem::offset_of!(View, github_repo) == if size_of::<usize>() == 4 { 20 } else { 40 },
        "the C offset of github_repo"
    );
    assert!(
        core::mem::offset_of!(View, subnet_contact)
            == if size_of::<usize>() == 4 { 40 } else { 80 },
        "the C offset of subnet_contact"
    );
    assert!(
        core::mem::offset_of!(View, subnet_url) == if size_of::<usize>() == 4 { 60 } else { 120 },
        "the C offset of subnet_url"
    );
    assert!(
        core::mem::offset_of!(View, discord) == if size_of::<usize>() == 4 { 80 } else { 160 },
        "the C offset of discord"
    );
    assert!(
        core::mem::offset_of!(View, description) == if size_of::<usize>() == 4 { 100 } else { 200 },
        "the C offset of description"
    );
    assert!(
        core::mem::offset_of!(View, logo_url) == if size_of::<usize>() == 4 { 120 } else { 240 },
        "the C offset of logo_url"
    );
    assert!(
        core::mem::offset_of!(View, additional) == if size_of::<usize>() == 4 { 140 } else { 280 },
        "the C offset of additional"
    );
};

impl From<&SubnetIdentityV3<'_>> for View {
    fn from(value: &SubnetIdentityV3<'_>) -> Self {
        Self {
            subnet_name: Cursor::start_bytes(value.subnet_name),
            github_repo: Cursor::start_bytes(value.github_repo),
            subnet_contact: Cursor::start_bytes(value.subnet_contact),
            subnet_url: Cursor::start_bytes(value.subnet_url),
            discord: Cursor::start_bytes(value.discord),
            description: Cursor::start_bytes(value.description),
            logo_url: Cursor::start_bytes(value.logo_url),
            additional: Cursor::start_bytes(value.additional),
        }
    }
}

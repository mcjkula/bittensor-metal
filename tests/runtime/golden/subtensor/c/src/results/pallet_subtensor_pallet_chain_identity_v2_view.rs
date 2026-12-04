//! The C layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletChainIdentityV2View`.

use runtime_interface::registry::pallet_subtensor::pallet::chain_identity_v2::ChainIdentityV2;

use crate::sequence::Cursor;

/// The layout of `BittensorMetalNodeSubtensorPalletSubtensorPalletChainIdentityV2View`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct View {
    /// The C field `name`.
    name: Cursor<16>,
    /// The C field `url`.
    url: Cursor<16>,
    /// The C field `github_repo`.
    github_repo: Cursor<16>,
    /// The C field `image`.
    image: Cursor<16>,
    /// The C field `discord`.
    discord: Cursor<16>,
    /// The C field `description`.
    description: Cursor<16>,
    /// The C field `additional`.
    additional: Cursor<16>,
}

const _: () = {
    assert!(
        size_of::<View>() == if size_of::<usize>() == 4 { 140 } else { 280 }
            && align_of::<View>() == if size_of::<usize>() == 4 { 4 } else { 8 },
        "the C view's size and alignment"
    );
    assert!(core::mem::offset_of!(View, name) == 0, "the C offset of name");
    assert!(
        core::mem::offset_of!(View, url) == if size_of::<usize>() == 4 { 20 } else { 40 },
        "the C offset of url"
    );
    assert!(
        core::mem::offset_of!(View, github_repo) == if size_of::<usize>() == 4 { 40 } else { 80 },
        "the C offset of github_repo"
    );
    assert!(
        core::mem::offset_of!(View, image) == if size_of::<usize>() == 4 { 60 } else { 120 },
        "the C offset of image"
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
        core::mem::offset_of!(View, additional) == if size_of::<usize>() == 4 { 120 } else { 240 },
        "the C offset of additional"
    );
};

impl From<&ChainIdentityV2<'_>> for View {
    fn from(value: &ChainIdentityV2<'_>) -> Self {
        Self {
            name: Cursor::start_bytes(value.name),
            url: Cursor::start_bytes(value.url),
            github_repo: Cursor::start_bytes(value.github_repo),
            image: Cursor::start_bytes(value.image),
            discord: Cursor::start_bytes(value.discord),
            description: Cursor::start_bytes(value.description),
            additional: Cursor::start_bytes(value.additional),
        }
    }
}

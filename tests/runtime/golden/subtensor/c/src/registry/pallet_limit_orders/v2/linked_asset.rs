//! The type `pallet_limit_orders.v2.LinkedAsset`.

use runtime_interface::registry::pallet_limit_orders::v2::linked_asset::LinkedAsset;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fixed C fields of the `Alpha` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct Alpha {
    /// The `netuid` field of this event.
    pub netuid: NetUid,
    /// The `hotkey` field of this event.
    pub hotkey: AccountId32,
}

const _: () =
    assert!(size_of::<Alpha>() == 34 && align_of::<Alpha>() == 2, "the initialized payload");

/// The storage shared by the C alternatives.
#[derive(Clone, Copy)]
#[repr(C)]
pub union Payload {
    /// The `Alpha` payload.
    pub alpha: Alpha,
    /// The initialized storage for the fieldless variants.
    pub inactive: [u8; 34],
}

const _: () = assert!(
    size_of::<Payload>() == 34 && align_of::<Payload>() == 2,
    "the shared storage of the alternatives"
);

/// The C representation of the tagged value.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LinkedAssetRecord {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the payload.
    pub padding: [u8; 1],
    /// The selected variant payload.
    pub value: Payload,
}

const _: () = assert!(
    size_of::<LinkedAssetRecord>() == 36
        && align_of::<LinkedAssetRecord>() == 2
        && core::mem::offset_of!(LinkedAssetRecord, value) == 2,
    "the tag and aligned payload"
);

impl From<LinkedAsset> for LinkedAssetRecord {
    fn from(event: LinkedAsset) -> Self {
        let (kind, value) = match event {
            LinkedAsset::Tao => (0, Payload { inactive: [0; 34] }),
            LinkedAsset::Alpha { netuid, hotkey } => {
                (1, Payload { alpha: Alpha { netuid, hotkey } })
            }
        };
        Self { kind, padding: [0; 1], value }
    }
}

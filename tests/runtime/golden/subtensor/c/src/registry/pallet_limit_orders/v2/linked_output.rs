//! The type `pallet_limit_orders.v2.LinkedOutput`.

use runtime_interface::registry::pallet_limit_orders::v2::linked_output::LinkedOutput;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::pallet_limit_orders::v2::linked_asset::LinkedAssetRecord;

/// The fixed C fields of the `LinkedOutputRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct LinkedOutputRecord {
    /// The `signer` field of this event.
    pub signer: AccountId32,
    /// The `asset` field of this event.
    pub asset: LinkedAssetRecord,
    /// The initialized bytes before `total`.
    pub padding_total: [u8; 4],
    /// The `total` field of this event.
    pub total: u64,
    /// The `expires_at` field of this event.
    pub expires_at: u64,
}

const _: () = assert!(
    size_of::<LinkedOutputRecord>() == 88 && align_of::<LinkedOutputRecord>() == 8,
    "the initialized payload"
);

impl From<LinkedOutput> for LinkedOutputRecord {
    fn from(decoded: LinkedOutput) -> Self {
        let LinkedOutput { signer, asset, total, expires_at } = decoded;
        Self {
            signer,
            asset: LinkedAssetRecord::from(asset),
            padding_total: [0; 4],
            total,
            expires_at,
        }
    }
}

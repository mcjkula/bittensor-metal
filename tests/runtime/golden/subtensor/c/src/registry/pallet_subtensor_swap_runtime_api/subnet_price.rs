//! The type `pallet_subtensor_swap_runtime_api::SubnetPrice`.

use runtime_interface::registry::pallet_subtensor_swap_runtime_api::subnet_price::SubnetPrice;
use runtime_interface::registry::subtensor_runtime_common::net_uid::NetUid;

/// The fixed C representation of `pallet_subtensor_swap_runtime_api::SubnetPrice` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct SubnetPriceRecord {
    /// The C field `netuid` of this record.
    pub netuid: NetUid,
    /// The initialized bytes of this C layout gap.
    pub padding_before_price: [u8; 6],
    /// The C field `price` of this record.
    pub price: u64,
}

const _: () = assert!(
    size_of::<SubnetPriceRecord>() == 16 && align_of::<SubnetPriceRecord>() == 8,
    "every output byte is initialized"
);

impl From<SubnetPrice> for SubnetPriceRecord {
    fn from(value: SubnetPrice) -> Self {
        Self { netuid: value.netuid, padding_before_price: [0; 6], price: value.price }
    }
}

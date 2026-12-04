//! The type `pallet_subtensor.rpc_info.basket_info.BetaPricingPage`.

use runtime_interface::registry::pallet_subtensor::rpc_info::basket_info::beta_pricing_page::BetaPricingPage;

use crate::registry::sp_core::crypto::account_id32::OptionalAccountId32;
use crate::sequence::Cursor;

/// The fixed C fields of the `BetaPricingPageRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BetaPricingPageRecord {
    /// The `pricing` field of this event.
    pub pricing: Cursor<807>,
    /// The `next` field of this event.
    pub next: OptionalAccountId32,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 3 } else { 7 }],
}

const _: () = assert!(
    size_of::<BetaPricingPageRecord>() == if size_of::<usize>() == 4 { 56 } else { 80 }
        && align_of::<BetaPricingPageRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<BetaPricingPage<'_>> for BetaPricingPageRecord {
    fn from(decoded: BetaPricingPage<'_>) -> Self {
        let BetaPricingPage { pricing, next } = decoded;
        Self {
            pricing: Cursor::<807>::start_counted(&pricing.remaining()),
            next: OptionalAccountId32::from(next),
            padding: [0; if size_of::<usize>() == 4 { 3 } else { 7 }],
        }
    }
}

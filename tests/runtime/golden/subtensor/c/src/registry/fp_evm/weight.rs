//! The type `fp_evm.WeightInfo`.

use runtime_interface::registry::fp_evm::weight::Weight;

use crate::registry::variants::pallet_limit_orders_authorization_account_order_approvals_highest_nonce::OptionKindRecord;

/// The fixed C fields of the `WeightRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct WeightRecord {
    /// The `ref_time_limit` field of this event.
    pub ref_time_limit: OptionKindRecord,
    /// The `proof_size_limit` field of this event.
    pub proof_size_limit: OptionKindRecord,
    /// The `ref_time_usage` field of this event.
    pub ref_time_usage: OptionKindRecord,
    /// The `proof_size_usage` field of this event.
    pub proof_size_usage: OptionKindRecord,
}

const _: () = assert!(
    size_of::<WeightRecord>() == 64 && align_of::<WeightRecord>() == 8,
    "the initialized payload"
);

impl From<Weight> for WeightRecord {
    fn from(decoded: Weight) -> Self {
        let Weight { ref_time_limit, proof_size_limit, ref_time_usage, proof_size_usage } = decoded;
        Self {
            ref_time_limit: OptionKindRecord::from(ref_time_limit),
            proof_size_limit: OptionKindRecord::from(proof_size_limit),
            ref_time_usage: OptionKindRecord::from(ref_time_usage),
            proof_size_usage: OptionKindRecord::from(proof_size_usage),
        }
    }
}

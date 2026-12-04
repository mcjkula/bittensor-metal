//! The type `pallet_transaction_payment::types::InclusionFee`.

use runtime_interface::registry::pallet_transaction_payment::inclusion_fee::InclusionFee;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The C representation of an optional `pallet_transaction_payment::types::InclusionFee`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalInclusionFee {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: InclusionFee,
}

const _: () = assert!(
    size_of::<OptionalInclusionFee>() == 32 && align_of::<OptionalInclusionFee>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<InclusionFee>> for OptionalInclusionFee {
    fn from(value: Option<InclusionFee>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                InclusionFee {
                    base_fee: TaoBalance { value: 0 },
                    len_fee: TaoBalance { value: 0 },
                    adjusted_weight_fee: TaoBalance { value: 0 },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

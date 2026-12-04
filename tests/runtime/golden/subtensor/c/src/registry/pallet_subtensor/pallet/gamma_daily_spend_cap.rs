//! The type `pallet_subtensor::pallet::GammaDailySpendCap`.

use runtime_interface::registry::pallet_subtensor::pallet::gamma_daily_spend_cap::{
    GammaDailySpendCap, GammaDailySpendCapBucket,
};
use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

/// The C representation of an optional `pallet_subtensor::pallet::GammaDailySpendCap`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalGammaDailySpendCap {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: GammaDailySpendCap,
}

const _: () = assert!(
    size_of::<OptionalGammaDailySpendCap>() == 32 && align_of::<OptionalGammaDailySpendCap>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<GammaDailySpendCap>> for OptionalGammaDailySpendCap {
    fn from(value: Option<GammaDailySpendCap>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                GammaDailySpendCap {
                    cap: GammaBalance { value: 0 },
                    bucket: GammaDailySpendCapBucket {
                        field_0: GammaBalance { value: 0 },
                        field_1: 0,
                    },
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

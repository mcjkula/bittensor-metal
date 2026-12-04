//! The type `pallet_subtensor::staking::lock::LockState`.

use runtime_interface::registry::pallet_subtensor::staking::lock::Lock;
use runtime_interface::registry::substrate_fixed::fixed_u128::FixedU128;
use runtime_interface::registry::subtensor_runtime_common::currency::alpha_balance::AlphaBalance;

/// The C representation of an optional `pallet_subtensor::staking::lock::LockState`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalLock {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: Lock,
}

const _: () = assert!(
    size_of::<OptionalLock>() == 40 && align_of::<OptionalLock>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<Lock>> for OptionalLock {
    fn from(value: Option<Lock>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (
                0,
                Lock {
                    locked_mass: AlphaBalance { value: 0 },
                    conviction: FixedU128 { bits: [0; 16] },
                    last_update: 0,
                },
            ),
        };
        Self { kind, padding: [0; 7], value }
    }
}

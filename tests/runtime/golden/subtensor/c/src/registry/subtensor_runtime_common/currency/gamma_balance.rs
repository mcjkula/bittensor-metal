//! The type `subtensor_runtime_common::currency::GammaBalance`.

use runtime_interface::registry::subtensor_runtime_common::currency::gamma_balance::GammaBalance;

/// The C representation of an optional `subtensor_runtime_common::currency::GammaBalance`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalGammaBalance {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: GammaBalance,
}

const _: () = assert!(
    size_of::<OptionalGammaBalance>() == 16 && align_of::<OptionalGammaBalance>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<GammaBalance>> for OptionalGammaBalance {
    fn from(value: Option<GammaBalance>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, GammaBalance { value: 0 }),
        };
        Self { kind, padding: [0; 7], value }
    }
}

//! The type `subtensor_runtime_common::currency::TaoBalance`.

use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The C representation of an optional `subtensor_runtime_common::currency::TaoBalance`.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct OptionalTaoBalance {
    /// The SCALE variant index.
    pub kind: u8,
    /// The initialized bytes before the aligned payload.
    pub padding: [u8; 7],
    /// The payload bytes, all zero for tag zero.
    pub value: TaoBalance,
}

const _: () = assert!(
    size_of::<OptionalTaoBalance>() == 16 && align_of::<OptionalTaoBalance>() == 8,
    "the tag and its aligned payload"
);

impl From<Option<TaoBalance>> for OptionalTaoBalance {
    fn from(value: Option<TaoBalance>) -> Self {
        let (kind, value) = match value {
            Some(value) => (1, value),
            None => (0, TaoBalance { value: 0 }),
        };
        Self { kind, padding: [0; 7], value }
    }
}

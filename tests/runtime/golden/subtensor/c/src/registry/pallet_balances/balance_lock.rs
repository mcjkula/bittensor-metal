//! The type `pallet_balances.types.BalanceLock`.

use runtime_interface::registry::pallet_balances::balance_lock::BalanceLock;
use runtime_interface::registry::pallet_balances::reasons::Reasons;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

/// The fixed C fields of the `BalanceLockRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct BalanceLockRecord {
    /// The `id` field of this event.
    pub id: [u8; 8],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
    /// The `reasons` field of this event.
    pub reasons: Reasons,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; 7],
}

const _: () = assert!(
    size_of::<BalanceLockRecord>() == 24 && align_of::<BalanceLockRecord>() == 8,
    "the initialized payload"
);

impl From<BalanceLock> for BalanceLockRecord {
    fn from(decoded: BalanceLock) -> Self {
        let BalanceLock { id, amount, reasons } = decoded;
        Self { id, amount, reasons, padding: [0; 7] }
    }
}

//! The type `frame_support.traits.tokens.misc.IdAmount`.

use runtime_interface::registry::items::balances_holds_item::IdAmount;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::node_subtensor_runtime::runtime_hold_reason::RuntimeHoldReasonRecord;

/// The fixed C fields of the `IdAmountRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct IdAmountRecord {
    /// The `id` field of this event.
    pub id: RuntimeHoldReasonRecord,
    /// The initialized bytes before `amount`.
    pub padding_amount: [u8; 6],
    /// The `amount` field of this event.
    pub amount: TaoBalance,
}

const _: () = assert!(
    size_of::<IdAmountRecord>() == 16 && align_of::<IdAmountRecord>() == 8,
    "the initialized payload"
);

impl From<IdAmount> for IdAmountRecord {
    fn from(decoded: IdAmount) -> Self {
        let IdAmount { id, amount } = decoded;
        Self { id: RuntimeHoldReasonRecord::from(id), padding_amount: [0; 6], amount }
    }
}

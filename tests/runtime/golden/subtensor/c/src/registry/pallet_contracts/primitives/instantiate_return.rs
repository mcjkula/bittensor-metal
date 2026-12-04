//! The type `pallet_contracts.primitives.InstantiateReturnValue`.

use runtime_interface::registry::pallet_contracts::primitives::instantiate_return::InstantiateReturn;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;

use crate::registry::pallet_contracts::primitives::exec_return::ExecReturnRecord;

/// The fixed C fields of the `InstantiateReturnRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct InstantiateReturnRecord {
    /// The `result` field of this event.
    pub result: ExecReturnRecord,
    /// The `account_id` field of this event.
    pub account_id: AccountId32,
}

const _: () = assert!(
    size_of::<InstantiateReturnRecord>() == if size_of::<usize>() == 4 { 56 } else { 80 }
        && align_of::<InstantiateReturnRecord>() == if size_of::<usize>() == 4 { 4 } else { 8 },
    "the initialized payload"
);

impl From<InstantiateReturn<'_>> for InstantiateReturnRecord {
    fn from(decoded: InstantiateReturn<'_>) -> Self {
        let InstantiateReturn { result, account_id } = decoded;
        Self { result: ExecReturnRecord::from(result), account_id }
    }
}

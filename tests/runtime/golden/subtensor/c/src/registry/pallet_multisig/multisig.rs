//! The type `pallet_multisig.Multisig`.

use runtime_interface::registry::pallet_multisig::multisig::Multisig;
use runtime_interface::registry::pallet_multisig::timepoint::Timepoint;
use runtime_interface::registry::sp_core::crypto::account_id32::AccountId32;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::sequence::Cursor;

/// The fixed C fields of the `MultisigRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MultisigRecord {
    /// The `when` field of this event.
    pub when: Timepoint,
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `depositor` field of this event.
    pub depositor: AccountId32,
    /// The `approvals` field of this event.
    pub approvals: Cursor<157>,
    /// The initialized bytes after the selected payload.
    pub padding: [u8; if size_of::<usize>() == 4 { 4 } else { 0 }],
}

const _: () = assert!(
    size_of::<MultisigRecord>() == if size_of::<usize>() == 4 { 72 } else { 88 }
        && align_of::<MultisigRecord>() == 8,
    "the initialized payload"
);

impl From<Multisig<'_>> for MultisigRecord {
    fn from(decoded: Multisig<'_>) -> Self {
        let Multisig { when, deposit, depositor, approvals } = decoded;
        Self {
            when,
            deposit,
            depositor,
            approvals: Cursor::<157>::start_counted(&approvals.remaining()),
            padding: [0; if size_of::<usize>() == 4 { 4 } else { 0 }],
        }
    }
}

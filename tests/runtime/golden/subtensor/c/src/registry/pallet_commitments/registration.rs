//! The type `pallet_commitments.types.Registration`.

use runtime_interface::registry::pallet_commitments::registration::Registration;
use runtime_interface::registry::subtensor_runtime_common::currency::tao_balance::TaoBalance;

use crate::registry::pallet_commitments::commitment::CommitmentRecord;

/// The fixed C fields of the `RegistrationRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct RegistrationRecord {
    /// The `deposit` field of this event.
    pub deposit: TaoBalance,
    /// The `block` field of this event.
    pub block: u32,
    /// The initialized bytes before `info`.
    pub padding_info: [u8; if size_of::<usize>() == 4 { 0 } else { 4 }],
    /// The `info` field of this event.
    pub info: CommitmentRecord,
}

const _: () = assert!(
    size_of::<RegistrationRecord>() == if size_of::<usize>() == 4 { 32 } else { 56 }
        && align_of::<RegistrationRecord>() == 8,
    "the initialized payload"
);

impl From<Registration<'_>> for RegistrationRecord {
    fn from(decoded: Registration<'_>) -> Self {
        let Registration { deposit, block, info } = decoded;
        Self {
            deposit,
            block,
            padding_info: [0; if size_of::<usize>() == 4 { 0 } else { 4 }],
            info: CommitmentRecord::from(info),
        }
    }
}

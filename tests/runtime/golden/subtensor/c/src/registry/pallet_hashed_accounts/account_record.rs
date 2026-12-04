//! The type `pallet_hashed_accounts.AccountRecord`.

use runtime_interface::registry::pallet_hashed_accounts::account_record::AccountRecord;

use crate::registry::subtensor_hashed::descriptor::view::DescriptorViewRecord;

/// The fixed C fields of the `AccountRecordRecord` variant.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct AccountRecordRecord {
    /// The `descriptor` field of this event.
    pub descriptor: DescriptorViewRecord,
    /// The initialized bytes before `generation`.
    pub padding_generation: [u8; 6],
    /// The `generation` field of this event.
    pub generation: u64,
    /// The `commitment` field of this event.
    pub commitment: [u8; 32],
}

const _: () = assert!(
    size_of::<AccountRecordRecord>() == 80 && align_of::<AccountRecordRecord>() == 8,
    "the initialized payload"
);

impl From<AccountRecord> for AccountRecordRecord {
    fn from(decoded: AccountRecord) -> Self {
        let AccountRecord { descriptor, generation, commitment } = decoded;
        Self {
            descriptor: DescriptorViewRecord::from(descriptor),
            padding_generation: [0; 6],
            generation,
            commitment,
        }
    }
}

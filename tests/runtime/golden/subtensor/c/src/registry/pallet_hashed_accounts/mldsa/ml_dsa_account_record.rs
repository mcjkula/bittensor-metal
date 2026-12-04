//! The type `pallet_hashed_accounts::mldsa::MlDsaAccountRecord`.

use runtime_interface::registry::pallet_hashed_accounts::mldsa::ml_dsa_account_record::MlDsaAccountRecord;
use runtime_interface::registry::subtensor_hashed::mldsa::descriptor::Descriptor;

/// The fixed C representation of `pallet_hashed_accounts::mldsa::MlDsaAccountRecord` with
/// initialized padding.
#[derive(Clone, Copy)]
#[repr(C)]
pub struct MlDsaAccountRecordRecord {
    /// The C field `descriptor` of this record.
    pub descriptor: Descriptor,
    /// The initialized bytes of this C layout gap.
    pub padding_before_generation: [u8; 6],
    /// The C field `generation` of this record.
    pub generation: u64,
    /// The C field `commitment` of this record.
    pub commitment: [u8; 64],
}

const _: () = assert!(
    size_of::<MlDsaAccountRecordRecord>() == 144 && align_of::<MlDsaAccountRecordRecord>() == 8,
    "every output byte is initialized"
);

impl From<MlDsaAccountRecord> for MlDsaAccountRecordRecord {
    fn from(value: MlDsaAccountRecord) -> Self {
        Self {
            descriptor: value.descriptor,
            padding_before_generation: [0; 6],
            generation: value.generation,
            commitment: value.commitment,
        }
    }
}
